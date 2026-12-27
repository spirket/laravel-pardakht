use super::unhex;
use crate::client::hex;
use aes::Aes128;
use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockModeEncrypt, KeyIvInit};
use async_trait::async_trait;
use base64::prelude::{BASE64_STANDARD, Engine};
use laravel::config::Env;
use rsa::pkcs8::DecodePublicKey;
use rsa::{Pkcs1v15Encrypt, PublicKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{fields, number, same};
use crate::provider::{payer_checks, setting};
use crate::{
    Callback, Client, Code, Error, Gateway, Info, Kind, Money, Order, PayerCheck, Payment, Request, Response, Result,
    Status,
};

/// [`IranKish`](https://www.irankish.com/page/download_module).
#[derive(Clone, Default)]
pub struct IranKish {
    /// The gateway's name, which its variables start with. Empty is `irankish`.
    pub name: String,
    /// `IRANKISH_TERMINAL_ID`.
    pub terminal_id: String,
    /// `IRANKISH_ACCEPTOR_ID`.
    pub acceptor_id: String,
    /// `IRANKISH_PASSWORD`.
    pub password: String,
    /// `IRANKISH_PUBLIC_KEY`, the PEM that `IranKish` gives, on one line or more.
    pub public_key: String,
    /// `national_code` when `IranKish` turned on that it checks the order's payer,
    /// `IRANKISH_PAYER_CHECKS`.
    pub payer_checks: Vec<PayerCheck>,
}

const HOST: &str = "https://ikc.shaparak.ir";

fn code(bank_code: &str) -> Option<Code> {
    Some(match bank_code {
        "02" | "05" | "14" | "34" | "51" | "54" | "55" | "56" | "62" | "65" | "75" | "78" | "79" | "906" | "921" => {
            Code::NotPaid
        }
        "31" => Code::PayerMismatch,
        "03" | "909" | "915" | "916" => Code::InvalidMerchant,
        "12" | "30" | "64" | "901" | "902" | "905" | "910" | "911" | "913" | "919" => Code::InvalidRequest,
        "13" | "61" | "928" => Code::AmountOutOfRange,
        "17" => Code::Canceled,
        "25" | "920" => Code::PaymentNotFound,
        "40" => Code::Unsupported,
        "57" | "58" | "912" => Code::NotAllowed,
        "63" | "97" | "922" => Code::InvalidCredentials,
        "80" | "84" | "86" | "90" | "91" | "92" | "96" => Code::GatewayError,
        "94" => Code::DuplicateOrder,
        "907" | "936" => Code::InvalidCallbackUrl,
        "914" => Code::InvalidIp,
        "918" => Code::MerchantInactive,
        _ => return None,
    })
}

#[async_trait]
impl Gateway for IranKish {
    fn info(&self) -> Info {
        Info {
            payer_checks: self.payer_checks.clone(),
            ..Info::new(&self.name, "irankish", "ایران‌کیش", Kind::Bank)
        }
    }

    fn configure(&mut self, env: &Env) -> std::result::Result<(), String> {
        let name = self.info().name;
        setting(&mut self.terminal_id, env, &name, "TERMINAL_ID");
        setting(&mut self.acceptor_id, env, &name, "ACCEPTOR_ID");
        setting(&mut self.password, env, &name, "PASSWORD");
        setting(&mut self.public_key, env, &name, "PUBLIC_KEY");

        payer_checks(&mut self.payer_checks, env, &name, &[PayerCheck::NationalCode])
    }

    async fn start(&self, client: &Client, order: &Order, payment: &mut Payment) -> Result<()> {
        let request = json!({
            "acceptorId": self.acceptor_id,
            "terminalId": self.terminal_id,
            "transactionType": "Purchase",
            "amount": order.amount,
            "requestId": number(&order.id).to_string(),
            "requestTimestamp": laravel::now().timestamp().as_second(),
            "revertUri": order.callback_url,
            "billInfo": null,
            "paymentId": null,
        });
        let mut request = fields(request, &[], &order.extra);
        if !self.info().enforces(&order.payer).is_empty() {
            request["additionalParameters"] = json!([{ "key": "nationalId", "value": order.payer.national_code }]);
        }
        let body = json!({
            "authenticationEnvelope": self.envelope(order.amount)?,
            "request": request,
        });
        let url = format!("{HOST}/api/v3/tokenization/make");
        let res = client.send(Request::post(url).json(body)).await?;
        payment.token = res.text(["result", "token"]);
        if res.text(["responseCode"]) != "00" || payment.token.is_empty() {
            return Err(failed(&res));
        }
        payment.redirect_url = format!("{HOST}/iuiv3/IPG/Index/");
        payment.redirect_fields = [("tokenIdentity".to_owned(), payment.token.clone())].into();

        Ok(())
    }

    /// `IranKish` knows the payment by its token and the two numbers of the callback.
    async fn verify(&self, client: &Client, payment: &mut Payment, callback: Option<&Callback>) -> Result<()> {
        if let Some(callback) = callback {
            same(callback.get("token"), &payment.token, "token")?;
            let bank_code = callback.get("responseCode");
            if bank_code != "00" {
                let code = match bank_code {
                    "17" => Code::Canceled,
                    "31" => Code::PayerMismatch,
                    _ => Code::NotPaid,
                };
                return Err(Error::new(code, bank_code, ""));
            }
            let receipt = callback.get("retrievalReferenceNumber");
            if receipt.is_empty() {
                return Err(Error::new(
                    Code::NotPaid,
                    "",
                    "the callback has no retrievalReferenceNumber",
                ));
            }
            client.claim(payment, receipt).await?;
            payment.reference = receipt.to_owned();
            payment.card = callback.get("maskedPan").to_owned();
            let trace = callback.get("systemTraceAuditNumber").to_owned();
            payment.meta = [("trace".to_owned(), trace)].into();
        }
        if payment.reference.is_empty() {
            return Err(Error::new(Code::InProgress, "", "only the callback has the receipt"));
        }
        let res = self.confirm(client, "purchase", payment).await?;
        if res.text(["responseCode"]) != "00" || !res.is_true(["status"]) {
            return Err(failed(&res));
        }
        if !res.text(["result", "amount"]).is_empty() {
            payment.took(Money::rial(res.int(["result", "amount"])))?;
        }
        payment.status = Status::Paid;
        payment.tracking_code.clone_from(&payment.reference);

        Ok(())
    }

    /// Works until 23:45 of the same day, for a terminal that may do it. Calling it again is no error.
    async fn reverse(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let res = self.confirm(client, "reversePurchase", payment).await?;
        if !["00", "02", "2"].contains(&res.text(["responseCode"]).as_str()) {
            return Err(failed(&res));
        }
        payment.status = Status::Reversed;

        Ok(())
    }

    /// Finds the payment by its token, and brings the two numbers of the callback, so verify works after
    /// it for a customer who never came back. A payment that is paid and not verified is pending.
    async fn status(&self, client: &Client, payment: &mut Payment) -> Result<()> {
        let body = json!({
            "passPhrase": self.password,
            "terminalId": self.terminal_id,
            "findOption": 2, // by the token
            "tokenIdentity": payment.token,
        });
        let url = format!("{HOST}/api/v3/inquiry/single");
        let res = client.send(Request::post(url).json(body)).await?;
        if res.text(["responseCode"]) != "00" || !res.is_true(["status"]) {
            return Err(failed(&res));
        }
        let mut found = res.at(["result"]);
        if let [only] = found.list([]).as_slice() {
            found = only.clone();
        }
        let bank_code = found.text(["responseCode"]);
        if !bank_code.is_empty() && bank_code != "00" {
            return Err(res.failure(code(&bank_code), bank_code, found.text(["description"])));
        }
        let receipt = found.text(["retrievalReferenceNumber"]);
        if receipt.is_empty() {
            let message = "the answer has no retrievalReferenceNumber";
            return Err(Error::new(Code::InProgress, "", message));
        }
        if !found.text(["amount"]).is_empty() {
            payment.took(Money::rial(found.int(["amount"])))?;
        }
        if payment.reference.is_empty() {
            payment.reference = receipt;
            payment.card = found.text(["maskedPan"]);
            payment.meta = [("trace".to_owned(), found.text(["systemTraceAuditNumber"]))].into();
        }
        if found.is_true(["isReversed"]) {
            payment.status = Status::Reversed;
        } else if found.is_true(["isVerified"]) {
            payment.status = Status::Paid;
            payment.tracking_code.clone_from(&payment.reference);
        } else {
            payment.status = Status::Pending;
        }

        Ok(())
    }
}

fn failed(res: &Response) -> Error {
    let response = res.text(["responseCode"]);
    let bank_code = if response == "00" { String::new() } else { response };

    res.failure(code(&bank_code), bank_code, res.text(["description"]))
}

impl IranKish {
    async fn confirm(&self, client: &Client, path: &str, payment: &Payment) -> Result<Response> {
        let body = json!({
            "terminalId": self.terminal_id,
            "retrievalReferenceNumber": payment.reference,
            "systemTraceAuditNumber": payment.meta("trace"),
            "tokenIdentity": payment.token,
        });
        let url = format!("{HOST}/api/v3/confirmation/{path}");

        client.send(Request::post(url).json(body)).await
    }

    /// Proves who asks: the terminal, the password, and the amount, which a new AES key encrypts, and
    /// that key, which the public key encrypts.
    fn envelope(&self, amount: Money) -> Result<Value> {
        let wrong = |message| Error::new(Code::InvalidCredentials, "", message);
        let secret = format!("{}{}{:012}00", self.terminal_id, self.password, amount.rials());
        let secret = unhex(&secret).ok_or_else(|| wrong("the terminal ID and the password must be hex digits"))?;
        // The PEM can be on one line in .env.
        let base64: String = self
            .public_key
            .replace("\\n", "\n")
            .split("-----")
            .filter(|part| !part.contains("PUBLIC KEY"))
            .flat_map(str::split_whitespace)
            .collect();
        let public = BASE64_STANDARD
            .decode(base64)
            .ok()
            .and_then(|der| PublicKey::from_public_key_der(&der).ok())
            .ok_or_else(|| wrong("the public key is not a PEM"))?;

        let (key, iv): ([u8; 16], [u8; 16]) = rand::random();
        let sealed = cbc::Encryptor::<Aes128>::new(&key.into(), &iv.into()).encrypt_padded_vec::<Pkcs7>(&secret);
        let proof = [&key[..], &Sha256::digest(sealed)[..]].concat();
        let data = public
            .encrypt(&mut rand::rng(), Pkcs1v15Encrypt, &proof)
            .map_err(|_| wrong("the public key is too short"))?;

        Ok(json!({ "data": hex(&data), "iv": hex(&iv) }))
    }
}

/// The bank opens the envelope with its private key.
#[test]
fn envelope() {
    let private = rsa::PrivateKey::new(&mut rand::rng(), 1024).unwrap();
    let pem = rsa::pkcs8::EncodePublicKey::to_public_key_pem(&private.to_public_key(), Default::default()).unwrap();
    let gateway = IranKish {
        terminal_id: "08001234".to_owned(),
        password: "0A1B2C3D4E5F6071".to_owned(),
        public_key: pem.replace('\n', "\\n"),
        ..IranKish::default()
    };

    let envelope = gateway.envelope(Money::rial(250_000)).unwrap();
    let field = |name: &str| unhex(envelope[name].as_str().unwrap()).unwrap();
    let proof = private.decrypt(Pkcs1v15Encrypt, &field("data")).unwrap();
    let secret = unhex("080012340A1B2C3D4E5F607100000025000000").unwrap();
    let cipher = cbc::Encryptor::<Aes128>::new_from_slices(&proof[..16], &field("iv")).unwrap();
    let sealed = cipher.encrypt_padded_vec::<Pkcs7>(&secret);
    assert_eq!(&proof[16..], &Sha256::digest(sealed)[..]);
}
