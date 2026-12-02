//! Typed errors.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while configuring or using Sqids.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The requested connection is not configured (`InvalidArgumentException` in vinkla/laravel-hashids).
    #[error("Sqids connection [{0}] not configured.")]
    UnknownConnection(String),
    /// A connection's settings were rejected by the `sqids` crate: alphabet too short, with
    /// repeated or multibyte characters.
    #[error("Sqids connection [{name}] is misconfigured: {source}")]
    InvalidConnection {
        /// The connection name.
        name: String,
        /// What the `sqids` crate rejected.
        #[source]
        source: sqids::Error,
    },
    /// Encoding failed, for example because every candidate id hit the blocklist.
    #[error("Sqids could not encode the numbers: {0}")]
    Encode(#[from] sqids::Error),
}
