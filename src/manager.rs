//! Named Sqids connections, the counterpart of `HashidsManager` in vinkla/laravel-hashids.

use std::collections::BTreeMap;
use std::fmt;

use crate::config::{ConnectionConfig, ManagerConfig};
use crate::error::{Error, Result};

/// One configured Sqids generator.
#[derive(Clone)]
pub struct Connection {
    name: String,
    sqids: sqids::Sqids,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

impl Connection {
    /// Build a connection from its settings.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidConnection`] when the alphabet is shorter than 3 characters, has repeated
    /// characters or has multibyte characters.
    pub fn new(name: impl Into<String>, config: &ConnectionConfig) -> Result<Self> {
        let name = name.into();
        let options = sqids::Options::new(
            config.alphabet.clone(),
            Some(config.min_length),
            config.blocklist.as_ref().map(|words| words.iter().cloned().collect()),
        );
        let sqids = sqids::Sqids::new(Some(options)).map_err(|source| Error::InvalidConnection {
            name: name.clone(),
            source,
        })?;

        Ok(Self { name, sqids })
    }

    /// The connection name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Encode numbers into one id. An empty slice gives an empty string.
    ///
    /// # Errors
    ///
    /// [`Error::Encode`] when every candidate id is blocked.
    pub fn encode(&self, numbers: &[u64]) -> Result<String> {
        Ok(self.sqids.encode(numbers)?)
    }

    /// Encode a single number, the usual primary key case.
    ///
    /// # Errors
    ///
    /// [`Error::Encode`] when every candidate id is blocked.
    pub fn encode_one(&self, number: u64) -> Result<String> {
        self.encode(&[number])
    }

    /// Decode an id into its numbers. Invalid ids give an empty vector.
    #[must_use]
    pub fn decode(&self, id: &str) -> Vec<u64> {
        self.sqids.decode(id)
    }

    /// Decode an id that holds exactly one number, and only when it is the canonical id for that
    /// number. Sqids can decode several strings to the same number, so a route that accepts
    /// non-canonical ids would give one record many URLs; this refuses them.
    #[must_use]
    pub fn decode_one(&self, id: &str) -> Option<u64> {
        let [number] = self.decode(id)[..] else {
            return None;
        };

        (self.sqids.encode(&[number]).ok()? == id).then_some(number)
    }
}

/// All named connections plus the default one.
///
/// ```
/// use laravel_sqids::{ConnectionConfig, ManagerConfig, SqidsManager};
///
/// let sqids = SqidsManager::new(
///     ManagerConfig::default().connection("public", ConnectionConfig::new().min_length(10)),
/// )?;
///
/// let id = sqids.encode_one(42)?;
/// assert_eq!(sqids.decode_one(&id), Some(42));
/// assert_eq!(sqids.connection("public")?.encode_one(42)?.len(), 10);
/// # Ok::<(), laravel_sqids::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct SqidsManager {
    default: Connection,
    connections: BTreeMap<String, Connection>,
}

impl SqidsManager {
    /// Build every connection up front, so a bad alphabet fails at startup instead of at the
    /// first request.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidConnection`] for the first invalid connection, or
    /// [`Error::UnknownConnection`] when the default names none.
    pub fn new(config: ManagerConfig) -> Result<Self> {
        let connections = config
            .connections
            .iter()
            .map(|(name, settings)| Ok((name.clone(), Connection::new(name.clone(), settings)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;

        let default = connections
            .get(&config.default)
            .cloned()
            .ok_or(Error::UnknownConnection(config.default))?;

        Ok(Self { default, connections })
    }

    /// The default connection name.
    #[must_use]
    pub fn default_name(&self) -> &str {
        self.default.name()
    }

    /// Every configured connection name, sorted.
    pub fn connection_names(&self) -> impl Iterator<Item = &str> {
        self.connections.keys().map(String::as_str)
    }

    /// A named connection.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownConnection`] when the name is not configured.
    pub fn connection(&self, name: &str) -> Result<&Connection> {
        self.connections
            .get(name)
            .ok_or_else(|| Error::UnknownConnection(name.to_owned()))
    }

    /// The default connection.
    #[must_use]
    pub fn default_connection(&self) -> &Connection {
        &self.default
    }

    /// [`Connection::encode`] on the default connection.
    ///
    /// # Errors
    ///
    /// See [`Connection::encode`].
    pub fn encode(&self, numbers: &[u64]) -> Result<String> {
        self.default_connection().encode(numbers)
    }

    /// [`Connection::encode_one`] on the default connection.
    ///
    /// # Errors
    ///
    /// See [`Connection::encode_one`].
    pub fn encode_one(&self, number: u64) -> Result<String> {
        self.default_connection().encode_one(number)
    }

    /// [`Connection::decode`] on the default connection.
    #[must_use]
    pub fn decode(&self, id: &str) -> Vec<u64> {
        self.default_connection().decode(id)
    }

    /// [`Connection::decode_one`] on the default connection.
    #[must_use]
    pub fn decode_one(&self, id: &str) -> Option<u64> {
        self.default_connection().decode_one(id)
    }
}
