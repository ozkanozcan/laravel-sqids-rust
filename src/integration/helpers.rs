use ::laravel::container::Inject;

use crate::manager::{Connection, SqidsManager};

/// The [`SqidsManager`] singleton.
///
/// # Errors
///
/// Fails when [`SqidsServiceProvider`](crate::SqidsServiceProvider) is not registered or the
/// configuration is invalid.
pub async fn manager() -> ::laravel::Result<Inject<SqidsManager>> {
    ::laravel::resolve::<SqidsManager>().await
}

/// A copy of a named connection, like `Hashids::connection('name')`.
///
/// # Errors
///
/// Fails when the connection is not configured.
pub async fn connection(name: &str) -> ::laravel::Result<Connection> {
    Ok(manager().await?.connection(name)?.clone())
}

/// Encode numbers on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable or every candidate id is blocked.
pub async fn encode(numbers: &[u64]) -> ::laravel::Result<String> {
    Ok(manager().await?.encode(numbers)?)
}

/// Encode one number (a primary key) on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable or every candidate id is blocked.
pub async fn encode_id(number: u64) -> ::laravel::Result<String> {
    Ok(manager().await?.encode_one(number)?)
}

/// Decode an id on the default connection. Invalid ids give an empty vector.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn decode(id: &str) -> ::laravel::Result<Vec<u64>> {
    Ok(manager().await?.decode(id))
}

/// Decode an id that holds one number and is canonical, on the default connection.
///
/// # Errors
///
/// Fails when the manager is unavailable.
pub async fn decode_id(id: &str) -> ::laravel::Result<Option<u64>> {
    Ok(manager().await?.decode_one(id))
}
