use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::{posts, social_graph};
use crate::models::{Post, PostPolicy, PostStatus, ReplyPolicy, User};

#[laravel::input]
pub struct ThreadItemInput {
    pub body: Option<String>,
    #[serde(default)]
    pub media_ids: Vec<i64>,
    #[serde(default)]
    pub poll_options: Vec<String>,
    pub poll_duration_minutes: Option<i64>,
    #[serde(default)]
    pub is_sensitive: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePostInput {
    pub body: Option<String>,
    pub reply_to_id: Option<i64>,
    pub quote_of_id: Option<i64>,
    #[serde(default)]
    pub media_ids: Vec<i64>,
    #[serde(default)]
    pub poll_options: Vec<String>,
    pub poll_duration_minutes: Option<i64>,
    #[serde(default)]
    pub reply_policy: ReplyPolicy,
    #[serde(default)]
    pub is_sensitive: bool,
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub thread: Vec<ThreadItemInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePostInput {
    #[validate(required, max_length(4000))]
    pub body: String,
}

pub async fn show(mut post: Post, auth: Auth<User>, request: Request) -> laravel::Result<Page> {
    if post.repost_of_id.is_some()
        && let Some(orig_id) = post.repost_of_id
    {
        post = Post::find_or_fail(orig_id).await?;
    }

    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);

    if post.status != PostStatus::Published && viewer_id != Some(post.user_id) {
        return Err(laravel::abort(404));
    }

    if let Some(vid) = viewer_id
        && social_graph::is_blocked_either_way(vid, post.user_id).await?
    {
        return Err(laravel::abort(404));
    }

    if !request.prefetch() {
        let _ = update!(post { views_count += 1 }).await;
    }

    let mut ancestors = Vec::new();
    let mut cursor_parent = post.reply_to_id;
    let mut guard = 0;
    while let Some(pid) = cursor_parent
        && guard < 12
    {
        guard += 1;
        if let Some(parent) = Post::find(pid).await? {
            cursor_parent = parent.reply_to_id;
            ancestors.push(parent);
        } else {
            break;
        }
    }
    ancestors.reverse();

    let mut replies_query = Post::query()
        .filter(Post::reply_to_id.eq(post.id) & Post::status.eq(PostStatus::Published))
        .order_by(Post::likes_count.desc())
        .order_by(Post::published_at.asc())
        .limit(50);

    if let Some(vid) = viewer_id {
        let excluded = social_graph::excluded_user_ids(vid).await?;
        if !excluded.is_empty() {
            replies_query = replies_query.filter(Post::user_id.is_not_in(excluded));
        }
    }

    let replies_raw = replies_query.get().await?;
    let hydrated_main = posts::hydrate_posts(vec![post], viewer_id).await?;
    let post_view = hydrated_main.into_iter().next().or_abort(404)?;
    let ancestors_view = posts::hydrate_posts(ancestors, viewer_id).await?;
    let replies_view = posts::hydrate_posts(replies_raw, viewer_id).await?;

    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(6),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    Ok(inertia::render(
        "Posts/Show",
        props! {
            post => post_view,
            ancestors => ancestors_view,
            replies => replies_view,
            trends,
            suggestions,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePostInput>,
) -> laravel::Result<Redirect> {
    let scheduled_at = parse_optional_timestamp(input.scheduled_at.as_deref())?;
    let body = input.body.unwrap_or_default();

    if !input.thread.is_empty() {
        let mut items = Vec::with_capacity(input.thread.len() + 1);
        if !body.trim().is_empty() || !input.media_ids.is_empty() || input.quote_of_id.is_some() {
            items.push(posts::CreatePostParams {
                body,
                reply_to_id: input.reply_to_id,
                quote_of_id: input.quote_of_id,
                media_ids: input.media_ids,
                poll_options: input.poll_options,
                poll_duration_minutes: input.poll_duration_minutes,
                reply_policy: input.reply_policy,
                is_sensitive: input.is_sensitive,
                scheduled_at,
            });
        }

        for item in input.thread {
            let item_body = item.body.unwrap_or_default();
            if item_body.trim().is_empty() && item.media_ids.is_empty() {
                continue;
            }
            items.push(posts::CreatePostParams {
                body: item_body,
                reply_to_id: None,
                quote_of_id: None,
                media_ids: item.media_ids,
                poll_options: item.poll_options,
                poll_duration_minutes: item.poll_duration_minutes,
                reply_policy: input.reply_policy,
                is_sensitive: item.is_sensitive,
                scheduled_at,
            });
        }

        let created = posts::create_thread(&user, items).await?;
        let count = created.len();
        inertia::flash(
            "toast",
            if scheduled_at.is_some() {
                format!("Scheduled thread ({count} posts)!")
            } else {
                format!("Published thread ({count} posts)!")
            },
        )?;
        return Ok(Redirect::back());
    }

    let created = posts::create_post(
        &user,
        posts::CreatePostParams {
            body,
            reply_to_id: input.reply_to_id,
            quote_of_id: input.quote_of_id,
            media_ids: input.media_ids,
            poll_options: input.poll_options,
            poll_duration_minutes: input.poll_duration_minutes,
            reply_policy: input.reply_policy,
            is_sensitive: input.is_sensitive,
            scheduled_at,
        },
    )
    .await?;

    inertia::flash(
        "toast",
        if created.status == PostStatus::Scheduled {
            "Post scheduled via durable workflow!"
        } else {
            "Post published!"
        },
    )?;

    Ok(Redirect::back())
}

pub async fn update_post(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<UpdatePostInput>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;
    posts::edit_post(&user, post, &input.body).await?;
    inertia::flash("toast", "Post updated.")?;
    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;
    posts::delete_post(&user, post).await?;
    inertia::flash("toast", "Post deleted.")?;
    Ok(Redirect::back())
}

pub fn parse_optional_timestamp(raw: Option<&str>) -> laravel::Result<Option<Timestamp>> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    if let Ok(ts) = value.parse::<Timestamp>() {
        return Ok(Some(ts));
    }

    let normalized = if value.len() == 16 && value.contains('T') {
        format!("{value}:00Z")
    } else if value.len() == 19 && value.contains('T') {
        format!("{value}Z")
    } else {
        value.to_owned()
    };

    let ts = normalized.parse::<Timestamp>().map_err(|_| laravel::abort(422))?;
    Ok(Some(ts))
}
