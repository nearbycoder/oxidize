use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{feeds, social_graph};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let viewer_id = user.id;
    let (posts, trends, suggestions) = tokio::try_join!(
        feeds::bookmarks_feed(viewer_id, 50),
        social_graph::trending_hashtags_shared(6),
        social_graph::who_to_follow_shared(Some(viewer_id), 4),
    )?;

    Ok(inertia::render(
        "Bookmarks",
        props! {
            posts,
            trends,
            suggestions,
        },
    ))
}
