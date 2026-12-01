use std::sync::Arc;

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{feeds, posts, social_graph};
use crate::models::{MediaAttachment, Post, PostStatus, User};
use crate::support::hot_cache::{self, CachedExplorePage, Shared};

#[laravel::query]
pub struct ExploreQuery {
    #[default]
    pub q: String,
    #[default = "top".to_string()]
    pub tab: String,
}

pub async fn index(auth: Auth<User>, Query(query): Query<ExploreQuery>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);
    let trimmed = query.q.trim().to_owned();
    let tab = query.tab.clone();

    let cache_key = (trimmed.clone(), tab.clone(), viewer_id);
    let cached = if let Some(hit) = hot_cache::get_explore(&cache_key) {
        hit
    } else {
        let (post_results, user_results) = if trimmed.is_empty() {
            let (top, people) = tokio::try_join!(
                feeds::for_you_feed_shared(viewer_id, 20, 0),
                social_graph::who_to_follow_shared(viewer_id, 8),
            )?;
            (top, people)
        } else if trimmed.starts_with('#') && tab != "people" {
            let tagged = feeds::hashtag_feed(&trimmed, viewer_id, 30).await?;
            (Shared(Arc::new(tagged)), Shared(Arc::new(Vec::new())))
        } else {
            let excluded = match viewer_id {
                Some(vid) => social_graph::excluded_user_ids(vid).await?,
                None => Vec::new(),
            };

            let clean_user_q = trimmed.trim_start_matches('@');
            let (mut raw_posts, mut matched_users) = tokio::try_join!(
                async {
                    let mut search = Post::search(&trimmed).limit(30);
                    if tab == "latest" {
                        search = search.latest(Post::published_at);
                    } else {
                        search = search.order_by(Post::likes_count.desc());
                    }
                    search.get().await
                },
                async { User::search(clean_user_q).limit(15).get().await },
            )?;

            if !excluded.is_empty() {
                raw_posts.retain(|p| !excluded.contains(&p.user_id));
                matched_users.retain(|u| !excluded.contains(&u.id));
            }

            if tab == "media" {
                let ids: Vec<i64> = raw_posts.iter().map(|p| p.id).collect();
                let with_media: std::collections::HashSet<i64> = if ids.is_empty() {
                    std::collections::HashSet::new()
                } else {
                    MediaAttachment::query()
                        .filter(MediaAttachment::post_id.is_in(ids))
                        .pluck(MediaAttachment::post_id)
                        .await?
                        .into_iter()
                        .flatten()
                        .collect()
                };
                raw_posts.retain(|p| with_media.contains(&p.id));
            }

            let (hydrated_posts, hydrated_users) = tokio::try_join!(
                posts::hydrate_posts(raw_posts, viewer_id),
                social_graph::hydrate_user_cards(matched_users, viewer_id),
            )?;
            (Shared(Arc::new(hydrated_posts)), Shared(Arc::new(hydrated_users)))
        };

        hot_cache::put_explore(
            cache_key,
            CachedExplorePage {
                posts: post_results,
                users: user_results,
            },
        )
    };

    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(12),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    Ok(inertia::render(
        "Explore",
        props! {
            query => trimmed,
            tab,
            posts => cached.posts.clone(),
            users => cached.users.clone(),
            trends,
            suggestions,
        },
    ))
}

pub async fn hashtag(auth: Auth<User>, Params(tag): Params<String>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);
    let clean_tag = tag.trim().trim_start_matches('#').to_lowercase();
    let (posts, trends, suggestions) = tokio::try_join!(
        feeds::hashtag_feed(&clean_tag, viewer_id, 30),
        social_graph::trending_hashtags_shared(10),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    let _ = PostStatus::Published;

    Ok(inertia::render(
        "Explore",
        props! {
            query => format!("#{clean_tag}"),
            tab => "top",
            posts,
            users => Vec::<social_graph::UserCard>::new(),
            trends,
            suggestions,
        },
    ))
}
