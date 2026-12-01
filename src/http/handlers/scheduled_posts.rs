use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::posts;
use crate::models::{Post, PostPolicy, PostStatus, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let raw = Post::query()
        .filter(Post::user_id.eq(user.id) & Post::status.eq(PostStatus::Scheduled))
        .order_by(Post::scheduled_at.asc())
        .get()
        .await?;

    let scheduled = posts::hydrate_posts(raw, Some(user.id)).await?;

    Ok(inertia::render("Scheduled", props! { scheduled }))
}

pub async fn publish_now(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;
    posts::publish_scheduled_post(post.id).await?;
    inertia::flash("toast", "Scheduled post published now!")?;
    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;
    posts::delete_post(&user, post).await?;
    inertia::flash("toast", "Scheduled post cancelled.")?;
    Ok(Redirect::back())
}
