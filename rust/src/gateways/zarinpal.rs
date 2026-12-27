use async_trait::async_trait;
use laravel::config::Env;
use serde_json::{Map, Value, json};

use super::{fields, or, same};
use crate::provider::{setting, variable};
use crate::{
    Body, Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, PayerCheck, Payment, Refund, Request,
    Result, Status,
};

/// [Zarinpal](https://www.zarinpal.com/docs/paymentGateway/).
#[derive(Clone, Default)]
pub struct Zarinpal {
    /// The gateway's name, which its variables start with. Empty is `zarinpal`.
    pub name: String,
    /// `ZARINPAL_MERCHANT_ID`.
    pub merchant_id: String,
    /// `ZARINPAL_ACCESS_TOKEN`, a token of the panel. Refunds need it.
    pub access_token: String,
    /// `ZARINPAL_TERMINAL_ID`, the gateway's number in the panel. Refunds need it.
    pub terminal_id: String,
    /// `ZARINPAL_SANDBOX`, which pays with no money.
    pub sandbox: bool,
}

const FIND_SESSION: &str = "query Sessions($terminal_id: ID, $reference_id: String) { Session(terminal_id: $terminal_id, reference_id: $reference_id) { id } }";
const ADD_REFUND: &str = "mutation AddRefund($session_id: ID!, $amount: BigInteger!, $description: String, $method: InstantPayoutActionTypeEnum, $reason: RefundReasonEnum) { AddRefund(session_id: $session_id, amount: $amount, description: $description, method: $method, reason: $reason) { id timeline { refund_status } } }";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "-9" | "-40" => Code::InvalidRequest,
        "-10" => Code::InvalidMerchantOrIp,
        "-11" | "-15" => Code::MerchantInactive,
        "-12" => Code::TooManyRequests,
        "-13" | "-16" | "-17" | "-18" | "-19" => Code::NotAllowed,
        "-14" => Code::InvalidCallbackUrl,
        "-41" => Code::AmountOutOfRange,
        "-50" => Code::AmountMismatch,
        "-51" => Code::NotPaid,
        "-52" => Code::GatewayError,
        "-53" | "-54" | "-55" => Code::PaymentNotFound,
        "-60" => Code::RefundNotAllowed,
        "-61" => Code::InvalidState,
        "-62" => Code::InvalidIp,
        "-63" => Code::RefundExpired,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for Zarinpal {
    fn info(&self) -> Info {
        Info {
            max: Some(Money::toman(100_000_000)),
            payer_checks: vec![PayerCheck::Card],
            hashes_cards: true,
            ..Info::new(&self.name, "zarinpal", "زرین‌پال", Kind::Facilitator)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.merchant_id, env, &name, "MERCHANT_ID");
        for (field, setting) in [
            (&mut self.access_token, "ACCESS_TOKEN"),
            (&mut self.terminal_id, "TERMINAL_ID"),
        ] {
            if field.is_empty() {
                *field = env.get(&variable(&name, setting)).unwrap_or_default();
            }
        }
        self.sandbox = self.sandbox || env.get(&variable(&name, "SANDBOX")).unwrap_or(false);

        Ok(())
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let customer = &order.customer;
        let description = if order.description.is_empty() {
            &order.id
        } else {
            &order.description
        };
        let metadata = fields(
            json!({ "order_id": order.id }),
            &[("mobile", order.mobile()), ("email", &customer.email)],
            &Map::new(),
        );
        let body = json!({
            "amount": order.amount,
            "currency": "IRR",
            "description": description,
            "callback_url": order.callback_url,
            "metadata": metadata,
        });
        let mut body = fields(body, &[], &order.extra);
        if let Some(card) = order.payer.card() {
            let mut metadata = body["metadata"].as_object().cloned().unwrap_or_default();
            metadata.insert("card_pan".to_owned(), json!(card));
            body["metadata"] = metadata.into();
        }
        let data = self.send(client, "request", body).await?;
        payment.token = data.text(["authority"]);
        payment.redirect_url = self.url(&format!("StartPay/{}", payment.token));

        Ok(())
    }

    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("Authority"), &payment.token, "Authority")?;
            if callback.get("Status") != "OK" {
                return Err(Error::new(Code::Canceled, callback.get("Status"), ""));
            }
        } else {
            // Verify calls a payment failed whose customer is still at the bank, so without a
            // callback the status comes first.
            match self.inquire(client, payment).await?.as_str() {
                "FAILED" => return Err(Error::new(Code::NotPaid, "FAILED", "")),
                "IN_BANK" => return Err(Error::new(Code::InProgress, "IN_BANK", "")),
                _ => {}
            }
        }

        let body = json!({ "amount": payment.amount, "currency": "IRR", "authority": payment.token });
        let data = self.send(client, "verify", body).await?;
        payment.status = Status::Paid;
        payment.tracking_code = data.text(["ref_id"]);
        payment.card = data.text(["card_pan"]);
        payment.card_hash = data.text(["card_hash"]);
        payment.already_verified = data.text(["code"]) == "101";

        Ok(())
    }

    /// Works for 30 minutes. The server's IP must be set in the Zarinpal panel.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        self.send(client, "reverse", json!({ "authority": payment.token }))
            .await?;
        payment.status = Status::Reversed;

        Ok(())
    }

    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let status = self.inquire(client, payment).await?;
        payment.status = match status.as_str() {
            "VERIFIED" => Status::Paid,
            "PAID" | "IN_BANK" => Status::Pending,
            "FAILED" => Status::Failed,
            "REVERSED" => Status::Reversed,
            _ => return Err(Error::new(Code::UnknownError, status, "")),
        };

        Ok(())
    }

    /// With the bank's next PAYA transfer. It works as in Zarinpal's own SDKs, because its documentation
    /// has no page about refunds now.
    async fn refund(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        if self.sandbox {
            let message = "Zarinpal's sandbox has no refunds";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        if self.access_token.is_empty() || self.terminal_id.is_empty() {
            let message = "this needs Zarinpal's access_token and terminal_id";
            return Err(Error::new(Code::Unsupported, "", message));
        }
        if payment.tracking_code.is_empty() {
            let message = "the payment has no tracking_code, so it was not verified";
            return Err(Error::new(Code::InvalidState, "", message));
        }
        let variables = json!({ "terminal_id": self.terminal_id, "reference_id": payment.tracking_code });
        let sessions = self.graph(client, FIND_SESSION, variables).await?.list(["Session"]);
        let [session] = sessions.as_slice() else {
            let message = "the terminal doesn't have one payment with this tracking_code";
            return Err(Error::new(Code::PaymentNotFound, "", message));
        };
        let variables = json!({
            "session_id": session.text(["id"]),
            "amount": refund.amount,
            "description": or(refund.reason.clone(), || refund.id.clone()),
            "method": "PAYA",
            "reason": "CUSTOMER_REQUEST",
        });
        let added = self.graph(client, ADD_REFUND, variables).await?.at(["AddRefund"]);
        refund.tracking_code = added.text(["id"]);
        let status = added.text(["timeline", "refund_status"]);
        // The SDKs name no other status.
        if status != "PENDING" {
            let message = "look for the refund in Zarinpal's panel";
            return Err(Error::new(Code::UnknownResult, status, message));
        }
        refund.status = Status::RefundPending;

        Ok(())
    }

    /// Zarinpal doesn't say how to ask for it.
    async fn refund_status(&self, _: &Client, _: &Payment, _: &mut Refund) -> Result<()> {
        let message = "look for the refund in Zarinpal's panel";

        Err(Error::new(Code::Unsupported, "", message))
    }
}

