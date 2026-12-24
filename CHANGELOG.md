# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.5] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.4] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.3] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.2] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release. The Sqids counterpart of the PHP package `vinkla/laravel-hashids`.

### Added

- `SqidsManager` with named connections (alphabet, minimum length and blocklist per connection) and a default
  connection, built on the official `sqids` crate. `Connection` has `encode`, `encode_one`, `decode` and `decode_one`.
- `decode_one` accepts only ids that hold exactly one number and are canonical, so a record cannot be reached through
  several spellings of its id.
- `laravel` feature (default): `SqidsConfig` section (`SQIDS_CONNECTION`, `SQIDS_ALPHABET`, `SQIDS_MIN_LENGTH`),
  `SqidsServiceProvider` (manager singleton, validated at boot), and the container helpers `encode`, `encode_id`,
  `decode`, `decode_id`, `connection` and `manager`.
- Route model binding by encoded id: implement `EncodedModel` for a model and take `Bound<Encoded<Post>>` in a
  handler. `Encoded` implements the framework's `RouteModel`, so it shares the framework's lookup and `404` behaviour.
