use std::collections::BTreeMap;
use std::mem;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::time::ExactDuration;

use crate::accounts::{Accounts, Among, Driver, Opened};
use crate::run::Pardakht;
use crate::{Client, Gateway, GatewayAccount, PayerCheck};

/// The package's settings. To set them in code, change the section in the application's
/// `with_config`.
#[derive(Clone, Debug, PartialEq, Section)]
pub struct PardakhtConfig {
    /// The gateway of an order that names none. Without it, the first gateway of the provider that takes
    /// the amount. Accounts of [`PardakhtServiceProvider::gateways_using`] go by their priority instead.
    #[env("PARDAKHT_GATEWAY")]
    pub default: Option<String>,
    /// How long one request to a gateway may take.
    #[env("PARDAKHT_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
    /// Adds what is sent and received to the log, without the secrets.
    #[env("PARDAKHT_LOG_BODIES", default = false)]
    pub log_bodies: bool,
    /// Keeps payments and their events in two tables. It needs the crate's feature `store`, and the
    /// migration that `pardakht:publish migrations` copies into the application.
    #[env("PARDAKHT_STORE", default = false)]
    pub store: bool,
}

/// Installs the package with the gateways that the application uses. The same kind of gateway can
/// be there twice under two names.
///
/// ```
/// use laravel::Application;
/// use laravel_pardakht::PardakhtServiceProvider;
/// use laravel_pardakht::gateways::{Digipay, Zarinpal};
///
/// # fn configure() -> laravel::foundation::ApplicationBuilder {
/// Application::configure().with_providers(|providers| {
///     providers.add(
///         PardakhtServiceProvider::new()
///             .gateway(Zarinpal::default())
///             .gateway(Zarinpal { name: "shop2".into(), ..Default::default() })
///             .gateway(Digipay::default()),
///     );
/// })
/// # }
/// ```
#[derive(Default)]
pub struct PardakhtServiceProvider(Mutex<Gateways>);

#[derive(Default)]
struct Gateways {
    all: Vec<Box<dyn Gateway>>,
    drivers: BTreeMap<String, Driver>,
    accounts: Option<Accounts>,
    app_env: String,
    wrong: Vec<String>,
}

impl PardakhtServiceProvider {
    /// A provider without gateways.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a gateway.
    #[must_use]
    pub fn gateway(self, gateway: impl Gateway) -> Self {
        self.lock().all.push(Box::new(gateway));

        self
    }

