#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod accounts;
mod actions;
mod body;
mod callback;
mod client;
mod error;
mod gateway;
pub mod gateways;
mod mask;
mod money;
mod once;
mod order;
mod payer;
mod payment;
mod provider;
#[cfg(feature = "store")]
mod publish;
mod queries;
mod redirect;
mod run;
mod services;
mod soap;
#[cfg(feature = "store")]
mod store;

pub use accounts::GatewayAccount;
pub use actions::{deliver, refund, reverse, settle, start, update, verify};
pub use body::Body;
pub use callback::Callback;
pub use client::{Access, Client, Request, Response};
pub use error::{Code, Error, Result};
pub use gateway::{Delivery, Eligibility, Gateway, Info, Kind};
pub use money::Money;
pub use order::{Customer, Item, ItemKind, Order};
pub use payer::{ExpectedPayer, Payer, PayerCheck, PayerMatch};
pub use payment::{Payment, Refund, Status};
pub use provider::{PardakhtConfig, PardakhtServiceProvider, setting};
pub use queries::{available, gateways, refund_status, status};
pub use redirect::redirect;
pub use run::{Operation, OperationFinished};
pub use services::{
    Account, AccountState, Address, Company, Foreigner, Identity, Matching, Member, Payout, PayoutFinished, Person,
    Photos, Signers, account_of, address_of, balance_of, cancel_payout, company_of, foreigner_of, identity_of,
    match_person, payout_status, photos_of, send_payout, signers_of,
};
pub use soap::Soap;
#[cfg(feature = "store")]
pub use store::{StoredEvent, find, history};
