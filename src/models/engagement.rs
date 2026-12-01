use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Like {
    pub id: i64,
    pub user_id: i64,
    pub post_id: i64,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub post: BelongsTo<Post>,
}

#[model]
pub struct Bookmark {
    pub id: i64,
    pub user_id: i64,
    pub post_id: i64,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub post: BelongsTo<Post>,
}

#[model]
pub struct Follow {
    pub id: i64,
    pub follower_id: i64,
    pub followed_id: i64,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "follower_id")]
    pub follower: BelongsTo<User>,
    #[belongs_to(foreign_key = "followed_id")]
    pub followed: BelongsTo<User>,
}

#[model]
pub struct Block {
    pub id: i64,
    pub blocker_id: i64,
    pub blocked_id: i64,
    pub created_at: Timestamp,
}

#[model]
pub struct Mute {
    pub id: i64,
    pub muter_id: i64,
    pub muted_id: i64,
    pub created_at: Timestamp,
}

#[model]
pub struct Hashtag {
    pub id: i64,
    pub tag: String,
    #[default]
    pub posts_count: i64,
    #[default]
    pub recent_count: i64,
    pub last_used_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct PostHashtag {
    pub id: i64,
    pub post_id: i64,
    pub hashtag_id: i64,
}
