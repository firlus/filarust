use filarust_fixtures::models::{Post, User};
use laravel::testing::prelude::*;

fn create() -> Application {
    filarust_fixtures::with_database(Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))).create()
}

#[laravel::test(app = create)]
async fn factories_create_related_models(_app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::author, &author).create().await?;

    assert_eq!(post.author_id, Some(author.id));
    assert_eq!(author.posts().count().await?, 1);
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = create)]
async fn each_test_starts_with_an_empty_database(_app: Application) -> laravel::Result<()> {
    assert_eq!(User::query().count().await?, 0);

    Ok(())
}
