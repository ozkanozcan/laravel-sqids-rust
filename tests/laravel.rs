//! The Laravel Rust integration: provider, config section, container, helpers and route binding.
#![cfg(feature = "laravel")]

use std::sync::Arc;

use laravel::foundation::ApplicationBuilder;
use laravel::routing::Bound;
use laravel::testing::prelude::*;
use laravel_sqids::{
    ConnectionConfig, Encoded, EncodedModel, ManagerConfig, SqidsConfig, SqidsManager, SqidsServiceProvider,
};

const ALPHABET: &str = "k3G7QAe51FCsPW92uEOyq4Bi0Vx6zIhTjZpSMnoDtwYrLfmUavKcdHlJ8gbRXN";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(SqidsServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_manager_is_resolved_from_the_container(app: Application) -> laravel::Result<()> {
    let sqids = app.resolve::<SqidsManager>().await;

    assert_eq!(sqids.default_name(), "main");
    assert_eq!(sqids.encode(&[1, 2, 3])?, "86Rf07");

    Ok(())
}

#[laravel::test(app = create)]
async fn the_manager_is_a_singleton(app: Application) -> laravel::Result<()> {
    let first: Arc<SqidsManager> = app.resolve::<SqidsManager>().await.into();
    let second: Arc<SqidsManager> = app.resolve::<SqidsManager>().await.into();

    assert!(Arc::ptr_eq(&first, &second));

    Ok(())
}

#[laravel::test]
async fn the_config_section_reads_the_environment_variables() {
    let app = configure()
        .with_envs([("SQIDS_ALPHABET", ALPHABET), ("SQIDS_MIN_LENGTH", "9")])
        .create();

    let section = app.config().section::<SqidsConfig>().clone();
    let manager = app.resolve::<SqidsManager>().await;
    let id = manager.encode_one(1).expect("encodes");

    assert_eq!(section.min_length, 9);
    assert_eq!(section.alphabet.as_deref(), Some(ALPHABET));
    assert!(id.len() >= 9);
    assert!(id.chars().all(|c| ALPHABET.contains(c)));
    assert!(!format!("{section:?}").contains(ALPHABET));
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = create();
    let section = app.config().section::<SqidsConfig>().clone();

    assert_eq!(section.default, "main");
    assert_eq!(section.alphabet, None);
    assert_eq!(section.min_length, 0);
    assert!(section.connections.is_empty());
}

#[laravel::test]
async fn named_connections_come_from_the_section_and_the_default_can_be_chosen() {
    let app = configure()
        .with_env("SQIDS_CONNECTION", "public")
        .with_config(|config, _| {
            config
                .section_mut::<SqidsConfig>()
                .connections
                .insert("public".to_owned(), ConnectionConfig::new().min_length(11));
        })
        .create();

    let manager = app.resolve::<SqidsManager>().await;

    assert_eq!(manager.default_name(), "public");
    assert!(manager.encode_one(5).expect("encodes").len() >= 11);
    assert_eq!(
        manager.connection("main").expect("env connection").encode_one(5),
        SqidsManager::new(ManagerConfig::default())
            .expect("defaults")
            .encode_one(5)
    );
}

#[laravel::test]
async fn an_invalid_alphabet_stops_the_application_at_boot() {
    let app = configure().with_env("SQIDS_ALPHABET", "ab").create();
    let error = app.boot().await.expect_err("boot fails").to_string();

    assert!(error.contains("main"), "{error}");
}

#[laravel::test(app = create)]
async fn the_helpers_use_the_container(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        assert_eq!(laravel_sqids::encode(&[1, 2, 3]).await?, "86Rf07");
        assert_eq!(laravel_sqids::encode_id(1).await?, "Uk");
        assert_eq!(laravel_sqids::decode("86Rf07").await?, vec![1, 2, 3]);
        assert_eq!(laravel_sqids::decode_id("Uk").await?, Some(1));
        assert_eq!(laravel_sqids::decode_id("86Rf07").await?, None);
        assert_eq!(laravel_sqids::connection("main").await?.encode_one(0)?, "bM");
        assert!(laravel_sqids::connection("nope").await.is_err());

        Ok::<_, laravel::Error>(())
    })
    .await
}

#[derive(Clone, Debug)]
struct Post {
    id: u64,
}

impl EncodedModel for Post {
    const PARAMETER: &'static str = "post";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_by_id(id: u64) -> laravel::Result<Option<Self>> {
        Ok((1..=3).contains(&id).then_some(Post { id }))
    }
}

#[derive(Clone, Debug)]
struct Secret {
    id: u64,
}

impl EncodedModel for Secret {
    const PARAMETER: &'static str = "secret";
    const CONNECTION: Option<&'static str> = Some("secrets");

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_by_id(id: u64) -> laravel::Result<Option<Self>> {
        Ok(Some(Secret { id }))
    }
}

async fn show_post(Bound(post): Bound<Encoded<Post>>) -> String {
    format!("post {}", post.id)
}

async fn show_secret(Bound(secret): Bound<Encoded<Secret>>) -> String {
    format!("secret {}", secret.id)
}

fn routed() -> Application {
    configure()
        .with_config(|config, _| {
            config
                .section_mut::<SqidsConfig>()
                .connections
                .insert("secrets".to_owned(), ConnectionConfig::new().alphabet(ALPHABET));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{post}", show_post);
                route.get("/secrets/{secret}", show_secret);
            });
        })
        .create()
}

#[tokio::test]
async fn a_route_parameter_takes_an_encoded_id() {
    let app = routed();
    let id = app
        .scope(async || Post { id: 2 }.encoded_id().await)
        .await
        .expect("encodes");

    app.get(format!("/posts/{id}")).await.assert_ok().assert_see("post 2");
}

#[tokio::test]
async fn invalid_unknown_and_non_canonical_ids_answer_404() {
    let app = routed();

    // Plain numbers, nonsense, an id for a record that does not exist, a multi-number id and a
    // non-canonical spelling of id 1 are all 404.
    for value in ["2", "laravel", "bM", "86Rf07", "art"] {
        app.get(format!("/posts/{value}")).await.assert_not_found();
    }
    let missing = app
        .scope(async || laravel_sqids::encode_id(99).await)
        .await
        .expect("encodes");
    app.get(format!("/posts/{missing}")).await.assert_not_found();
}

#[tokio::test]
async fn a_model_can_pick_its_connection() {
    let app = routed();
    let id = app
        .scope(async || Secret { id: 5 }.encoded_id().await)
        .await
        .expect("encodes");
    let default_id = app
        .scope(async || laravel_sqids::encode_id(5).await)
        .await
        .expect("encodes");

    assert_ne!(id, default_id);
    app.get(format!("/secrets/{id}"))
        .await
        .assert_ok()
        .assert_see("secret 5");
    app.get(format!("/secrets/{default_id}")).await.assert_not_found();
}