    /// Takes the accounts from the application, for example from a table that its admins edit, and
    /// not from the environment. `accounts` is called once in each operation, and its answer is
    /// never kept, so a change works at once. When it returns no accounts, the provider's own
    /// gateways are used.
    ///
    /// ```
    /// use laravel_pardakht::{GatewayAccount, Money, PardakhtServiceProvider};
    ///
    /// let provider = PardakhtServiceProvider::new().gateways_using(async || {
    ///     // Read them from your own table here.
    ///     Ok(vec![GatewayAccount {
    ///         name: "zarinpal-main".into(),
    ///         driver: "zarinpal".into(),
    ///         settings: [("merchant_id".into(), "...".into())].into(),
    ///         active: true,
    ///         priority: 1,
    ///         limit: Some(Money::toman(50_000_000)),
    ///     }])
    /// });
    /// ```
    #[must_use]
    pub fn gateways_using<F, Fut>(self, accounts: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Vec<GatewayAccount>>> + Send + 'static,
    {
        self.lock().accounts = Some(Arc::new(move || Box::pin(accounts())));

        self
    }

    /// Adds a gateway of the application's own to those that an account can have as its driver.
    /// `make` gets the account's name, which the gateway's `info` must have. All gateways of the
    /// package are already there.
    #[must_use]
    pub fn driver<G: Gateway>(self, name: &str, make: impl Fn(String) -> G + Send + Sync + 'static) -> Self {
        let make: Driver = Arc::new(move |name| Box::new(make(name)));
        self.lock().drivers.insert(name.to_owned(), make);

        self
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Gateways> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ServiceProvider for PardakhtServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        let Gateways {
            all,
            wrong,
            accounts,
            app_env,
            ..
        } = &mut *self.lock();
        *app_env = env.get("APP_ENV").unwrap_or_else(|| "production".to_owned());
        let mut names = Vec::new();
        for gateway in all {
            wrong.extend(gateway.configure(env).err());
            let name = gateway.info().name;
            if names.contains(&name) {
                wrong.push(format!("two gateways have the name `{name}`"));
            }
            names.push(name);
        }
        if names.is_empty() && accounts.is_none() {
            wrong.push("the provider needs a gateway, or the accounts of `gateways_using`".to_owned());
        }
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<PardakhtConfig>().clone();
        let Gateways {
            all,
            drivers,
            accounts,
            app_env,
            wrong,
        } = &mut *self.lock();
        let default = config.default.unwrap_or_default();
        if !default.is_empty() && !all.iter().any(|gateway| gateway.info().name == default) {
            wrong.push(format!("the default gateway `{default}` is not in the provider"));
        }
        #[cfg(feature = "store")]
        app.commands().add::<crate::publish::publish>();
        #[cfg(not(feature = "store"))]
        if config.store {
            wrong.push("PARDAKHT_STORE needs the feature `store` of laravel-pardakht".to_owned());
        }
        app.instance(Pardakht {
            gateways: mem::take(all).into_iter().map(Opened::new).collect(),
            drivers: mem::take(drivers).into(),
            accounts: accounts.take(),
            among: Among::Own,
            app_env: mem::take(app_env),
            default,
            client: Client {
                timeout: config.timeout,
                log_bodies: config.log_bodies,
            },
            #[cfg(feature = "store")]
            store: config.store,
        });
    }

    async fn boot(&self, _: &Container) -> laravel::Result<()> {
        let wrong = mem::take(&mut self.lock().wrong);
        if wrong.is_empty() {
            return Ok(());
        }

        Err(laravel::abort_with(500, format!("pardakht: {}", wrong.join("; "))))
    }
}

/// Fills a gateway's field that is empty from the variable that starts with the gateway's name:
/// `SHOP2_MERCHANT_ID` for the name `shop2` and the setting `MERCHANT_ID`. The application doesn't
/// start without the variable.
pub fn setting(field: &mut String, env: &Env, gateway: &str, name: &str) {
    if field.is_empty() {
        *field = env.require(&variable(gateway, name));
    }
}

/// Fills the fields of a gateway with several services: each group must be whole or empty, and one
/// of them whole.
pub(crate) fn settings(env: &Env, gateway: &str, groups: &mut [&mut [(&str, &mut String)]]) {
    let mut any = false;
    for group in groups.iter_mut() {
        for (name, field) in group.iter_mut().filter(|(_, field)| field.is_empty()) {
            **field = env.get(&variable(gateway, name)).unwrap_or_default();
        }
        if group.iter().any(|(_, field)| !field.is_empty()) {
            any = true;
            for (name, field) in group.iter_mut() {
                setting(field, env, gateway, name);
            }
        }
    }
    if let (false, Some(first)) = (any, groups.first_mut()) {
        for (name, field) in first.iter_mut() {
            setting(field, env, gateway, name);
        }
    }
}

/// Fills what the gateway checks of the payer from the variable `PAYER_CHECKS`, a list such as
/// `national_code,cards`. It is for a gateway that checks the payer only after it turned that on
/// for the shop's account, and `can` has the checks that it has.
pub(crate) fn payer_checks(
    field: &mut Vec<PayerCheck>,
    env: &Env,
    gateway: &str,
    can: &[PayerCheck],
) -> std::result::Result<(), String> {
    let variable = variable(gateway, "PAYER_CHECKS");
    let wrong = |check: &str| {
        let can: Vec<_> = can.iter().map(|check| check.as_str()).collect();
        format!("{variable} can't have `{check}`, only `{}`", can.join("` and `"))
    };
    if field.is_empty() {
        let names: String = env.get(&variable).unwrap_or_default();
        for name in names.split(',').map(str::trim).filter(|name| !name.is_empty()) {
            let check = can.iter().find(|check| check.as_str() == name);
            field.push(*check.ok_or_else(|| wrong(name))?);
        }
    }

    match field.iter().find(|check| !can.contains(check)) {
        Some(check) => Err(wrong(check.as_str())),
        None => Ok(()),
    }
}

pub(crate) fn variable(gateway: &str, name: &str) -> String {
    format!("{}_{name}", gateway.to_uppercase().replace('-', "_"))
}
