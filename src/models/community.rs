use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Post, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Like,
    Reply,
    Repost,
    Quote,
    Mention,
    Follow,
    Dm,
}

#[model]
pub struct UserList {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    #[default]
    pub description: String,
    #[default]
    pub is_private: bool,
    pub banner_url: Option<String>,
    #[default]
    pub members_count: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_id")]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub members: HasMany<UserListMember>,
}

pub struct UserListPolicy;

#[policy]
impl UserListPolicy {
    pub fn view(user: &User, list: &UserList) -> bool {
        !list.is_private || list.owner_id == user.id
    }

    pub fn update(user: &User, list: &UserList) -> bool {
        list.owner_id == user.id
    }

    pub fn delete(user: &User, list: &UserList) -> bool {
        list.owner_id == user.id
    }
}

#[model]
pub struct UserListMember {
    pub id: i64,
    pub user_list_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct AppNotification {
    pub id: i64,
    pub user_id: i64,
    pub actor_id: Option<i64>,
    pub kind: NotificationKind,
    pub post_id: Option<i64>,
    #[default]
    pub message: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "actor_id")]
    pub actor: BelongsTo<Option<User>>,
    #[belongs_to]
    pub post: BelongsTo<Option<Post>>,
}

#[model]
pub struct Conversation {
    pub id: i64,
    pub user_one_id: i64,
    pub user_two_id: i64,
    pub last_message_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_one_id")]
    pub user_one: BelongsTo<User>,
    #[belongs_to(foreign_key = "user_two_id")]
    pub user_two: BelongsTo<User>,
    #[has_many]
    pub messages: HasMany<DirectMessage>,
}

impl Conversation {
    pub fn includes(&self, user_id: i64) -> bool {
        self.user_one_id == user_id || self.user_two_id == user_id
    }

    pub fn peer_id(&self, user_id: i64) -> i64 {
        if self.user_one_id == user_id {
            self.user_two_id
        } else {
            self.user_one_id
        }
    }
}

pub struct ConversationPolicy;

#[policy]
impl ConversationPolicy {
    pub fn view(user: &User, conversation: &Conversation) -> bool {
        conversation.includes(user.id)
    }

    pub fn send(user: &User, conversation: &Conversation) -> bool {
        conversation.includes(user.id)
    }
}

#[model]
pub struct DirectMessage {
    pub id: i64,
    pub conversation_id: i64,
    pub sender_id: i64,
    pub body: String,
    pub media_url: Option<String>,
    pub media_kind: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "sender_id")]
    pub sender: BelongsTo<User>,
}
