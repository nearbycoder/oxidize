use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::search::Searchable;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum VerifiedKind {
    #[default]
    None,
    Blue,
    Gold,
    Dev,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dim,
    #[default]
    LightsOut,
}

#[model(searchable)]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[search]
    pub name: String,
    #[search(prefix)]
    pub handle: String,
    #[serde(skip)]
    pub email: String,
    #[serde(skip)]
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    #[default]
    #[search]
    pub bio: String,
    #[default]
    pub location: String,
    #[default]
    pub website: String,
    pub avatar_url: Option<String>,
    pub banner_url: Option<String>,
    #[default]
    pub verified_kind: VerifiedKind,
    #[default]
    pub is_protected: bool,
    pub pinned_post_id: Option<i64>,
    #[default]
    pub followers_count: i64,
    #[default]
    pub following_count: i64,
    #[default]
    pub posts_count: i64,
    #[default]
    pub theme: ThemeMode,
    #[search(filterable, sortable)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Searchable for User {}

impl User {
    pub fn avatar_display(&self) -> String {
        self.avatar_url.clone().unwrap_or_default()
    }
}

#[model]
pub struct SocialAccount {
    pub id: i64,
    pub user_id: i64,
    pub provider: String,
    pub provider_id: String,
    pub provider_nickname: Option<String>,
    pub provider_avatar: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub token_prefix: String,
    #[default]
    pub abilities: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        let raw_username = fake.unique().user_name();
        let handle: String = raw_username
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(24)
            .collect();
        let handle = if handle.is_empty() {
            format!("user_{}", laravel::str::random(8).to_lowercase())
        } else {
            handle
        };

        create!(User {
            name: fake.name(),
            handle,
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            bio: fake.sentence(),
            verified_kind: VerifiedKind::None,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn verified(self, kind: VerifiedKind) -> Self {
        self.state(move |user, _| user.verified_kind(kind))
    }
}
