use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{feeds, social_graph};
use crate::models::{Post, PostStatus, User};

#[laravel::query]
pub struct TimelineQuery {
    #[default = "for_you".to_string()]
    pub tab: String,
    #[default = 0]
    pub offset: usize,
}

#[laravel::auth::page(home)]
pub async fn index(auth: Auth<User>, Query(query): Query<TimelineQuery>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);

    let tab = if query.tab == "following" && viewer_id.is_some() {
        "following".to_owned()
    } else {
        "for_you".to_owned()
    };

    let posts = if tab == "following" {
        feeds::following_feed_shared(viewer_id.unwrap(), 25, query.offset).await?
    } else {
        feeds::for_you_feed_shared(viewer_id, 25, query.offset).await?
    };

    let scheduled_count = match viewer_id {
        Some(vid) => {
            Post::query()
                .filter(Post::user_id.eq(vid) & Post::status.eq(PostStatus::Scheduled))
                .count()
                .await? as i64
        }
        None => 0,
    };

    let max_chars = match &viewer {
        Some(u) => crate::actions::posts::max_post_length(u).await,
        None => 280,
    };

    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(8),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    Ok(inertia::render(
        "Home",
        props! {
            tab,
            posts,
            scheduled_count,
            max_chars,
            trends,
            suggestions,
        },
    ))
}
