use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;
use std::time::Instant;

use laravel::cache::{self, LockTimeout};
use laravel::event::Event;
use laravel::task;
use laravel::time::ExactDuration;
use serde::{Deserialize, Serialize};
use tracing::Instrument;

use crate::accounts::{Accounts, Among, Driver, Opened};
use crate::client::{key, millis, quietly};
use crate::{
    Callback, Client, Code, Delivery, Eligibility, Error, Kind, Order, PayerMatch, Payment, Refund, Result, Status,
    mask, once, payer,
};

/// What was asked of a gateway, as logs and events name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(missing_docs)]
pub enum Operation {
    Start,
    Verify,
    Settle,
    Reverse,
    Refund,
    Deliver,
    Update,
    Status,
    RefundStatus,
    Eligible,
    Account,
    Match,
    Identity,
    Address,
    Photos,
    Foreigner,
    Company,
    Signers,
    Balance,
    Payout,
    PayoutStatus,
    CancelPayout,
}

impl Operation {
    /// The operation as JSON and logs have it, such as `refund_status`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Verify => "verify",
            Self::Settle => "settle",
            Self::Reverse => "reverse",
            Self::Refund => "refund",
            Self::Deliver => "deliver",
            Self::Update => "update",
            Self::Status => "status",
            Self::RefundStatus => "refund_status",
            Self::Eligible => "eligible",
            Self::Account => "account",
            Self::Match => "match",
            Self::Identity => "identity",
            Self::Address => "address",
            Self::Photos => "photos",
            Self::Foreigner => "foreigner",
            Self::Company => "company",
            Self::Signers => "signers",
            Self::Balance => "balance",
            Self::Payout => "payout",
            Self::PayoutStatus => "payout_status",
            Self::CancelPayout => "cancel_payout",
        }
    }

    /// Whether the operation is of a payment or a payout that started, so an account that is turned
    /// off still does it.
    pub(crate) const fn continues(self) -> bool {
        matches!(
            self,
            Self::Verify
                | Self::Settle
                | Self::Reverse
                | Self::Refund
                | Self::Deliver
                | Self::Update
                | Self::Status
                | Self::RefundStatus
                | Self::PayoutStatus
                | Self::CancelPayout
        )
    }

    /// Whether the operation changes something at the gateway.
    pub(crate) const fn changes(self) -> bool {
        !matches!(
            self,
            Self::Status
                | Self::RefundStatus
                | Self::Eligible
                | Self::Account
                | Self::Match
                | Self::Identity
                | Self::Address
                | Self::Photos
                | Self::Foreigner
                | Self::Company
                | Self::Signers
                | Self::Balance
                | Self::PayoutStatus
        )
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The event that tells the application's listeners that an operation ended, well or not.
#[derive(Clone, Debug, Event)]
pub struct OperationFinished {
    /// What was asked.
    pub operation: Operation,
    /// The payment as it stands now.
    pub payment: Payment,
    /// The refund as it stands now, of `refund` and `refund_status`.
    pub refund: Option<Refund>,
    /// Why it failed, or `None` when it went well.
    pub error: Option<Error>,
    /// How long it took.
    pub duration_ms: u64,
}

/// An operation and what it needs besides the payment and the refund.
pub enum Command {
    Start(Order),
    Verify(Option<Callback>),
    Settle,
    Reverse,
    Refund,
    Deliver(Delivery),
    Update(Order),
    Status,
    RefundStatus,
    Eligible,
}

impl Command {
    const fn operation(&self) -> Operation {
        match self {
            Self::Start(_) => Operation::Start,
            Self::Verify(_) => Operation::Verify,
            Self::Settle => Operation::Settle,
            Self::Reverse => Operation::Reverse,
            Self::Refund => Operation::Refund,
            Self::Deliver(_) => Operation::Deliver,
            Self::Update(_) => Operation::Update,
            Self::Status => Operation::Status,
            Self::RefundStatus => Operation::RefundStatus,
            Self::Eligible => Operation::Eligible,
        }
    }
}

/// What an operation works on, and what comes out of it.
#[derive(Clone, Default)]
pub struct Subject {
    pub payment: Payment,
    pub refund: Option<Refund>,
    pub eligibility: Eligibility,
}

/// The package in the application's container.
#[derive(Clone)]
pub struct Pardakht {
    /// Those of the provider.
    pub gateways: Arc<[Opened]>,
    pub drivers: Arc<BTreeMap<String, Driver>>,
    pub accounts: Option<Accounts>,
    /// Those of this operation.
    pub among: Among,
    pub app_env: String,
    /// The gateway of an order that names none, or an empty name.
    pub default: String,
    pub client: Client,
    #[cfg(feature = "store")]
    pub store: bool,
}

impl Pardakht {
    /// The package for one operation, for which it asks the application for its accounts.
    pub async fn resolve() -> Result<Self> {
        let service = laravel::resolve::<Self>().await;
        let service = service.map_err(|error| Error::caused(Code::UnknownError, error))?;
        let among = service.ask().await;

        Ok(Self {
            among,
            ..(*service).clone()
        })
    }

    /// Does one operation at the payment's gateway, and everything around it that is the same for
    /// all gateways.
    pub async fn run(self, command: Command, mut subject: Subject) -> Result<Subject> {
        let operation = command.operation();
        let found = self.find(operation, &subject.payment.gateway, subject.payment.amount);
        if let Ok(one) = &found {
            subject.payment.gateway.clone_from(&one.info.name);
        }
        let span = tracing::info_span!(
            "pardakht",
            payment_id = subject.payment.id,
            gateway = subject.payment.gateway,
            operation = operation.as_str()
        );
        if !operation.changes() {
            return self.finish(found, command, subject).instrument(span).await;
        }

        // A customer who closes the browser must not stop a request that moves money, so it runs in
        // its own task.
        let before = subject.clone();
        let work = async move { self.finish(found, command, subject).await }.instrument(span);
        match task::spawn(work).await {
            Ok(result) => result,
            Err(panicked) => {
                let mut after = before;
                Err(failed(
                    Error::caused(Code::UnknownError, panicked),
                    operation,
                    &mut after,
                ))
            }
        }
    }

    async fn finish(self, found: Result<Opened>, command: Command, mut subject: Subject) -> Result<Subject> {
        let started = Instant::now();
        let operation = command.operation();
        let result = match found {
            Ok(one) if operation.changes() => self.locked(&one, command, &mut subject).await,
            Ok(one) => self.work(&one, command, &mut subject).await,
            Err(error) => Err(error),
        };
        let error = result.err().map(|error| failed(error, operation, &mut subject));
        let event = OperationFinished {
            operation,
            payment: subject.payment.clone(),
            refund: subject.refund.clone(),
            error: error.clone(),
            duration_ms: millis(started),
        };
        self.record(event).await;

        error.map_or(Ok(subject), Err)
    }

    /// Runs the command while no other request changes the payment.
    async fn locked(&self, one: &Opened, command: Command, subject: &mut Subject) -> Result<()> {
        let payment = &subject.payment;
        if payment.token.is_empty() {
            return self.work(one, command, subject).await; // it has not started
        }
        let name = key(&["lock", &payment.gateway, &payment.token]);

        locked(&self.client, &name, self.work(one, command, subject)).await
    }

    /// Sends a refund, or gives a repeat the answer of the first.
    async fn refund(&self, one: &Opened, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let key = once::refund_key(payment, refund);
        #[allow(unused_mut)]
        let mut before = once::recall::<Refund>(&key).await;
        #[cfg(feature = "store")]
        if before.is_none() && self.store {
            before = quietly("no events", crate::store::sent(payment, refund).await).flatten();
        }
        if let Some(before) = before {
            let same = before.sent.amount == refund.amount;
            return before.repeat(same, refund);
        }
        once::remember(&key, refund, false).await;
        let result = one.gateway()?.refund(&self.client, payment, refund).await;
        once::ended(&key, refund, &result).await;

        result
    }

    /// Asks where a refund stands. One that didn't happen may be sent again.
    async fn refund_status(&self, one: &Opened, payment: &Payment, refund: &mut Refund) -> Result<()> {
        let key = once::refund_key(payment, refund);
        let result = one.gateway()?.refund_status(&self.client, payment, refund).await;
        match &result {
            Ok(()) if refund.status != Status::Failed => once::remember(&key, refund, true).await,
            Err(error) if error.code != Code::RefundNotFound => {}
            _ => once::forget(&key).await,
        }

        result
    }

    async fn work(&self, one: &Opened, command: Command, subject: &mut Subject) -> Result<()> {
        let Subject {
            payment,
            refund,
            eligibility,
        } = subject;
        let (gateway, info) = (one.gateway()?, &one.info);
        let client = &self.client;
        let mut none = Refund::default();
        let refund = refund.as_mut().unwrap_or(&mut none);
        match command {
            Command::Start(mut order) => {
                order.check(true)?;
                if info.kind == Kind::Services {
                    let message = "the gateway has no settings for payments";
                    return Err(Error::new(Code::Unsupported, "", message));
                }
                if !info.takes(order.amount) {
                    return Err(Error::new(Code::AmountOutOfRange, "", ""));
                }
                order.gateway.clone_from(&info.name);
                order.payer = order.payer.clean().unwrap_or_default();
                gateway.start(client, &order, payment).await?;
                if payment.token.is_empty() || payment.redirect_url.is_empty() {
                    let message = "the gateway's answer has no payment";
                    return Err(Error::new(Code::UnknownError, "", message));
                }
                payment.payer = order.payer.expected(info);
                Ok(())
            }
            Command::Verify(callback) => self.verify(one, payment, callback.as_ref()).await,
            Command::Settle => gateway.settle(client, payment).await,
            Command::Reverse => {
                forget(payment).await;
                gateway.reverse(client, payment).await
            }
            Command::Refund => {
                if refund.id.is_empty() || refund.amount.rials() <= 0 {
                    return Err(Error::new(
                        Code::InvalidRequest,
                        "",
                        "the refund needs an id and an amount",
                    ));
                }
                if refund.amount > payment.amount {
                    return Err(Error::new(Code::RefundExceedsPayment, "", ""));
                }
                self.refund(one, payment, refund).await
            }
            Command::Deliver(delivery) => gateway.deliver(client, payment, &delivery).await,
            Command::Update(order) => {
                order.check(false)?;
                gateway.update(client, payment, &order).await?;
                payment.amount = order.amount;
                forget(payment).await;
                Ok(())
            }
            Command::Status => gateway.status(client, payment).await,
            Command::RefundStatus => self.refund_status(one, payment, refund).await,
            Command::Eligible => {
                *eligibility = gateway.eligible(client, payment.amount).await?;
                Ok(())
            }
        }
    }

    async fn verify(&self, one: &Opened, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        let empty = BTreeMap::new();
        let fields = callback.map_or(&empty, |callback| &callback.0);
        let masked = mask::form(fields.iter().map(|(name, value)| (&**name, &**value)));
        tracing::info!(callback = masked, "pardakht: callback");
        if payment.status == Status::Reversed || payment.token.is_empty() {
            return Err(Error::new(Code::InvalidState, "", "the payment can't be verified"));
        }

        let key = verified_key(payment);
        let done: Option<Payment> = quietly("no cache", cache::get(&key).await).flatten();
        if let Some(done) = done.filter(|done| done.id == payment.id && done.amount == payment.amount) {
            *payment = done;
            payment.already_verified = true;
            return Ok(());
        }
        one.gateway()?.verify(&self.client, payment, callback).await?;
        payer::compare(payment, &one.info);
        let day = ExactDuration::from(std::time::Duration::from_secs(86_400));
        quietly("not cached", cache::put(&key, &*payment, day).await);

        Ok(())
    }

    /// Logs, stores, and announces an operation. None of them can make a payment fail that went
    /// well.
    async fn record(&self, event: OperationFinished) {
        let payment = &event.payment;
        report(
            event.operation,
            event.error.as_ref(),
            Ended {
                amount: Some(payment.amount.rials()),
                status: Some(payment.status.as_str()),
                tracking_code: Some(&payment.tracking_code),
                refund: event.refund.as_ref(),
                duration_ms: event.duration_ms,
            },
        );

        if event.operation == Operation::Eligible {
            return;
        }
        #[cfg(feature = "store")]
        if self.store {
            quietly("not stored", crate::store::add(&event).await);
        }
        quietly("a listener failed", event.dispatch().await);
    }
}

/// Runs work while no other request changes the payment or the payout.
pub async fn locked(client: &Client, name: &str, work: impl Future<Output = Result<()>>) -> Result<()> {
    let timeout = client.timeout;
    let lock = quietly("no lock", cache::lock(name, ExactDuration::from(*timeout * 6)));
    let mut held = false;
    if let Some(lock) = &lock {
        match lock.block(timeout).await {
            Ok(()) => held = true,
            Err(error) if error.is::<LockTimeout>() => return Err(Error::caused(Code::InProgress, error)),
            // Gateways refuse most repeats themselves, so a cache that is down must not keep a paid
            // order from its money.
            Err(error) => tracing::error!(%error, "pardakht: no lock"),
        }
    }
    let result = work.await;
    if let (true, Some(lock)) = (held, &lock) {
        quietly("not unlocked", lock.release().await);
    }

    result
}

/// What a log line tells of an operation that ended.
#[derive(Default)]
pub struct Ended<'a> {
    pub amount: Option<i64>,
    pub status: Option<&'a str>,
    pub tracking_code: Option<&'a str>,
    pub refund: Option<&'a Refund>,
    pub duration_ms: u64,
}

