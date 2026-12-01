use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::search::Searchable;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PostStatus {
    #[default]
    Published,
    Scheduled,
    Draft,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReplyPolicy {
    #[default]
    Everyone,
    Following,
    Mentioned,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    #[default]
    Image,
    Gif,
}

#[model(searchable)]
pub struct Post {
    pub id: i64,
    #[search(filterable)]
    pub user_id: i64,
    #[search]
    pub body: String,
    pub reply_to_id: Option<i64>,
    pub thread_root_id: Option<i64>,
    pub repost_of_id: Option<i64>,
    pub quote_of_id: Option<i64>,
    #[default]
    pub reply_policy: ReplyPolicy,
    #[default]
    pub is_sensitive: bool,
    #[default]
    pub status: PostStatus,
    pub scheduled_at: Option<Timestamp>,
    #[search(filterable, sortable)]
    pub published_at: Option<Timestamp>,
    pub edited_at: Option<Timestamp>,
    #[default]
    #[search(filterable, sortable)]
    pub likes_count: i64,
    #[default]
    pub reposts_count: i64,
    #[default]
    pub replies_count: i64,
    #[default]
    pub quotes_count: i64,
    #[default]
    pub bookmarks_count: i64,
    #[default]
    pub views_count: i64,
    pub link_preview_json: Option<String>,
    #[search(filterable, sortable)]
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub media: HasMany<MediaAttachment>,
    #[has_one]
    pub poll: HasOne<Option<Poll>>,
}

impl Searchable for Post {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.filter(Post::status.eq(PostStatus::Published) & Post::repost_of_id.is_null())
    }
}

#[model]
pub struct MediaAttachment {
    pub id: i64,
    pub user_id: i64,
    pub post_id: Option<i64>,
    pub direct_message_id: Option<i64>,
    #[default]
    pub disk: String,
    pub path: String,
    pub url: String,
    #[default]
    pub kind: MediaKind,
    pub mime_type: String,
    #[default]
    pub size_bytes: i64,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[default]
    pub alt_text: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Option<Post>>,
}

#[model]
pub struct Poll {
    pub id: i64,
    pub post_id: i64,
    pub expires_at: Timestamp,
    #[default]
    pub total_votes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
    #[has_many]
    pub options: HasMany<PollOption>,
}

#[model]
pub struct PollOption {
    pub id: i64,
    pub poll_id: i64,
    pub label: String,
    #[default]
    pub position: i32,
    #[default]
    pub votes_count: i64,

    #[belongs_to]
    pub poll: BelongsTo<Poll>,
}

#[model]
pub struct PollVote {
    pub id: i64,
    pub poll_id: i64,
    pub poll_option_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn update(user: &User, post: &Post) -> bool {
        user.id == post.user_id && post.repost_of_id.is_none()
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        user.id == post.user_id
    }

    pub fn pin(user: &User, post: &Post) -> bool {
        user.id == post.user_id && post.status == PostStatus::Published && post.repost_of_id.is_none()
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            user: User::factory(),
            body: fake.sentence(),
            status: PostStatus::Published,
            published_at: laravel::now(),
        })
    }

    pub fn scheduled(self, at: Timestamp) -> Self {
        self.state(move |post, _| {
            post.status(PostStatus::Scheduled)
                .scheduled_at(at)
                .published_at(None::<Timestamp>)
        })
    }
}
