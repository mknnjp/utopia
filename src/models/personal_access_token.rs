use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use laravel::model::{create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: PasswordHash,
    pub abilities: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(PersonalAccessToken)]
pub struct PersonalAccessTokenFactory;

impl PersonalAccessTokenFactory {
    fn definition(
        fake: &mut laravel::model::Faker,
    ) -> impl laravel::model::IntoCreate<PersonalAccessToken> {
        create!(PersonalAccessToken {
            user_id: 1u64,
            name: fake.word(),
            token: "password",
            abilities: "*".to_string(),
            last_used_at: None,
            expires_at: None,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
