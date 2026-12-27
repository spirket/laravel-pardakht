use std::mem;
use std::sync::{Mutex, PoisonError};

use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::time::ExactDuration;

use crate::run::Pardakht;
use crate::{Client, Gateway, Kind};

/// The package's settings. To set them in code, change the section in the application's
/// `with_config`.
#[derive(Clone, Debug, PartialEq, Section)]
pub struct PardakhtConfig {
    /// The gateway of an order that names none. Without it, the first gateway of the provider that takes
    /// payments.
    #[env("PARDAKHT_GATEWAY")]
    pub default: Option<String>,
    /// How long one request to a gateway may take.
    #[env("PARDAKHT_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
    /// Adds what is sent and received to the log, without the secrets.
    #[env("PARDAKHT_LOG_BODIES", default = false)]
    pub log_bodies: bool,
    /// Keeps payments and their events in two tables. It needs the crate's feature `store`.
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

    fn lock(&self) -> std::sync::MutexGuard<'_, Gateways> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ServiceProvider for PardakhtServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);

        let Gateways { all, wrong } = &mut *self.lock();
        let mut names = Vec::new();
        for gateway in all {
            wrong.extend(gateway.configure(env).err());
            let name = gateway.info().name;
            if names.contains(&name) {
                wrong.push(format!("two gateways have the name `{name}`"));
            }
            names.push(name);
        }
        if names.is_empty() {
            wrong.push("the provider needs a gateway".to_owned());
        }
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<PardakhtConfig>().clone();
        let Gateways { all, wrong } = &mut *self.lock();
        let default = config
            .default
            .or_else(|| {
                let mut infos = all.iter().map(|gateway| gateway.info());
                let first = infos.clone().next()?;
                Some(infos.find(|info| info.kind != Kind::Services).unwrap_or(first).name)
            })
            .unwrap_or_default();
        if !all.is_empty() && !all.iter().any(|gateway| gateway.info().name == default) {
            wrong.push(format!("the default gateway `{default}` is not in the provider"));
        }
        #[cfg(feature = "store")]
        if config.store {
            app.migrations().add(crate::store::migrations());
        }
        #[cfg(not(feature = "store"))]
        if config.store {
            wrong.push("PARDAKHT_STORE needs the feature `store` of laravel-pardakht".to_owned());
        }
        app.instance(Pardakht {
            gateways: mem::take(all).into(),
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

pub(crate) fn variable(gateway: &str, name: &str) -> String {
    format!("{}_{name}", gateway.to_uppercase().replace('-', "_"))
}
