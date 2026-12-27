use async_trait::async_trait;
use laravel::config::Env;

use crate::{Callback, Client, Code, Error, Gateway, Info, Kind, Order, PayerCheck, Payment, Refund, Result, Status};

/// A gateway without a bank, for development and tests. The customer comes straight back, and the
/// payment is paid by the order's payer. It refuses to start in production.
#[derive(Clone, Default)]
pub struct Fake {
    /// The gateway's name. Empty is `fake`.
    pub name: String,
    /// The code that every verify fails with, to see how the application handles it.
    pub fails: Option<Code>,
}

#[async_trait]
impl Gateway for Fake {
    fn info(&self) -> Info {
        Info {
            payer_checks: vec![PayerCheck::NationalCode, PayerCheck::Mobile, PayerCheck::Cards],
            ..Info::new(&self.name, "fake", "درگاه آزمایشی", Kind::Facilitator)
        }
    }

    /// Refuses production, where anyone could pay with it.
    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        match env.get::<String>("APP_ENV").as_deref() {
            None | Some("production") => Err("the fake gateway is not for production".to_owned()),
            Some(_) => Ok(()),
        }
    }

    async fn start(&self, _: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        payment.token = format!("fake-{}", order.id);
        payment.redirect_url.clone_from(&order.callback_url);

        Ok(())
    }

    async fn verify(&self, _: &Client, payment: &mut Payment, _: Option<&Callback>) -> Result<()> {
        if let Some(code) = self.fails {
            return Err(Error::new(code, "", ""));
        }
        payment.status = Status::Paid;
        payment.tracking_code = format!("1{}", payment.id);

        Ok(())
    }

    async fn settle(&self, _: &Client, payment: &mut Payment) -> Result<()> {
        payment.status = Status::Paid;

        Ok(())
    }

    async fn refund(&self, _: &Client, _: &Payment, refund: &mut Refund) -> Result<()> {
        refund.status = Status::Refunded;
        refund.tracking_code = format!("2{}", refund.id);

        Ok(())
    }

    async fn refund_status(&self, client: &Client, payment: &Payment, refund: &mut Refund) -> Result<()> {
        self.refund(client, payment, refund).await
    }
}
