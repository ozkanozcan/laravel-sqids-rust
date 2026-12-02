//! Framework-independent settings, mirroring the `connections` array of `config/hashids.php`.

use std::collections::BTreeMap;
use std::fmt;

/// The connection used when none is named, like `default` in `config/hashids.php`.
pub const DEFAULT_CONNECTION: &str = "main";

/// Settings of one named connection.
///
/// ```
/// use laravel_sqids::ConnectionConfig;
///
/// let settings = ConnectionConfig::new().min_length(8).alphabet("k3G7QAe51FCsPW92uEOyq4Bi0Vx6zIhTjZpSMnoDtwYrLfmUavKcdHlJ8gbRXN");
/// # let _ = settings;
/// ```
#[derive(Clone, PartialEq, Eq, Default)]
pub struct ConnectionConfig {
    /// A shuffled alphabet. `None` uses the Sqids default. Treat a custom alphabet like a key:
    /// it is what makes your ids differ from everyone else's.
    pub alphabet: Option<String>,
    /// The minimum length of an id. `0` means no padding.
    pub min_length: u8,
    /// Words to avoid generating. `None` uses the Sqids default list; `Some(vec![])` disables it.
    pub blocklist: Option<Vec<String>>,
}

impl ConnectionConfig {
    /// Default settings: the Sqids alphabet, no padding, the default blocklist.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Use a custom alphabet.
    #[must_use]
    pub fn alphabet(mut self, alphabet: impl Into<String>) -> Self {
        self.alphabet = Some(alphabet.into());
        self
    }

    /// Pad ids to at least this many characters.
    #[must_use]
    pub fn min_length(mut self, min_length: u8) -> Self {
        self.min_length = min_length;
        self
    }

    /// Replace the blocklist.
    #[must_use]
    pub fn blocklist<I, S>(mut self, words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.blocklist = Some(words.into_iter().map(Into::into).collect());
        self
    }
}

impl fmt::Debug for ConnectionConfig {
    /// The alphabet is key material, so it is never printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectionConfig")
            .field("alphabet", &self.alphabet.as_ref().map(|_| "<redacted>"))
            .field("min_length", &self.min_length)
            .field("blocklist", &self.blocklist.as_ref().map(Vec::len))
            .finish()
    }
}

/// The default connection name and every named connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerConfig {
    /// The connection that [`SqidsManager::encode`](crate::SqidsManager::encode) and friends use.
    pub default: String,
    /// All connections by name.
    pub connections: BTreeMap<String, ConnectionConfig>,
}

impl Default for ManagerConfig {
    /// One `main` connection with default settings.
    fn default() -> Self {
        Self::single(ConnectionConfig::default())
    }
}

impl ManagerConfig {
    /// A manager with only the `main` connection.
    #[must_use]
    pub fn single(connection: ConnectionConfig) -> Self {
        Self {
            default: DEFAULT_CONNECTION.to_owned(),
            connections: BTreeMap::from([(DEFAULT_CONNECTION.to_owned(), connection)]),
        }
    }

    /// Add or replace a named connection.
    #[must_use]
    pub fn connection(mut self, name: impl Into<String>, connection: ConnectionConfig) -> Self {
        self.connections.insert(name.into(), connection);
        self
    }

    /// Choose the default connection.
    #[must_use]
    pub fn default_connection(mut self, name: impl Into<String>) -> Self {
        self.default = name.into();
        self
    }
}
