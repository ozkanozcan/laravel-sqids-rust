# laravel-sqids

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

[Sqids](https://sqids.org) for [Laravel Rust](https://laravel.com/rust): short, unique, URL-safe ids from numbers, with
named connections, a container singleton, encode and decode helpers and route model binding by encoded id. It is the
counterpart of the PHP package [`vinkla/laravel-hashids`](https://github.com/vinkla/laravel-hashids), built on the
modern Sqids algorithm (the official [`sqids`](https://crates.io/crates/sqids) crate) instead of Hashids.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core does not depend on the framework.

Coming from Hashids and need to keep existing URLs? Use the sibling crate `laravel-hashids`, which is compatible with
ids produced by PHP Hashids.

## Installation

```shell
cargo add laravel-sqids
```

Use only the core, without Laravel Rust:

```shell
cargo add laravel-sqids --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_sqids::SqidsServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(SqidsServiceProvider);
})
```

The provider registers the `sqids` config section and a `SqidsManager` singleton. The manager is built at boot, so an
invalid alphabet stops the application from starting instead of failing on the first request.

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `SQIDS_ALPHABET` | Sqids default | Alphabet of the `main` connection: at least 3 unique single-byte characters. |
| `SQIDS_MIN_LENGTH` | `0` | Minimum id length of the `main` connection (0 to 255). |
| `SQIDS_CONNECTION` | `main` | The default connection name. |

A custom alphabet is key material: keep it out of logs and version control. `Debug` output redacts it.

More named connections (the `connections` array of `config/hashids.php`) are set in code, in `src/app.rs`:

```rust
use laravel_sqids::{ConnectionConfig, SqidsConfig};

Application::configure().with_config(|config, _| {
    config.section_mut::<SqidsConfig>().connections.insert(
        "public".to_owned(),
        ConnectionConfig::new().min_length(10).blocklist(["badword"]),
    );
})
```

`blocklist` replaces the default list; omit it to keep the default. An entry named `main` replaces the one built from
the environment.

## Encoding and decoding

```rust
let id = laravel_sqids::encode_id(42).await?;            // default connection, one number
let id = laravel_sqids::encode(&[1, 2, 3]).await?;       // "86Rf07"
let numbers = laravel_sqids::decode("86Rf07").await?;    // vec![1, 2, 3]
let post_id = laravel_sqids::decode_id("Uk").await?;     // Some(1), None for anything else

let public = laravel_sqids::connection("public").await?; // like Hashids::connection('public')
let id = public.encode_one(42)?;
```

`decode_id` returns a number only when the id holds exactly one number and is the canonical id for it. Sqids can decode
several strings to the same number; refusing the others gives each record one URL.

Or inject the manager: `Inject<SqidsManager>`, `laravel::resolve::<SqidsManager>().await?`.

## Route model binding by encoded id

Laravel Rust's route model binding has an extension point, the `RouteModel` trait. `Encoded<T>` implements it, so a
route like `/posts/{post}` can take `/posts/86Rf07`:

```rust
use laravel::routing::Bound;
use laravel_sqids::{Encoded, EncodedModel};

impl EncodedModel for Post {
    const PARAMETER: &'static str = "post";
    // const CONNECTION: Option<&'static str> = Some("public"); // default: the default connection

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_by_id(id: u64) -> laravel::Result<Option<Self>> {
        Post::find(id).await
    }
}

// GET /posts/{post}
pub async fn show(Bound(post): Bound<Encoded<Post>>) -> String {
    post.title.clone()
}

// Build links: post.encoded_id().await?
```

An id that does not decode, is not canonical, or names no record answers `404`. The framework's once-per-request lookup
is shared. `Encoded<T>` dereferences to the model.

## Plain Rust

```rust
use laravel_sqids::{ConnectionConfig, ManagerConfig, SqidsManager};

let sqids = SqidsManager::new(
    ManagerConfig::default().connection("public", ConnectionConfig::new().min_length(10)),
)?;

let id = sqids.encode_one(42)?;
assert_eq!(sqids.decode_one(&id), Some(42));
```

## Feature flags

| Feature | Default | Enables |
| --- | --- | --- |
| `laravel` | yes | `SqidsConfig`, `SqidsServiceProvider`, the container helpers and route binding. Depends on `laravel-rust` with default features off. |

## Testing

```shell
cargo test
cargo test --no-default-features
```

In an application test, build the app with `SqidsServiceProvider` and `.with_envs([("SQIDS_MIN_LENGTH", "8")])`, then
request `/posts/{encoded}` with `app.get(..)`. See `tests/laravel.rs` for a full example.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-sqids-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
