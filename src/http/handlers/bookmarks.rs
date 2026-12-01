use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{feeds, social_graph};
use crate::models::User;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let viewer_id = user.id;
    let posts = feeds::bookmarks_feed(viewer_id, 50).await?;

    Ok(inertia::render(
        "Bookmarks",
        props! {
            posts,
            trends => inertia::defer(async || social_graph::trending_hashtags(6).await),
            suggestions => inertia::defer(async move || social_graph::who_to_follow(Some(viewer_id), 4).await),
        },
    ))
}
