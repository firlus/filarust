use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use filarust_support::{Record, Relationship};
use laravel::time::Timestamp;

use crate::models::Post;

/// PHP: `Filament\Tests\Fixtures\Models\User`.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "author_id")]
    pub posts: HasMany<Post>,
}

impl Record for User {
    const TABLE: &'static str = "users";
    const RELATIONSHIPS: &'static [Relationship] = &[Relationship::has_many("posts", "posts", "author_id")];
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }
}