impl Zarinpal {
    /// What is under `data`.
    async fn graph(&self, client: &Client, query: &str, variables: Value) -> Result<Body> {
        let request = Request::post("https://next.zarinpal.com/api/v4/graphql/").token(&self.access_token);
        let res = client
            .send(request.json(json!({ "query": query, "variables": variables })))
            .await?;
        let errors = res.list(["errors"]);
        if res.ok() && errors.is_empty() {
            return Ok(res.at(["data"]));
        }
        let first = errors.into_iter().next().unwrap_or_default();
        let bank_code = first.text(["readable_code"]);
        let known = (bank_code == "UNAUTHORIZED").then_some(Code::InvalidCredentials);
        let message = or(first.text(["fa_message"]), || first.text(["message"]));

        Err(res.failure(known, bank_code, message))
    }

    fn url(&self, path: &str) -> String {
        let host = if self.sandbox { "sandbox" } else { "payment" };

        format!("https://{host}.zarinpal.com/pg/{path}")
    }

    async fn inquire(&self, client: &Client, payment: &Payment) -> Result<String> {
        let data = self
            .send(client, "inquiry", json!({ "authority": payment.token }))
            .await?;

        Ok(data.text(["status"]))
    }

    async fn send(&self, client: &Client, method: &str, mut body: Value) -> Result<Body> {
        body["merchant_id"] = json!(self.merchant_id);
        let url = self.url(&format!("v4/payment/{method}.json"));
        let res = client.send(Request::post(url).json(body)).await?;
        let data = res.at(["data"]);
        let mut bank_code = data.text(["code"]);
        if bank_code == "100" || bank_code == "101" {
            return Ok(data);
        }
        bank_code = or(res.text(["errors", "code"]), || bank_code);
        // inquiry says "errors": {"authority": ["Invalid authority.", "-54"]}.
        if let Some(last) = res.list(["errors", "authority"]).last() {
            bank_code = last.text([]);
        }
        let message = or(res.text(["errors", "message"]), || {
            or(res.text(["message"]), || data.text(["message"]))
        });

        Err(res.failure(code(&bank_code), bank_code, message))
    }
}
