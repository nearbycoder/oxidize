use std::collections::HashSet;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::posts::{self, PostView};
use crate::actions::social_graph;
use crate::models::{Bookmark, Follow, Hashtag, Like, MediaAttachment, Post, PostHashtag, PostStatus, User};
use crate::support::hot_cache::{self, Shared};

#[derive(Clone, Debug, Serialize)]
pub struct AccountAnalytics {
    pub posts_count: i64,
    pub followers_count: i64,
    pub following_count: i64,
    pub total_likes: i64,
    pub total_reposts: i64,
    pub total_replies: i64,
    pub total_views: i64,
    pub total_bookmarks: i64,
    pub engagement_rate: f64,
    pub top_posts: Vec<PostView>,
}

pub async fn for_you_feed(viewer_id: Option<i64>, limit: usize, offset: usize) -> laravel::Result<Vec<PostView>> {
    Ok((*for_you_feed_shared(viewer_id, limit, offset).await?).clone())
}

pub async fn for_you_feed_shared(
    viewer_id: Option<i64>,
    limit: usize,
    offset: usize,
) -> laravel::Result<Shared<Vec<PostView>>> {
    let cache_key = (0u8, viewer_id, limit, offset);
    if let Some(cached) = hot_cache::get_feed(&cache_key) {
        return Ok(cached);
    }

    let (excluded, followed_set) = match viewer_id {
        Some(vid) => {
            let (excl, followed) = tokio::try_join!(social_graph::excluded_user_ids(vid), async {
                Follow::query()
                    .filter(Follow::follower_id.eq(vid))
                    .pluck(Follow::followed_id)
                    .await
            })?;
            (excl, followed.into_iter().collect::<HashSet<_>>())
        }
        None => (Vec::new(), HashSet::new()),
    };

    let fetch_limit = ((limit + offset) * 3).clamp(40, 200) as u64;

    let mut query = Post::query()
        .filter(Post::status.eq(PostStatus::Published) & Post::reply_to_id.is_null())
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(fetch_limit);

    if !excluded.is_empty() {
        query = query.filter(Post::user_id.is_not_in(excluded));
    }

    let candidates = query.get().await?;
    let now: Timestamp = laravel::now().into();

    let mut scored: Vec<(f64, Post)> = candidates
        .into_iter()
        .map(|post| {
            let published = post.published_at.unwrap_or(post.created_at);
            let age_hours = ((now.as_second() - published.as_second()).max(0) as f64) / 3600.0;
            let engagement = (post.likes_count as f64) * 2.0
                + (post.reposts_count as f64) * 4.0
                + (post.replies_count as f64) * 3.0
                + (post.quotes_count as f64) * 3.5
                + (post.bookmarks_count as f64) * 2.5
                + 1.0;
            let follow_boost = if followed_set.contains(&post.user_id) || viewer_id == Some(post.user_id) {
                2.2
            } else {
                1.0
            };
            let gravity = (age_hours + 2.0).powf(1.35);
            let score = (engagement * follow_boost) / gravity;
            (score, post)
        })
        .collect();

    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| b.1.id.cmp(&a.1.id)));

    let selected: Vec<Post> = scored.into_iter().skip(offset).take(limit).map(|(_, p)| p).collect();

    let hydrated = posts::hydrate_posts(selected, viewer_id).await?;
    Ok(hot_cache::put_feed(cache_key, hydrated))
}

pub async fn following_feed(viewer_id: i64, limit: usize, offset: usize) -> laravel::Result<Vec<PostView>> {
    Ok((*following_feed_shared(viewer_id, limit, offset).await?).clone())
}

pub async fn following_feed_shared(
    viewer_id: i64,
    limit: usize,
    offset: usize,
) -> laravel::Result<Shared<Vec<PostView>>> {
    let cache_key = (1u8, Some(viewer_id), limit, offset);
    if let Some(cached) = hot_cache::get_feed(&cache_key) {
        return Ok(cached);
    }

    let (excluded_vec, following_raw) = tokio::try_join!(social_graph::excluded_user_ids(viewer_id), async {
        Follow::query()
            .filter(Follow::follower_id.eq(viewer_id))
            .pluck(Follow::followed_id)
            .await
    })?;
    let excluded: HashSet<i64> = excluded_vec.into_iter().collect();

    let mut following: Vec<i64> = following_raw.into_iter().filter(|id| !excluded.contains(id)).collect();
    following.push(viewer_id);

    let raw = Post::query()
        .filter(Post::status.eq(PostStatus::Published) & Post::reply_to_id.is_null() & Post::user_id.is_in(following))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .offset(offset as u64)
        .limit(limit as u64)
        .get()
        .await?;

    let hydrated = posts::hydrate_posts(raw, Some(viewer_id)).await?;
    Ok(hot_cache::put_feed(cache_key, hydrated))
}

