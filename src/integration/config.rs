use std::collections::BTreeMap;

use ::laravel::config::Section;

use crate::config::{ConnectionConfig, DEFAULT_CONNECTION, ManagerConfig};

/// The `sqids` configuration section, read from the environment (`config/sqids.php`).
///
/// The environment describes the `main` connection. Add more named connections in `src/app.rs`:
///
/// ```ignore
/// .with_config(|config, _| {
///     config
///         .section_mut::<SqidsConfig>()
///         .connections
///         .insert("public".to_owned(), ConnectionConfig::new().min_length(10));
/// })
/// ```
#[derive(Clone, Section)]
pub struct SqidsConfig {
    /// The connection used when none is named.
    #[env("SQIDS_CONNECTION", default = "main")]
    pub default: String,
    /// Alphabet of the `main` connection. Unset uses the Sqids default.
    #[env("SQIDS_ALPHABET")]
    pub alphabet: Option<String>,
    /// Minimum id length of the `main` connection.
    #[env("SQIDS_MIN_LENGTH", default = 0)]
    pub min_length: u8,
    /// Extra named connections, set in code. An entry named `main` replaces the environment's.
    pub connections: BTreeMap<String, ConnectionConfig>,
}

impl std::fmt::Debug for SqidsConfig {
    /// The alphabet is key material, so it is never printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqidsConfig")
            .field("default", &self.default)
            .field("alphabet", &self.alphabet.as_ref().map(|_| "<redacted>"))
            .field("min_length", &self.min_length)
            .field("connections", &self.connections)
            .finish()
    }
}

impl SqidsConfig {
    /// The framework-independent settings: the environment's `main` connection plus `connections`.
    #[must_use]
    pub fn manager_config(&self) -> ManagerConfig {
        let mut connections = self.connections.clone();
        connections
            .entry(DEFAULT_CONNECTION.to_owned())
            .or_insert_with(|| ConnectionConfig {
                alphabet: self.alphabet.clone().filter(|alphabet| !alphabet.is_empty()),
                min_length: self.min_length,
                blocklist: None,
            });

        ManagerConfig {
            default: self.default.clone(),
            connections,
        }
    }
}
