use laravel::broadcast::{Channels, Member};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Conversation, User};

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user_id}", user_channel);
    channel.private("conversations.{conversation}", conversation_channel);
    channel.presence("conversations.{conversation}", conversation_presence);
}

async fn user_channel(Params(user_id): Params<i64>, user: Authenticated<User>) -> bool {
    user.id == user_id
}

async fn conversation_channel(conversation: Conversation, user: Authenticated<User>) -> bool {
    conversation.includes(user.id)
}

async fn conversation_presence(
    conversation: Conversation,
    user: Authenticated<User>,
) -> laravel::Result<Option<Member>> {
    if !conversation.includes(user.id) {
        return Ok(None);
    }

    Ok(Some(Member::new(
        user.id.to_string(),
        json!({
            "id": user.id,
            "name": user.name,
            "handle": user.handle,
        }),
    )?))
}
