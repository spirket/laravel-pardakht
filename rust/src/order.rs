use serde_json::{Map, Value};

use crate::{Code, Error, Money, Payer, Result};

/// What the customer pays for.
#[derive(Clone, Debug, Default)]
pub struct Order {
    /// The application's own id of the payment. Use a new one for each try.
    pub id: String,
    /// What the customer pays. With items, it is their total.
    pub amount: Money,
    /// Where the customer comes back to.
    pub callback_url: String,
    /// What some gateways show to the customer.
    pub description: String,
    /// The gateway's name, or empty for the default one.
    pub gateway: String,
    /// The gateways to try when that one can't start the payment.
    pub fallback: Vec<String>,
    /// The buyer. Credit services need most of it.
    pub customer: Customer,
    /// Who must pay, when that matters.
    pub payer: Payer,
    /// What is in the cart, which credit services need.
    pub items: Vec<Item>,
    /// What is taken off the items' total.
    pub discount: Money,
    /// The tax, which isn't in the items' prices.
    pub tax: Money,
    /// The price of shipping.
    pub shipping: Money,
    /// Fields that only this gateway has, sent as they are.
    pub extra: Map<String, Value>,
}

/// The buyer. Credit services need most of it; the others need nothing.
#[derive(Clone, Debug, Default)]
#[allow(missing_docs)]
pub struct Customer {
    pub name: String,
    pub mobile: String,
    pub email: String,
    pub province: String,
    pub city: String,
    pub address: String,
    pub postal_code: String,
}

/// One line of the cart.
#[derive(Clone, Debug, Default)]
pub struct Item {
    /// The shop's own id of the product.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The price of one piece.
    pub price: Money,
    /// How many pieces.
    pub count: i64,
    /// The product's category.
    pub category: String,
    /// The product's brand.
    pub brand: String,
    /// What sort of thing it is.
    pub kind: ItemKind,
}

/// What sort of thing an item is, which decides if it can be bought on credit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum ItemKind {
    #[default]
    Durable = 0,
    Consumable = 1,
    Service = 2,
    SemiDurable = 3,
}

impl Order {
    /// The price of the items with tax and shipping, before the discount.
    pub fn items_total(&self) -> Money {
        let items: i64 = self.items.iter().map(|item| item.price.rials() * item.count).sum();

        Money::rial(items + self.tax.rials() + self.shipping.rials())
    }

    /// The payer's mobile number, or the buyer's.
    pub fn mobile(&self) -> &str {
        if self.payer.mobile.is_empty() {
            &self.customer.mobile
        } else {
            &self.payer.mobile
        }
    }

    pub(crate) fn check(&self, needs_callback: bool) -> Result<()> {
        let wrong = if self.id.is_empty() {
            "the order has no id"
        } else if self.amount <= Money::rial(0) {
            "the amount must be more than zero"
        } else if needs_callback && self.callback_url.is_empty() {
            "the order has no callback_url"
        } else if !self.items.is_empty() && self.items_total().rials() - self.discount.rials() != self.amount.rials() {
            "the amount is not the total of the items, tax, and shipping less the discount"
        } else if self.payer.clean().is_none() {
            "the payer needs a national code of 10 digits, a mobile like 09121234567, and cards of 16 digits"
        } else {
            return Ok(());
        };

        Err(Error::new(Code::InvalidRequest, "", wrong))
    }
}
