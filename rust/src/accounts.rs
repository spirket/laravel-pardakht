use std::collections::BTreeMap;
use std::fmt;
use std::pin::Pin;
use std::sync::Arc;

use laravel::config::Env;

use crate::provider::variable;
use crate::run::{Operation, Pardakht};
use crate::{Code, Error, Gateway, Info, Kind, Money, Result, gateways};

/// One account at a gateway, as the application keeps it, for example in a table that its admins
/// edit. [`PardakhtServiceProvider::gateways_using`](crate::PardakhtServiceProvider::gateways_using)
/// takes a function that returns these.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct GatewayAccount {
    /// The account's own name, which each payment keeps. Never give it to another account.
    pub name: String,
    /// The gateway, such as `zarinpal`.
    pub driver: String,
    /// The gateway's settings by the end of their variables, such as `merchant_id` for
    /// `ZARINPAL_MERCHANT_ID`.
    pub settings: BTreeMap<String, String>,
    /// Whether the account takes new payments. Those that started can still be verified and
    /// refunded without it.
    pub active: bool,
    /// Orders the accounts: the lowest number goes first.
    pub priority: i64,
    /// The most that one payment may have.
    pub limit: Option<Money>,
}

/// Settings are secrets, so it shows only their names.
impl fmt::Debug for GatewayAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GatewayAccount")
            .field("name", &self.name)
            .field("driver", &self.driver)
            .field("settings", &self.settings.keys())
            .field("active", &self.active)
            .field("priority", &self.priority)
            .field("limit", &self.limit)
            .finish()
    }
}

type Answer = Pin<Box<dyn Future<Output = laravel::Result<Vec<GatewayAccount>>> + Send>>;

/// The application's function that returns its accounts.
pub type Accounts = Arc<dyn Fn() -> Answer + Send + Sync>;

/// Makes a gateway of the application with the name of an account.
pub type Driver = Arc<dyn Fn(String) -> Box<dyn Gateway> + Send + Sync>;

/// A gateway that is ready, with the limit of its account.
#[derive(Clone)]
pub struct Opened {
    /// The gateway, or why its settings are wrong.
    pub gateway: std::result::Result<Arc<dyn Gateway>, String>,
    pub info: Info,
    /// Of an account of the application.
    driver: Option<String>,
    active: bool,
}

impl Opened {
    pub fn new(gateway: Box<dyn Gateway>) -> Self {
        Self {
            info: gateway.info(),
            gateway: Ok(gateway.into()),
            driver: None,
            active: true,
        }
    }

    pub fn gateway(&self) -> Result<&dyn Gateway> {
        match &self.gateway {
            Ok(gateway) => Ok(&**gateway),
            Err(wrong) => Err(Error::caused(Code::UnknownError, wrong)),
        }
    }

    pub fn driver(&self) -> Option<&str> {
        self.driver.as_deref()
    }
}

/// The gateways of one operation.
#[derive(Clone)]
pub enum Among {
    /// Those of the provider.
    Own,
    /// Those that the application gave.
    Given(Arc<[Opened]>),
    /// The application couldn't tell.
    Failed(Error),
}

impl Pardakht {
    /// The accounts that the application has now, or the gateways of the provider.
    pub async fn ask(&self) -> Among {
        let Some(accounts) = &self.accounts else {
            return Among::Own;
        };
        let mut accounts = match accounts().await {
            Ok(accounts) if accounts.is_empty() => return Among::Own,
            Ok(accounts) => accounts,
            Err(error) => {
                let message = format!("the accounts can't be read: {error:#}");
                return Among::Failed(Error::caused(Code::UnknownError, message));
            }
        };

        accounts.sort_by_key(|account| account.priority);
        let mut all: Vec<Opened> = Vec::new();
        for account in accounts {
            let name = &account.name;
            if name.is_empty() || all.iter().any(|one| one.info.name == *name) {
                let message = format!("two accounts have the name `{name}`, or it is empty");
                return Among::Failed(Error::caused(Code::UnknownError, message));
            }
            let one = self.open(account);
            if let (Err(error), true) = (&one.gateway, one.active) {
                // It must not stop the other accounts.
                tracing::error!(gateway = one.info.name, error, "pardakht: an account is left out");
            }
            all.push(one);
        }

        Among::Given(all.into())
    }

    fn open(&self, account: GatewayAccount) -> Opened {
        let GatewayAccount { name, driver, .. } = account;
        let gateway = match self.drivers.get(&driver) {
            Some(make) => Some(make(name.clone())),
            None => gateways::open(&driver, &name),
        };
        let gateway: std::result::Result<Arc<dyn Gateway>, String> = gateway
            .ok_or_else(|| format!("there is no driver `{driver}`"))
            .and_then(|mut gateway| {
                // Only what the account has: a setting that it lacks must not come from the
                // environment, which can be of another account.
                let app_env = [("APP_ENV".to_owned(), self.app_env.clone())];
                let settings = account.settings.into_iter();
                let env: Env = app_env
                    .into_iter()
                    .chain(settings.map(|(setting, value)| (variable(&name, &setting.to_uppercase()), value)))
                    .collect();
                gateway.configure(&env)?;
                env.validate().map_err(|error| error.to_string())?;

                Ok(Arc::from(gateway))
            });
        let mut info = match &gateway {
            Ok(gateway) => gateway.info(),
            Err(_) => Info::new(&name, "", "", Kind::Services),
        };
        info.max = account.limit.into_iter().chain(info.max).min();

        Opened {
            gateway,
            info,
            driver: Some(driver),
            active: account.active,
        }
    }

    fn all(&self) -> Result<&[Opened]> {
        match &self.among {
            Among::Own => Ok(&self.gateways),
            Among::Given(all) => Ok(all),
            Among::Failed(error) => Err(error.clone()),
        }
    }

    /// The gateways that take new payments.
    pub fn active(&self) -> Result<Vec<&Opened>> {
        let all = self.all()?.iter();

        Ok(all.filter(|one| one.active && one.gateway.is_ok()).collect())
    }

    /// The gateway of an operation.
    pub fn find(&self, operation: Operation, name: &str, amount: Money) -> Result<Opened> {
        if operation.continues() {
            // Its account can be turned off since the payment started, or be one of the provider
            // from before the application gave its own.
            return self
                .all()?
                .iter()
                .chain(&*self.gateways)
                .find(|one| one.info.name == name)
                .cloned()
                .ok_or_else(|| Error::new(Code::Unsupported, "", "no gateway has this name"));
        }

        let name = match self.among {
            Among::Own if name.is_empty() => &self.default,
            _ => name,
        };
        let mut active = self.active()?;
        if name.is_empty() {
            if active.iter().any(|one| one.info.kind != Kind::Services) {
                active.retain(|one| one.info.kind != Kind::Services);
            }
        } else if let Some(one) = active.iter().find(|one| one.info.name == name) {
            return Ok((*one).clone());
        } else {
            active.retain(|one| one.driver() == Some(name));
        }

        let takes = active.iter().find(|one| one.info.takes(amount));
        takes.or(active.first()).map(|one| (*one).clone()).ok_or_else(|| {
            let message = if name.is_empty() {
                "no gateway is active"
            } else {
                "no active gateway has this name"
            };
            Error::new(Code::Unsupported, "", message)
        })
    }
}
