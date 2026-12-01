use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::social_graph;
use crate::models::User;

pub async fn toggle_follow(
    Authenticated(user): Authenticated<User>,
    target: User,
    request: Request,
) -> laravel::Result<Response> {
    let following = social_graph::toggle_follow(&user, target.id).await?;
    if request.wants_json() && !request.headers().contains_key("x-inertia") {
        return Ok(Json(json!({ "following": following })).into_response());
    }
    inertia::flash(
        "toast",
        if following {
            format!("Following @{}", target.handle)
        } else {
            format!("Unfollowed @{}", target.handle)
        },
    )?;
    Ok(Redirect::back().into_response())
}

pub async fn toggle_block(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    let blocked = social_graph::toggle_block(&user, target.id).await?;
    inertia::flash(
        "toast",
        if blocked {
            format!("Blocked @{}", target.handle)
        } else {
            format!("Unblocked @{}", target.handle)
        },
    )?;
    Ok(Redirect::back())
}

pub async fn toggle_mute(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    let muted = social_graph::toggle_mute(&user, target.id).await?;
    inertia::flash(
        "toast",
        if muted {
            format!("Muted @{}", target.handle)
        } else {
            format!("Unmuted @{}", target.handle)
        },
    )?;
    Ok(Redirect::back())
}
