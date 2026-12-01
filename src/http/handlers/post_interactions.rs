use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::posts;
use crate::models::{Poll, Post, PostPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct VotePollInput {
    pub option_id: i64,
}

pub async fn toggle_like(
    Authenticated(user): Authenticated<User>,
    post: Post,
    request: Request,
) -> laravel::Result<Response> {
    let (liked, likes_count) = posts::toggle_like(&user, post.id).await?;
    if request.wants_json() && !request.headers().contains_key("x-inertia") {
        return Ok(Json(json!({ "liked": liked, "likes_count": likes_count })).into_response());
    }
    Ok(Redirect::back().into_response())
}

pub async fn toggle_repost(
    Authenticated(user): Authenticated<User>,
    post: Post,
    request: Request,
) -> laravel::Result<Response> {
    let (reposted, reposts_count) = posts::toggle_repost(&user, post.id).await?;
    if request.wants_json() && !request.headers().contains_key("x-inertia") {
        return Ok(Json(json!({ "reposted": reposted, "reposts_count": reposts_count })).into_response());
    }
    inertia::flash("toast", if reposted { "Reposted!" } else { "Removed repost." })?;
    Ok(Redirect::back().into_response())
}

pub async fn toggle_bookmark(
    Authenticated(user): Authenticated<User>,
    post: Post,
    request: Request,
) -> laravel::Result<Response> {
    let (bookmarked, bookmarks_count) = posts::toggle_bookmark(&user, post.id).await?;
    if request.wants_json() && !request.headers().contains_key("x-inertia") {
        return Ok(Json(json!({ "bookmarked": bookmarked, "bookmarks_count": bookmarks_count })).into_response());
    }
    inertia::flash(
        "toast",
        if bookmarked {
            "Saved to Bookmarks."
        } else {
            "Removed from Bookmarks."
        },
    )?;
    Ok(Redirect::back().into_response())
}

pub async fn toggle_pin(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::pin, &post).await?;
    let pinned = posts::pin_post(&user, post.id).await?;
    inertia::flash(
        "toast",
        if pinned {
            "Pinned post to your profile."
        } else {
            "Unpinned post."
        },
    )?;
    Ok(Redirect::back())
}

pub async fn vote_poll(
    Authenticated(user): Authenticated<User>,
    poll: Poll,
    Valid(input): Valid<VotePollInput>,
) -> laravel::Result<Redirect> {
    posts::vote_poll(&user, poll.id, input.option_id).await?;
    Ok(Redirect::back())
}
