use crate::run::{Command, Pardakht, Subject};
use crate::{Callback, Delivery, Order, Payment, Refund, Result, Status};

/// Registers a payment at the order's gateway. Save the payment before you send the customer to it
/// with [`redirect`](crate::redirect()).
///
/// When it fails and the order has a fallback, those gateways are tried. The payment tells which
/// one took it, and the error is the last gateway's.
///
/// # Errors
///
/// Returns why the last gateway didn't start the payment.
pub async fn start(order: Order) -> Result<Payment> {
    let pardakht = Pardakht::resolve().await?;
    let mut names = order.fallback.iter();
    let mut name = &order.gateway;
    loop {
        let payment = Payment {
            id: order.id.clone(),
            gateway: name.clone(),
            amount: order.amount,
            ..Payment::default()
        };
        let result = pardakht.clone().run(Command::Start(order.clone()), of(payment)).await;
        match names.next() {
            Some(next) if result.is_err() => name = next,
            _ => return result.map(|subject| subject.payment),
        }
    }
}

/// Asks the gateway for the money after the customer comes back. The money is certain only when it
/// returns `Ok`. Give it the payment as you saved it when it started, never an amount from the
/// callback.
///
/// It is safe to call again. A payment that is already verified comes back with
/// `already_verified`, and two calls at once wait for each other. When the status is
/// [`Status::Unknown`], call it again from a job, with `None` when you no longer have the callback.
///
/// # Errors
///
/// Returns why the money is not certain, with the payment as it stands now.
pub async fn verify(payment: &Payment, callback: impl Into<Option<Callback>>) -> Result<Payment> {
    let mut payment = payment.clone();
    if payment.paid() {
        payment.already_verified = true;
        return Ok(payment);
    }

    run(Command::Verify(callback.into()), of(payment))
        .await
        .map(|subject| subject.payment)
}

/// Takes a verified payment to the shop's account. Gateways that settle by themselves have nothing
/// to do here, so call it after every [`verify`].
///
/// # Errors
///
/// Returns why it isn't settled, with the payment as it stands now.
pub async fn settle(payment: &Payment) -> Result<Payment> {
    if payment.status == Status::Paid {
        return Ok(payment.clone());
    }

    run(Command::Settle, of(payment.clone()))
        .await
        .map(|subject| subject.payment)
}

/// Undoes a whole payment before the bank settles it, which most gateways allow only for some
/// minutes.
///
/// # Errors
///
/// Returns why it isn't undone, with the payment as it stands now.
pub async fn reverse(payment: &Payment) -> Result<Payment> {
    run(Command::Reverse, of(payment.clone()))
        .await
        .map(|subject| subject.payment)
}

/// Gives back all or a part of a payment. A refund takes time at most gateways: it stays
/// [`Status::RefundPending`] until [`refund_status`](crate::refund_status) says otherwise.
///
/// A refund is sent only once, and its id says which one it is: a repeat gets the answer of the
/// first. When that answer was lost, it is [`Status::Unknown`], and the refund goes again only after
/// `refund_status` said [`Status::Failed`]. The package compares each refund with the payment's
/// amount, but not the sum of several, so the application keeps that sum. Save the refund before you
/// send it, too.
///
/// # Errors
///
/// Returns why the gateway didn't take it, with the refund as it stands now.
pub async fn refund(payment: &Payment, refund: Refund) -> Result<Refund> {
    if matches!(refund.status, Status::RefundPending | Status::Refunded) {
        return Ok(refund);
    }
    let subject = Subject {
        refund: Some(refund),
        ..of(payment.clone())
    };

    run(Command::Refund, subject)
        .await
        .map(|subject| subject.refund.unwrap_or_default())
}

/// Tells the gateway that the customer has the goods. Some credit services pay the shop only after
/// it.
///
/// # Errors
///
/// Returns why the gateway didn't take it.
pub async fn deliver(payment: &Payment, delivery: Delivery) -> Result<()> {
    run(Command::Deliver(delivery), of(payment.clone())).await.map(drop)
}

/// Lowers a settled credit payment to a new order, after the customer sends some items back. The
/// order has the items that are left.
///
/// # Errors
///
/// Returns why the gateway didn't take it.
pub async fn update(payment: &Payment, order: Order) -> Result<Payment> {
    run(Command::Update(order), of(payment.clone()))
        .await
        .map(|subject| subject.payment)
}

async fn run(command: Command, subject: Subject) -> Result<Subject> {
    Pardakht::resolve().await?.run(command, subject).await
}

fn of(payment: Payment) -> Subject {
    Subject {
        payment,
        ..Subject::default()
    }
}
