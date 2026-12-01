use std::collections::{HashMap, HashSet};

use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::actions::posts::AuthorSummary;
use crate::actions::social_graph;
use crate::events::DirectMessageCreated;
use crate::models::{Block, Conversation, DirectMessage, Follow, NotificationKind, User, VerifiedKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DmRelation {
    Mutual,
    Following,
    Follower,
    Other,
}

impl DmRelation {
    fn rank(self) -> u8 {
        match self {
            Self::Mutual => 0,
            Self::Following => 1,
            Self::Follower => 2,
            Self::Other => 3,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DmRecipient {
    pub id: i64,
    pub name: String,
    pub handle: String,
    pub avatar_url: Option<String>,
    pub verified_kind: VerifiedKind,
    pub relation: DmRelation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub id: i64,
    pub peer: AuthorSummary,
    pub last_message: Option<DirectMessageView>,
    pub unread_count: i64,
    pub last_message_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DirectMessageView {
    pub id: i64,
    pub conversation_id: i64,
    pub sender_id: i64,
    pub sender_handle: String,
    pub body: String,
    pub media_url: Option<String>,
    pub media_kind: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

pub async fn find_or_create_conversation(user_id: i64, peer_id: i64) -> laravel::Result<Conversation> {
    if user_id == peer_id {
        return Err(laravel::abort(422));
    }

    if social_graph::is_blocked_either_way(user_id, peer_id).await? {
        return Err(laravel::abort(403));
    }

    let _ = User::find_or_fail(peer_id).await?;
    let (one, two) = if user_id < peer_id {
        (user_id, peer_id)
    } else {
        (peer_id, user_id)
    };

    if let Some(existing) =
        Conversation::first_where(Conversation::user_one_id.eq(one) & Conversation::user_two_id.eq(two)).await?
    {
        return Ok(existing);
    }

    create!(Conversation {
        user_one_id: one,
        user_two_id: two,
    })
    .await
}

pub async fn send_message(
    sender: &User,
    mut conversation: Conversation,
    body: &str,
    media_url: Option<String>,
    media_kind: Option<String>,
) -> laravel::Result<DirectMessage> {
    if !conversation.includes(sender.id) {
        return Err(laravel::abort(403));
    }

    let recipient_id = conversation.peer_id(sender.id);
    if social_graph::is_blocked_either_way(sender.id, recipient_id).await? {
        return Err(laravel::abort(403));
    }

    let trimmed = body.trim();
    if trimmed.is_empty() && media_url.is_none() {
        return Err(laravel::abort(422));
    }

    let now: Timestamp = laravel::now().into();
    let message = create!(DirectMessage {
        conversation_id: conversation.id,
        sender_id: sender.id,
        body: trimmed,
        media_url: media_url.clone(),
        media_kind: media_kind.clone(),
        created_at: now,
    })
    .await?;

    update!(conversation { last_message_at: now }).await?;

    let _ = DirectMessageCreated {
        message_id: message.id,
        conversation_id: conversation.id,
        sender_id: sender.id,
        sender_handle: sender.handle.clone(),
        recipient_id,
        body: trimmed.to_owned(),
        media_url,
        media_kind,
    }
    .dispatch()
    .await;

    let _ = social_graph::notify_user(
        recipient_id,
        Some(sender.id),
        NotificationKind::Dm,
        None,
        format!("@{} sent you a message", sender.handle),
    )
    .await;

    Ok(message)
}

pub async fn list_conversations_for(user_id: i64) -> laravel::Result<Vec<ConversationSummary>> {
    let conversations = Conversation::query()
        .filter(Conversation::user_one_id.eq(user_id) | Conversation::user_two_id.eq(user_id))
        .order_by(Conversation::last_message_at.desc())
        .order_by(Conversation::id.desc())
        .get()
        .await?;

    if conversations.is_empty() {
        return Ok(Vec::new());
    }

    let peer_ids: Vec<i64> = conversations.iter().map(|c| c.peer_id(user_id)).collect();
    let users: HashMap<i64, User> = User::query()
        .filter(User::id.is_in(peer_ids))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, u))
        .collect();

    let mut out = Vec::with_capacity(conversations.len());
    for conv in conversations {
        let peer_id = conv.peer_id(user_id);
        let Some(peer) = users.get(&peer_id) else {
            continue;
        };

        let last_msg = DirectMessage::query()
            .filter(DirectMessage::conversation_id.eq(conv.id))
            .order_by(DirectMessage::created_at.desc())
            .order_by(DirectMessage::id.desc())
            .first()
            .await?;

        let unread = DirectMessage::query()
            .filter(
                DirectMessage::conversation_id.eq(conv.id)
                    & DirectMessage::sender_id.ne(user_id)
                    & DirectMessage::read_at.is_null(),
            )
            .count()
            .await? as i64;

        let last_message = last_msg.map(|m| DirectMessageView {
            id: m.id,
            conversation_id: m.conversation_id,
            sender_id: m.sender_id,
            sender_handle: if m.sender_id == peer.id {
                peer.handle.clone()
            } else {
                "you".to_owned()
            },
            body: m.body,
            media_url: m.media_url,
            media_kind: m.media_kind,
            read_at: m.read_at,
            created_at: m.created_at,
        });

        out.push(ConversationSummary {
            id: conv.id,
            peer: AuthorSummary::from(peer),
            last_message,
            unread_count: unread,
            last_message_at: conv.last_message_at,
        });
    }

    Ok(out)
}

pub async fn load_conversation_messages(
    conversation: &Conversation,
    viewer_id: i64,
    mark_read: bool,
) -> laravel::Result<Vec<DirectMessageView>> {
    if !conversation.includes(viewer_id) {
        return Err(laravel::abort(403));
    }

    if mark_read {
        let unread_query = DirectMessage::query().filter(
            DirectMessage::conversation_id.eq(conversation.id)
                & DirectMessage::sender_id.ne(viewer_id)
                & DirectMessage::read_at.is_null(),
        );
        update!(unread_query {
            read_at: laravel::now()
        })
        .await?;
    }

    let messages = DirectMessage::query()
        .filter(DirectMessage::conversation_id.eq(conversation.id))
        .order_by(DirectMessage::created_at.asc())
        .order_by(DirectMessage::id.asc())
        .limit(100)
        .get()
        .await?;

    let users: HashMap<i64, User> = User::query()
        .filter(User::id.is_in([conversation.user_one_id, conversation.user_two_id]))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, u))
        .collect();

    Ok(messages
        .into_iter()
        .map(|m| DirectMessageView {
            id: m.id,
            conversation_id: m.conversation_id,
            sender_id: m.sender_id,
            sender_handle: users.get(&m.sender_id).map(|u| u.handle.clone()).unwrap_or_default(),
            body: m.body,
            media_url: m.media_url,
            media_kind: m.media_kind,
            read_at: m.read_at,
            created_at: m.created_at,
        })
        .collect())
}

pub async fn unread_dm_count(user_id: i64) -> laravel::Result<i64> {
    let conv_ids = Conversation::query()
        .filter(Conversation::user_one_id.eq(user_id) | Conversation::user_two_id.eq(user_id))
        .pluck(Conversation::id)
        .await?;

    if conv_ids.is_empty() {
        return Ok(0);
    }

    let count = DirectMessage::query()
        .filter(
            DirectMessage::conversation_id.is_in(conv_ids)
                & DirectMessage::sender_id.ne(user_id)
                & DirectMessage::read_at.is_null(),
        )
        .count()
        .await?;

    Ok(count as i64)
}

async fn load_dm_graph(user_id: i64) -> laravel::Result<(HashSet<i64>, HashSet<i64>, HashSet<i64>)> {
    let (following, followers, blocked_by_me, blocked_me) = Box::pin(async {
        tokio::try_join!(
            async {
                Follow::query()
                    .filter(Follow::follower_id.eq(user_id))
                    .pluck(Follow::followed_id)
                    .await
            },
            async {
                Follow::query()
                    .filter(Follow::followed_id.eq(user_id))
                    .pluck(Follow::follower_id)
                    .await
            },
            async {
                Block::query()
                    .filter(Block::blocker_id.eq(user_id))
                    .pluck(Block::blocked_id)
                    .await
            },
            async {
                Block::query()
                    .filter(Block::blocked_id.eq(user_id))
                    .pluck(Block::blocker_id)
                    .await
            },
        )
    })
    .await?;

    let following_set: HashSet<i64> = following.into_iter().collect();
    let follower_set: HashSet<i64> = followers.into_iter().collect();
    let mut blocked_set: HashSet<i64> = blocked_by_me.into_iter().collect();
    blocked_set.extend(blocked_me);

    Ok((following_set, follower_set, blocked_set))
}

fn classify_relation(user_id: i64, following: &HashSet<i64>, followers: &HashSet<i64>) -> DmRelation {
    match (following.contains(&user_id), followers.contains(&user_id)) {
        (true, true) => DmRelation::Mutual,
        (true, false) => DmRelation::Following,
        (false, true) => DmRelation::Follower,
        (false, false) => DmRelation::Other,
    }
}

fn to_recipient(user: User, following: &HashSet<i64>, followers: &HashSet<i64>) -> DmRecipient {
    let relation = classify_relation(user.id, following, followers);
    DmRecipient {
        id: user.id,
        name: user.name,
        handle: user.handle,
        avatar_url: user.avatar_url,
        verified_kind: user.verified_kind,
        relation,
    }
}

pub async fn list_dm_contacts(user_id: i64, limit: usize) -> laravel::Result<Vec<DmRecipient>> {
    let (following, followers, blocked) = load_dm_graph(user_id).await?;

    let contact_ids: Vec<i64> = following
        .iter()
        .chain(followers.iter())
        .copied()
        .filter(|id| *id != user_id && !blocked.contains(id))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    if contact_ids.is_empty() {
        return Ok(Vec::new());
    }

    let users = User::query()
        .filter(User::id.is_in(contact_ids))
        .order_by(User::followers_count.desc())
        .order_by(User::id.asc())
        .limit(limit as u64)
        .get()
        .await?;

    let mut recipients: Vec<DmRecipient> = users
        .into_iter()
        .map(|u| to_recipient(u, &following, &followers))
        .collect();

    recipients.sort_by(|a, b| {
        a.relation
            .rank()
            .cmp(&b.relation.rank())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.handle.to_lowercase().cmp(&b.handle.to_lowercase()))
    });

    Ok(recipients)
}

pub async fn search_dm_recipients(user_id: i64, query: &str, limit: usize) -> laravel::Result<Vec<DmRecipient>> {
    let clean = query.trim().trim_start_matches('@');
    if clean.is_empty() {
        return list_dm_contacts(user_id, limit).await;
    }

    let (following, followers, blocked) = load_dm_graph(user_id).await?;
    let mut exclude: Vec<i64> = blocked.into_iter().collect();
    exclude.push(user_id);

    let users = User::query()
        .filter((User::handle.contains(clean) | User::name.contains(clean)) & User::id.is_not_in(exclude))
        .order_by(User::followers_count.desc())
        .order_by(User::id.asc())
        .limit((limit * 2) as u64)
        .get()
        .await?;

    let clean_lower = clean.to_lowercase();
    let mut recipients: Vec<DmRecipient> = users
        .into_iter()
        .map(|u| to_recipient(u, &following, &followers))
        .collect();

    recipients.sort_by(|a, b| {
        let a_exact = a.handle.eq_ignore_ascii_case(clean);
        let b_exact = b.handle.eq_ignore_ascii_case(clean);
        let a_prefix = a.handle.to_lowercase().starts_with(&clean_lower);
        let b_prefix = b.handle.to_lowercase().starts_with(&clean_lower);

        b_exact
            .cmp(&a_exact)
            .then_with(|| a.relation.rank().cmp(&b.relation.rank()))
            .then_with(|| b_prefix.cmp(&a_prefix))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.handle.to_lowercase().cmp(&b.handle.to_lowercase()))
    });

    recipients.truncate(limit);
    Ok(recipients)
}
