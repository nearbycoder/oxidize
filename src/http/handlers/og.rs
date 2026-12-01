use laravel::prelude::*;

use crate::models::{Hashtag, MediaAttachment, Poll, PollOption, Post, PostStatus, User, UserList};
use crate::support::og_image::{self, ListOgData, PostOgData, ProfileOgData};

fn png_response(bytes: Vec<u8>, max_age: u32) -> Response {
    Response::new(bytes)
        .with_header("content-type", "image/png")
        .with_header(
            "cache-control",
            format!("public, max-age={max_age}, stale-while-revalidate=86400"),
        )
}

pub async fn default_card() -> Response {
    let host = og_image::app_host();
    let bytes = og_image::cached_png(&format!("default:{host}"), false, || {
        og_image::render_default_card(&host)
    });
    png_response((*bytes).clone(), 86400)
}

pub async fn post_card(post: Post) -> laravel::Result<Response> {
    if post.status != PostStatus::Published {
        return Err(laravel::abort(404));
    }

    let (author, media_item, poll, quoted) = tokio::try_join!(
        User::find_or_fail(post.user_id),
        async {
            MediaAttachment::query()
                .filter(MediaAttachment::post_id.eq(post.id))
                .order_by(MediaAttachment::position.asc())
                .first()
                .await
        },
        async { Poll::first_where(Poll::post_id.eq(post.id)).await },
        async {
            if let Some(qid) = post.quote_of_id {
                Post::find(qid).await
            } else {
                Ok(None)
            }
        },
    )?;

    let poll_options = if let Some(p) = poll {
        let opts = PollOption::query()
            .filter(PollOption::poll_id.eq(p.id))
            .order_by(PollOption::position.asc())
            .get()
            .await?;
        let total = p.total_votes.max(0);
        opts.into_iter()
            .map(|o| {
                let pct = if total > 0 {
                    ((o.votes_count as f64 / total as f64) * 100.0).round() as u8
                } else {
                    0
                };
                (o.label, pct)
            })
            .collect()
    } else {
        Vec::new()
    };

    let (quoted_handle, quoted_body) = if let Some(q) = quoted {
        let q_author = User::find(q.user_id).await?;
        (q_author.map(|u| u.handle), Some(q.body))
    } else {
        (None, None)
    };

    let display_ts = post.published_at.unwrap_or(post.created_at);
    let date_label = display_ts.to_string().chars().take(10).collect::<String>();
    let host = og_image::app_host();
    let cache_key = format!(
        "post:{}:{}:{}:{}:{}:{}:{}:{}",
        post.id,
        post.updated_at,
        post.likes_count,
        post.reposts_count,
        post.replies_count,
        post.views_count,
        author.updated_at,
        host,
    );

    let bytes = og_image::cached_png(&cache_key, true, || {
        og_image::render_post_card(&PostOgData {
            post_id: post.id,
            body: &post.body,
            author_name: &author.name,
            author_handle: &author.handle,
            author_verified: author.verified_kind,
            author_avatar_url: author.avatar_url.as_deref(),
            date_label: &date_label,
            media_url: media_item.as_ref().map(|m| m.url.as_str()),
            is_sensitive: post.is_sensitive,
            quoted_author_handle: quoted_handle.as_deref(),
            quoted_body: quoted_body.as_deref(),
            poll_options,
            likes_count: post.likes_count,
            reposts_count: post.reposts_count + post.quotes_count,
            replies_count: post.replies_count,
            views_count: post.views_count,
            app_host: &host,
        })
    });

    Ok(png_response((*bytes).clone(), 300))
}

pub async fn profile_card(Params(handle): Params<String>) -> laravel::Result<Response> {
    let clean = handle.trim().trim_start_matches('@').to_lowercase();
    let user = User::first_where(User::handle.eq(&clean)).await?.or_abort(404)?;
    let host = og_image::app_host();
    let cache_key = format!(
        "profile:{}:{}:{}:{}:{}:{}",
        user.id, user.updated_at, user.followers_count, user.following_count, user.posts_count, host
    );

    let bytes = og_image::cached_png(&cache_key, true, || {
        og_image::render_profile_card(&ProfileOgData {
            name: &user.name,
            handle: &user.handle,
            verified: user.verified_kind,
            bio: &user.bio,
            avatar_url: user.avatar_url.as_deref(),
            banner_url: user.banner_url.as_deref(),
            followers_count: user.followers_count,
            following_count: user.following_count,
            posts_count: user.posts_count,
            app_host: &host,
        })
    });

    Ok(png_response((*bytes).clone(), 300))
}

pub async fn hashtag_card(Params(tag): Params<String>) -> laravel::Result<Response> {
    let clean = tag.trim().trim_start_matches('#').to_lowercase();
    if clean.is_empty() || clean.len() > 100 {
        return Err(laravel::abort(404));
    }

    let posts_count = Hashtag::first_where(Hashtag::tag.eq(&clean))
        .await?
        .map(|h| h.posts_count)
        .unwrap_or(0);
    let host = og_image::app_host();
    let cache_key = format!("hashtag:{clean}:{posts_count}:{host}");

    let bytes = og_image::cached_png(&cache_key, true, || {
        og_image::render_hashtag_card(&clean, posts_count, &host)
    });
    Ok(png_response((*bytes).clone(), 300))
}

pub async fn list_card(user_list: UserList) -> laravel::Result<Response> {
    if user_list.is_private {
        return Err(laravel::abort(404));
    }

    let owner = User::find_or_fail(user_list.owner_id).await?;
    let host = og_image::app_host();
    let cache_key = format!(
        "list:{}:{}:{}:{}",
        user_list.id, user_list.updated_at, user_list.members_count, host
    );

    let bytes = og_image::cached_png(&cache_key, true, || {
        og_image::render_list_card(&ListOgData {
            name: &user_list.name,
            owner_handle: &owner.handle,
            description: &user_list.description,
            members_count: user_list.members_count,
            app_host: &host,
        })
    });

    Ok(png_response((*bytes).clone(), 300))
}
