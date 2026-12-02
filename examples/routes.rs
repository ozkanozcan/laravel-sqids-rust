//! Route model binding by Sqids id: `/posts/{post}` takes `/posts/86Rf07` instead of `/posts/1`.
//!
//! ```shell
//! SQIDS_MIN_LENGTH=6 cargo run --example routes
//! ```
//!
//! A real application registers the provider and routes in `src/app.rs`; this example boots a
//! minimal application and prints the link for one post.

use laravel::Application;
use laravel::routing::Bound;
use laravel_sqids::{Encoded, EncodedModel, SqidsServiceProvider};

#[derive(Clone)]
struct Post {
    id: u64,
    title: String,
}

impl EncodedModel for Post {
    const PARAMETER: &'static str = "post";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_by_id(id: u64) -> laravel::Result<Option<Self>> {
        // A real application loads the post from the database here.
        Ok((id == 7).then(|| Post {
            id,
            title: "Hello".to_owned(),
        }))
    }
}

// GET /posts/{post}
async fn show(Bound(post): Bound<Encoded<Post>>) -> String {
    post.title.clone()
}

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(SqidsServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/posts/{post}", show);
            });
        })
        .create();

    let post = Post {
        id: 7,
        title: "Hello".to_owned(),
    };
    let encoded = app.scope(async || post.encoded_id().await).await?;

    println!("/posts/{encoded}");

    Ok(())
}
