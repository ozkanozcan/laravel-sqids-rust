//! Encode and decode ids without the framework.
//!
//! ```shell
//! cargo run --example plain --no-default-features
//! ```

use laravel_sqids::{ConnectionConfig, ManagerConfig, SqidsManager};

fn main() -> laravel_sqids::Result<()> {
    let sqids = SqidsManager::new(
        ManagerConfig::default()
            .connection("public", ConnectionConfig::new().min_length(10))
            .default_connection("main"),
    )?;

    let id = sqids.encode_one(42)?;
    println!("42 -> {id} -> {:?}", sqids.decode_one(&id));

    let padded = sqids.connection("public")?.encode(&[1, 2, 3])?;
    println!(
        "[1, 2, 3] on `public` -> {padded} -> {:?}",
        sqids.connection("public")?.decode(&padded)
    );

    Ok(())
}
