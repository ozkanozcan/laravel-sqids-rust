//! Sqids for [Laravel Rust](https://laravel.com/rust): short, unique, URL-safe ids from numbers.
//!
//! It is the counterpart of [`vinkla/laravel-hashids`](https://github.com/vinkla/laravel-hashids),
//! built on the modern [Sqids](https://sqids.org) algorithm (the official [`sqids`] crate) instead
//! of Hashids.
//!
//! The crate has two layers:
//!
//! - The **core** ([`SqidsManager`], [`Connection`], [`ConnectionConfig`], [`Error`]) does not
//!   depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the `sqids` config section
//!   read from `SQIDS_*` variables, the [`SqidsServiceProvider`], container helpers
//!   ([`encode_id`], [`decode_id`], ...) and route model binding by encoded id
//!   ([`EncodedModel`] with [`Encoded`]).

mod config;
mod error;
mod manager;

#[cfg(feature = "laravel")]
pub mod integration;

pub use config::{ConnectionConfig, DEFAULT_CONNECTION, ManagerConfig};
pub use error::{Error, Result};
pub use manager::{Connection, SqidsManager};

#[cfg(feature = "laravel")]
pub use integration::{
    Encoded, EncodedModel, SqidsConfig, SqidsServiceProvider, connection, decode, decode_id, encode, encode_id, manager,
};