/// Logs how an operation ended.
pub fn report(operation: Operation, error: Option<&Error>, ended: Ended<'_>) {
    let Ended {
        amount,
        status,
        tracking_code,
        refund,
        duration_ms,
    } = ended;
    let (refund_id, refund_amount, refund_status) = (
        refund.map(|refund| &refund.id),
        refund.map(|refund| refund.amount.rials()),
        refund.map(|refund| refund.status.as_str()),
    );
    let Some(error) = error else {
        tracing::info!(
            amount,
            status,
            tracking_code,
            refund_id,
            refund_amount,
            refund_status,
            duration_ms,
            "pardakht: {operation}"
        );
        return;
    };
    let (code, bank_code, bank_message) = (error.code.as_str(), &error.bank_code, mask::text(&error.bank_message));
    let cause = error.source.as_ref().map(|source| mask::text(&source.to_string()));
    macro_rules! failed {
        ($level:ident) => {
            tracing::$level!(
                amount,
                status,
                tracking_code,
                refund_id,
                refund_amount,
                refund_status,
                duration_ms,
                error = code,
                bank_code,
                bank_message,
                cause,
                "pardakht: {operation} failed"
            )
        };
    }
    match error.code {
        _ if error.status == Some(Status::Unknown) => failed!(error),
        Code::Canceled | Code::NotPaid | Code::InProgress => failed!(info),
        _ => failed!(warn),
    }
}

