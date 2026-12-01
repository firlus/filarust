use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use filarust_support::{Record, Relationship};
use laravel::time::Timestamp;

use crate::models::User;

/// PHP: `Filament\Tests\Fixtures\Models\Post`.
#[model]
pub struct Post {
    pub id: i64,
    pub author_id: Option<i64>,
    pub title: String,
    pub content: Option<String>,
    #[default]
    pub is_published: bool,
    #[default]
    pub rating: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub author: BelongsTo<Option<User>>,
}

impl Record for Post {
    const TABLE: &'static str = "posts";
    const RELATIONSHIPS: &'static [Relationship] = &[Relationship::belongs_to("author", "users", "author_id")];
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post { title: fake.sentence(), content: fake.paragraph(), is_published: true, rating: 3 })
    }
}
