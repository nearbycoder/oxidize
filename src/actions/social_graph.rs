use std::collections::HashSet;

use laravel::cache;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::events::NotificationCreated;
use crate::models::{AppNotification, Block, Follow, Hashtag, Mute, NotificationKind, User, VerifiedKind};
use crate::support::hot_cache::{self, Shared};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserCard {
    pub id: i64,
    pub name: String,
    pub handle: String,
    pub bio: String,
    pub avatar_url: Option<String>,
    pub verified_kind: VerifiedKind,
    pub is_protected: bool,
    pub followers_count: i64,
    pub following_count: i64,
    pub posts_count: i64,
    pub is_following: bool,
    pub follows_viewer: bool,
    pub is_blocked: bool,
    pub is_muted: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrendingTag {
    pub tag: String,
    pub posts_count: i64,
    pub recent_count: i64,
}

pub async fn is_blocked_either_way(a: i64, b: i64) -> laravel::Result<bool> {
    let blocked = Block::first_where(
        (Block::blocker_id.eq(a) & Block::blocked_id.eq(b)) | (Block::blocker_id.eq(b) & Block::blocked_id.eq(a)),
    )
    .await?;
    Ok(blocked.is_some())
}

pub async fn excluded_user_ids(viewer_id: i64) -> laravel::Result<Vec<i64>> {
    let (blocked_by_me, blocked_me, muted_by_me) = tokio::try_join!(
        async {
            Block::query()
                .filter(Block::blocker_id.eq(viewer_id))
                .pluck(Block::blocked_id)
                .await
        },
        async {
            Block::query()
                .filter(Block::blocked_id.eq(viewer_id))
                .pluck(Block::blocker_id)
                .await
        },
        async {
            Mute::query()
                .filter(Mute::muter_id.eq(viewer_id))
                .pluck(Mute::muted_id)
                .await
        },
    )?;

    let mut set = HashSet::new();
    set.extend(blocked_by_me);
    set.extend(blocked_me);
    set.extend(muted_by_me);
    Ok(set.into_iter().collect())
}

pub async fn toggle_follow(follower: &User, target_id: i64) -> laravel::Result<bool> {
    if follower.id == target_id {
        return Err(laravel::abort(422));
    }

    if is_blocked_either_way(follower.id, target_id).await? {
        return Err(laravel::abort(403));
    }

    let mut target = User::find_or_fail(target_id).await?;
    let mut me = User::find_or_fail(follower.id).await?;

    if let Some(existing) =
        Follow::first_where(Follow::follower_id.eq(me.id) & Follow::followed_id.eq(target.id)).await?
    {
        existing.delete().await?;
        let new_following = (me.following_count - 1).max(0);
        let new_followers = (target.followers_count - 1).max(0);
        update!(me {
            following_count: new_following
        })
        .await?;
        update!(target {
            followers_count: new_followers
        })
        .await?;
        hot_cache::bump_feed_epoch();
        return Ok(false);
    }

    create!(Follow {
        follower_id: me.id,
        followed_id: target.id,
        created_at: laravel::now(),
    })
    .await?;

    update!(me { following_count += 1 }).await?;
    update!(target { followers_count += 1 }).await?;

    notify_user(
        target.id,
        Some(me.id),
        NotificationKind::Follow,
        None,
        format!("@{} followed you", me.handle),
    )
    .await?;

    hot_cache::bump_feed_epoch();
    Ok(true)
}

pub async fn toggle_block(blocker: &User, target_id: i64) -> laravel::Result<bool> {
    if blocker.id == target_id {
        return Err(laravel::abort(422));
    }

    let mut target = User::find_or_fail(target_id).await?;
    let mut me = User::find_or_fail(blocker.id).await?;

    if let Some(existing) = Block::first_where(Block::blocker_id.eq(me.id) & Block::blocked_id.eq(target.id)).await? {
        existing.delete().await?;
        hot_cache::bump_feed_epoch();
        return Ok(false);
    }

    create!(Block {
        blocker_id: me.id,
        blocked_id: target.id,
        created_at: laravel::now(),
    })
    .await?;

    if let Some(f1) = Follow::first_where(Follow::follower_id.eq(me.id) & Follow::followed_id.eq(target.id)).await? {
        f1.delete().await?;
        let next_following = (me.following_count - 1).max(0);
        let next_followers = (target.followers_count - 1).max(0);
        update!(me {
            following_count: next_following
        })
        .await?;
        update!(target {
            followers_count: next_followers
        })
        .await?;
    }

    if let Some(f2) = Follow::first_where(Follow::follower_id.eq(target.id) & Follow::followed_id.eq(me.id)).await? {
        f2.delete().await?;
        let next_followers = (me.followers_count - 1).max(0);
        let next_following = (target.following_count - 1).max(0);
        update!(me {
            followers_count: next_followers
        })
        .await?;
        update!(target {
            following_count: next_following
        })
        .await?;
    }

    hot_cache::bump_feed_epoch();
    Ok(true)
}

pub async fn toggle_mute(muter: &User, target_id: i64) -> laravel::Result<bool> {
    if muter.id == target_id {
        return Err(laravel::abort(422));
    }

    let _ = User::find_or_fail(target_id).await?;

    if let Some(existing) = Mute::first_where(Mute::muter_id.eq(muter.id) & Mute::muted_id.eq(target_id)).await? {
        existing.delete().await?;
        hot_cache::bump_feed_epoch();
        return Ok(false);
    }

    create!(Mute {
        muter_id: muter.id,
        muted_id: target_id,
        created_at: laravel::now(),
    })
    .await?;

    hot_cache::bump_feed_epoch();
    Ok(true)
}

pub async fn notify_user(
    recipient_id: i64,
    actor_id: Option<i64>,
    kind: NotificationKind,
    post_id: Option<i64>,
    message: String,
) -> laravel::Result<()> {
    if actor_id == Some(recipient_id) {
        return Ok(());
    }

    let notification = create!(AppNotification {
        user_id: recipient_id,
        actor_id,
        kind,
        post_id,
        message: message.clone(),
        created_at: laravel::now(),
    })
    .await?;

    let unread_count = unread_notifications_count(recipient_id).await.unwrap_or(0);

    let _ = NotificationCreated {
        notification_id: notification.id,
        user_id: recipient_id,
        kind: format!("{kind:?}").to_lowercase(),
        message,
        unread_count,
    }
    .dispatch()
    .await;

    Ok(())
}

pub async fn unread_notifications_count(user_id: i64) -> laravel::Result<i64> {
    let count = AppNotification::query()
        .filter(AppNotification::user_id.eq(user_id) & AppNotification::read_at.is_null())
        .count()
        .await?;
    Ok(count as i64)
}

pub async fn hydrate_user_cards(users: Vec<User>, viewer_id: Option<i64>) -> laravel::Result<Vec<UserCard>> {
    if users.is_empty() {
        return Ok(Vec::new());
    }

    let user_ids: Vec<i64> = users.iter().map(|u| u.id).collect();
    let mut following_set = HashSet::new();
    let mut follower_set = HashSet::new();
    let mut blocked_set = HashSet::new();
    let mut muted_set = HashSet::new();

    if let Some(vid) = viewer_id {
        let (following, followers, blocks, mutes) = Box::pin(async {
            tokio::try_join!(
                async {
                    Follow::query()
                        .filter(Follow::follower_id.eq(vid) & Follow::followed_id.is_in(user_ids.clone()))
                        .pluck(Follow::followed_id)
                        .await
                },
                async {
                    Follow::query()
                        .filter(Follow::followed_id.eq(vid) & Follow::follower_id.is_in(user_ids.clone()))
                        .pluck(Follow::follower_id)
                        .await
                },
                async {
                    Block::query()
                        .filter(Block::blocker_id.eq(vid) & Block::blocked_id.is_in(user_ids.clone()))
                        .pluck(Block::blocked_id)
                        .await
                },
                async {
                    Mute::query()
                        .filter(Mute::muter_id.eq(vid) & Mute::muted_id.is_in(user_ids.clone()))
                        .pluck(Mute::muted_id)
                        .await
                },
            )
        })
        .await?;
        following_set.extend(following);
        follower_set.extend(followers);
        blocked_set.extend(blocks);
        muted_set.extend(mutes);
    }

    Ok(users
        .into_iter()
        .map(|u| UserCard {
            is_following: following_set.contains(&u.id),
            follows_viewer: follower_set.contains(&u.id),
            is_blocked: blocked_set.contains(&u.id),
            is_muted: muted_set.contains(&u.id),
            id: u.id,
            name: u.name,
            handle: u.handle,
            bio: u.bio,
            avatar_url: u.avatar_url,
            verified_kind: u.verified_kind,
            is_protected: u.is_protected,
            followers_count: u.followers_count,
            following_count: u.following_count,
            posts_count: u.posts_count,
        })
        .collect())
}

pub async fn who_to_follow(viewer_id: Option<i64>, limit: usize) -> laravel::Result<Vec<UserCard>> {
    Ok((*who_to_follow_shared(viewer_id, limit).await?).clone())
}

pub async fn who_to_follow_shared(viewer_id: Option<i64>, limit: usize) -> laravel::Result<Shared<Vec<UserCard>>> {
    if let Some(cached) = hot_cache::get_suggestions(viewer_id, limit) {
        return Ok(cached);
    }

    let mut exclude = Vec::new();
    if let Some(vid) = viewer_id {
        exclude.push(vid);
        let (already, excluded) = tokio::try_join!(
            async {
                Follow::query()
                    .filter(Follow::follower_id.eq(vid))
                    .pluck(Follow::followed_id)
                    .await
            },
            excluded_user_ids(vid),
        )?;
        exclude.extend(already);
        exclude.extend(excluded);
    }

    let mut query = User::query()
        .order_by(User::followers_count.desc())
        .order_by(User::id.desc())
        .limit(limit as u64);

    if !exclude.is_empty() {
        query = query.filter(User::id.is_not_in(exclude));
    }

    let users = query.get().await?;
    let cards = hydrate_user_cards(users, viewer_id).await?;
    Ok(hot_cache::put_suggestions(viewer_id, limit, cards))
}

pub async fn trending_hashtags(limit: usize) -> laravel::Result<Vec<TrendingTag>> {
    Ok((*trending_hashtags_shared(limit).await?).clone())
}

pub async fn trending_hashtags_shared(limit: usize) -> laravel::Result<Shared<Vec<TrendingTag>>> {
    if let Some(cached) = hot_cache::get_trending(limit) {
        return Ok(cached);
    }

    let tags: Vec<TrendingTag> = if hot_cache::is_enabled() {
        let rows = Hashtag::query()
            .order_by(Hashtag::recent_count.desc())
            .order_by(Hashtag::posts_count.desc())
            .order_by(Hashtag::last_used_at.desc())
            .limit(limit as u64)
            .get()
            .await?;

        rows.into_iter()
            .map(|h| TrendingTag {
                tag: h.tag,
                posts_count: h.posts_count,
                recent_count: h.recent_count,
            })
            .collect()
    } else {
        let all: Vec<TrendingTag> = cache::remember("trending:hashtags", 2.minutes(), async || {
            let rows = Hashtag::query()
                .order_by(Hashtag::recent_count.desc())
                .order_by(Hashtag::posts_count.desc())
                .order_by(Hashtag::last_used_at.desc())
                .limit(15)
                .get()
                .await?;

            Ok::<_, laravel::Error>(
                rows.into_iter()
                    .map(|h| TrendingTag {
                        tag: h.tag,
                        posts_count: h.posts_count,
                        recent_count: h.recent_count,
                    })
                    .collect(),
            )
        })
        .await?;
        all.into_iter().take(limit).collect()
    };

    Ok(hot_cache::put_trending(limit, tags))
}
