use laravel::cache;
use laravel::event::{Event, listener};
use laravel::model::{create, update};

use crate::actions::social_graph;
use crate::events::PostCreated;
use crate::models::{Hashtag, NotificationKind, Post, PostHashtag, PostStatus, User};
use crate::support::text;

#[listener]
pub async fn index_post_entities(event: Event<PostCreated>) -> laravel::Result<()> {
    let Some(post) = Post::find(event.post_id).await? else {
        return Ok(());
    };

    if post.status != PostStatus::Published || post.repost_of_id.is_some() {
        return Ok(());
    }

    sync_post_hashtags(&post).await?;
    notify_mentions(&post).await?;
    let _ = cache::forget("trending:hashtags").await;
    crate::support::hot_cache::bump_feed_epoch();

    Ok(())
}

pub async fn sync_post_hashtags(post: &Post) -> laravel::Result<()> {
    let tags = text::extract_hashtags(&post.body);
    if tags.is_empty() {
        return Ok(());
    }

    let now: laravel::time::Timestamp = laravel::now().into();

    for tag in tags {
        let hashtag = match Hashtag::first_where(Hashtag::tag.eq(&tag)).await? {
            Some(mut existing) => {
                update!(existing {
                    posts_count += 1,
                    recent_count += 1,
                    last_used_at: now,
                })
                .await?;
                existing
            }
            None => {
                create!(Hashtag {
                    tag: &tag,
                    posts_count: 1,
                    recent_count: 1,
                    last_used_at: now,
                })
                .await?
            }
        };

        let exists =
            PostHashtag::first_where(PostHashtag::post_id.eq(post.id) & PostHashtag::hashtag_id.eq(hashtag.id))
                .await?
                .is_some();

        if !exists {
            create!(PostHashtag {
                post_id: post.id,
                hashtag_id: hashtag.id,
            })
            .await?;
        }
    }

    Ok(())
}

async fn notify_mentions(post: &Post) -> laravel::Result<()> {
    let handles = text::extract_mentions(&post.body);
    if handles.is_empty() {
        return Ok(());
    }

    let Some(author) = User::find(post.user_id).await? else {
        return Ok(());
    };

    let mentioned_users = User::query().filter(User::handle.is_in(handles)).get().await?;

    for target in mentioned_users {
        if target.id == author.id {
            continue;
        }

        if social_graph::is_blocked_either_way(author.id, target.id).await? {
            continue;
        }

        social_graph::notify_user(
            target.id,
            Some(author.id),
            NotificationKind::Mention,
            Some(post.id),
            format!("@{} mentioned you", author.handle),
        )
        .await?;
    }

    Ok(())
}