/// The error of an operation at a gateway.
pub fn standard(mut error: Error, operation: Operation, gateway: &str) -> Error {
    if error.code == Code::GatewayUnreachable && operation.changes() && operation != Operation::Start {
        error.code = Code::UnknownResult;
    }
    gateway.clone_into(&mut error.gateway);
    error.operation = Some(operation);

    error
}

/// The error with the status that the payment or the refund has after it.
fn failed(error: Error, operation: Operation, subject: &mut Subject) -> Error {
    let mut error = standard(error, operation, &subject.payment.gateway);
    let Subject { payment, refund, .. } = subject;
    let status = match refund {
        Some(refund) => {
            refund.status = error
                .status
                .unwrap_or_else(|| refund_status(error.code, operation, refund.status));
            refund.status
        }
        None => {
            payment.status = error
                .status
                .unwrap_or_else(|| payment_status(error.code, operation, payment.status));
            if error.code == Code::PayerMismatch {
                payment.payer_matched = Some(PayerMatch::No);
            }
            payment.status
        }
    };
    error.status = Some(status);
    error.payment = Some(Box::new(payment.clone()));
    error.refund = refund.clone().map(Box::new);

    error
}

const fn payment_status(code: Code, operation: Operation, now: Status) -> Status {
    match (operation, code) {
        (Operation::Start, _) => Status::Failed,
        (Operation::Verify, Code::Canceled) => Status::Canceled,
        (Operation::Verify, Code::NotPaid | Code::PayerMismatch | Code::VerifyExpired | Code::AmountMismatch) => {
            Status::Failed
        }
        (Operation::Verify | Operation::Settle | Operation::Reverse, _) if code.uncertain() => Status::Unknown,
        _ => now,
    }
}

const fn refund_status(code: Code, operation: Operation, now: Status) -> Status {
    match (operation, code) {
        (_, Code::RefundNotFound) => Status::Failed,
        (Operation::Refund, Code::DuplicateOrder) => Status::Unknown,
        (Operation::Refund, _) if code.uncertain() => Status::Unknown,
        (Operation::Refund, Code::InProgress) => now,
        (Operation::Refund, _) => Status::Failed,
        _ => now,
    }
}

fn verified_key(payment: &Payment) -> String {
    key(&["verified", &payment.gateway, &payment.token])
}

async fn forget(payment: &Payment) {
    quietly("not forgotten", cache::forget(&verified_key(payment)).await);
}
