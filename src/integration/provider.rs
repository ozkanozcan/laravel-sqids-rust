use ::laravel::config::{Config, Env};
use ::laravel::container::{Container, Registrar};
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::SqidsConfig;
use crate::manager::SqidsManager;

/// Registers the `sqids` config section and the [`SqidsManager`] singleton.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_sqids::SqidsServiceProvider);
/// })
/// ```
///
/// Resolve the manager with `laravel::resolve::<SqidsManager>().await?` or `Inject<SqidsManager>`,
/// or use the helpers [`encode_id`](crate::encode_id) and [`decode_id`](crate::decode_id).
/// The manager is built at boot, so an invalid alphabet stops the application from starting.
#[derive(Debug, Clone, Copy, Default)]
pub struct SqidsServiceProvider;

impl ServiceProvider for SqidsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<SqidsConfig>();

            Ok(SqidsManager::new(settings.manager_config())?)
        });
    }

    async fn boot(&self, app: &Container) -> ::laravel::Result<()> {
        app.resolve::<SqidsManager>().await?;

        Ok(())
    }
}