pub async fn hashtag_feed(tag: &str, viewer_id: Option<i64>, limit: usize) -> laravel::Result<Vec<PostView>> {
    let normalized = tag.trim().trim_start_matches('#').to_lowercase();
    let Some(hashtag) = Hashtag::first_where(Hashtag::tag.eq(&normalized)).await? else {
        return Ok(Vec::new());
    };

    let post_ids = PostHashtag::query()
        .filter(PostHashtag::hashtag_id.eq(hashtag.id))
        .pluck(PostHashtag::post_id)
        .await?;

    if post_ids.is_empty() {
        return Ok(Vec::new());
    }

    let mut query = Post::query()
        .filter(Post::id.is_in(post_ids) & Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(limit as u64);

    if let Some(vid) = viewer_id {
        let excluded = social_graph::excluded_user_ids(vid).await?;
        if !excluded.is_empty() {
            query = query.filter(Post::user_id.is_not_in(excluded));
        }
    }

    let raw = query.get().await?;
    posts::hydrate_posts(raw, viewer_id).await
}

pub async fn profile_posts(
    profile_user: &User,
    tab: &str,
    viewer_id: Option<i64>,
    limit: usize,
) -> laravel::Result<Vec<PostView>> {
    let raw = match tab {
        "replies" => {
            Post::query()
                .filter(
                    Post::user_id.eq(profile_user.id)
                        & Post::status.eq(PostStatus::Published)
                        & Post::repost_of_id.is_null(),
                )
                .order_by(Post::published_at.desc())
                .order_by(Post::id.desc())
                .limit(limit as u64)
                .get()
                .await?
        }
        "media" => {
            let media_post_ids: Vec<i64> = MediaAttachment::query()
                .filter(MediaAttachment::user_id.eq(profile_user.id) & MediaAttachment::post_id.is_not_null())
                .pluck(MediaAttachment::post_id)
                .await?
                .into_iter()
                .flatten()
                .collect();

            if media_post_ids.is_empty() {
                Vec::new()
            } else {
                Post::query()
                    .filter(Post::id.is_in(media_post_ids) & Post::status.eq(PostStatus::Published))
                    .order_by(Post::published_at.desc())
                    .order_by(Post::id.desc())
                    .limit(limit as u64)
                    .get()
                    .await?
            }
        }
        "likes" => {
            let liked_ids = Like::query()
                .filter(Like::user_id.eq(profile_user.id))
                .order_by(Like::created_at.desc())
                .limit(limit as u64)
                .pluck(Like::post_id)
                .await?;

            if liked_ids.is_empty() {
                Vec::new()
            } else {
                Post::query()
                    .filter(Post::id.is_in(liked_ids) & Post::status.eq(PostStatus::Published))
                    .order_by(Post::published_at.desc())
                    .order_by(Post::id.desc())
                    .get()
                    .await?
            }
        }
        _ => {
            let mut list = Post::query()
                .filter(
                    Post::user_id.eq(profile_user.id)
                        & Post::status.eq(PostStatus::Published)
                        & Post::reply_to_id.is_null(),
                )
                .order_by(Post::published_at.desc())
                .order_by(Post::id.desc())
                .limit(limit as u64)
                .get()
                .await?;

            if let Some(pinned_id) = profile_user.pinned_post_id {
                if let Some(pos) = list.iter().position(|p| p.id == pinned_id) {
                    let pinned = list.remove(pos);
                    list.insert(0, pinned);
                } else if let Some(pinned) = Post::find(pinned_id).await?
                    && pinned.status == PostStatus::Published
                {
                    list.insert(0, pinned);
                }
            }

            list
        }
    };

    posts::hydrate_posts(raw, viewer_id).await
}

pub async fn bookmarks_feed(viewer_id: i64, limit: usize) -> laravel::Result<Vec<PostView>> {
    let bookmarked_ids = Bookmark::query()
        .filter(Bookmark::user_id.eq(viewer_id))
        .order_by(Bookmark::created_at.desc())
        .limit(limit as u64)
        .pluck(Bookmark::post_id)
        .await?;

    if bookmarked_ids.is_empty() {
        return Ok(Vec::new());
    }

    let posts_map: std::collections::HashMap<i64, Post> = Post::query()
        .filter(Post::id.is_in(bookmarked_ids.clone()) & Post::status.eq(PostStatus::Published))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p))
        .collect();

    let ordered: Vec<Post> = bookmarked_ids
        .into_iter()
        .filter_map(|id| posts_map.get(&id).cloned())
        .collect();

    posts::hydrate_posts(ordered, Some(viewer_id)).await
}

pub async fn user_analytics(user: &User) -> laravel::Result<AccountAnalytics> {
    let user_posts = Post::query()
        .filter(Post::user_id.eq(user.id) & Post::status.eq(PostStatus::Published) & Post::repost_of_id.is_null())
        .order_by(Post::likes_count.desc())
        .order_by(Post::views_count.desc())
        .limit(200)
        .get()
        .await?;

    let mut total_likes = 0i64;
    let mut total_reposts = 0i64;
    let mut total_replies = 0i64;
    let mut total_views = 0i64;
    let mut total_bookmarks = 0i64;

    for p in &user_posts {
        total_likes += p.likes_count;
        total_reposts += p.reposts_count;
        total_replies += p.replies_count;
        total_views += p.views_count;
        total_bookmarks += p.bookmarks_count;
    }

    let engagements = total_likes + total_reposts + total_replies + total_bookmarks;
    let engagement_rate = if total_views > 0 {
        ((engagements as f64 / total_views as f64) * 10000.0).round() / 100.0
    } else {
        0.0
    };

    let top = user_posts.into_iter().take(5).collect();
    let top_posts = posts::hydrate_posts(top, Some(user.id)).await?;

    Ok(AccountAnalytics {
        posts_count: user.posts_count,
        followers_count: user.followers_count,
        following_count: user.following_count,
        total_likes,
        total_reposts,
        total_replies,
        total_views,
        total_bookmarks,
        engagement_rate,
        top_posts,
    })
}
