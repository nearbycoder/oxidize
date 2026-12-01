use std::collections::{HashMap, HashSet};

use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::actions::social_graph;
use crate::events::PostCreated;
use crate::features;
use crate::models::{
    Bookmark, Follow, Like, MediaAttachment, MediaKind, NotificationKind, Poll, PollOption, PollVote, Post, PostStatus,
    ReplyPolicy, User, VerifiedKind,
};
use crate::support::hot_cache;
use crate::support::text::{self, LinkPreview};
use crate::workflows::PublishScheduledPost;

#[derive(Clone, Debug, Default)]
pub struct CreatePostParams {
    pub body: String,
    pub reply_to_id: Option<i64>,
    pub quote_of_id: Option<i64>,
    pub media_ids: Vec<i64>,
    pub poll_options: Vec<String>,
    pub poll_duration_minutes: Option<i64>,
    pub reply_policy: ReplyPolicy,
    pub is_sensitive: bool,
    pub scheduled_at: Option<Timestamp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthorSummary {
    pub id: i64,
    pub name: String,
    pub handle: String,
    pub avatar_url: Option<String>,
    pub verified_kind: VerifiedKind,
    pub bio: String,
    pub followers_count: i64,
    pub following_count: i64,
}

impl From<&User> for AuthorSummary {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            handle: user.handle.clone(),
            avatar_url: user.avatar_url.clone(),
            verified_kind: user.verified_kind,
            bio: user.bio.clone(),
            followers_count: user.followers_count,
            following_count: user.following_count,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MediaView {
    pub id: i64,
    pub url: String,
    pub kind: MediaKind,
    pub mime_type: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub alt_text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PollOptionView {
    pub id: i64,
    pub label: String,
    pub votes_count: i64,
    pub percentage: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PollView {
    pub id: i64,
    pub expires_at: Timestamp,
    pub is_expired: bool,
    pub total_votes: i64,
    pub viewer_vote_option_id: Option<i64>,
    pub options: Vec<PollOptionView>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EmbeddedPostView {
    pub id: i64,
    pub body: String,
    pub author: AuthorSummary,
    pub media: Vec<MediaView>,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub is_sensitive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PostView {
    pub id: i64,
    pub body: String,
    pub author: AuthorSummary,
    pub reply_to_id: Option<i64>,
    pub reply_to_handle: Option<String>,
    pub thread_root_id: Option<i64>,
    pub reposted_by: Option<AuthorSummary>,
    pub repost_wrapper_id: Option<i64>,
    pub quoted_post: Option<EmbeddedPostView>,
    pub media: Vec<MediaView>,
    pub poll: Option<PollView>,
    pub link_preview: Option<LinkPreview>,
    pub reply_policy: ReplyPolicy,
    pub is_sensitive: bool,
    pub status: PostStatus,
    pub scheduled_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
    pub edited_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub likes_count: i64,
    pub reposts_count: i64,
    pub replies_count: i64,
    pub quotes_count: i64,
    pub bookmarks_count: i64,
    pub views_count: i64,
    pub is_liked: bool,
    pub is_reposted: bool,
    pub is_bookmarked: bool,
    pub is_pinned: bool,
    pub can_edit: bool,
    pub can_delete: bool,
}

pub async fn max_post_length(user: &User) -> usize {
    if user.features().active(features::long_form_posts).await.unwrap_or(false) {
        4000
    } else {
        280
    }
}

pub async fn create_post(author: &User, params: CreatePostParams) -> laravel::Result<Post> {
    let body = params.body.trim().to_owned();
    let max_len = max_post_length(author).await;

    if body.chars().count() > max_len {
        return Err(laravel::abort(422));
    }

    if body.is_empty() && params.media_ids.is_empty() && params.quote_of_id.is_none() {
        return Err(laravel::abort(422));
    }

    if params.media_ids.len() > 4 {
        return Err(laravel::abort(422));
    }

    let clean_poll_options: Vec<String> = params
        .poll_options
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .take(4)
        .collect();

    if !clean_poll_options.is_empty() && clean_poll_options.len() < 2 {
        return Err(laravel::abort(422));
    }

    let mut thread_root_id = None;
    let mut parent_post = None;

    if let Some(reply_id) = params.reply_to_id {
        let parent = Post::find_or_fail(reply_id).await?;
        if social_graph::is_blocked_either_way(author.id, parent.user_id).await? {
            return Err(laravel::abort(403));
        }

        enforce_reply_policy(author, &parent).await?;
        thread_root_id = Some(parent.thread_root_id.unwrap_or(parent.id));
        parent_post = Some(parent);
    }

    let mut quoted_post = None;
    if let Some(quote_id) = params.quote_of_id {
        let target = Post::find_or_fail(quote_id).await?;
        if social_graph::is_blocked_either_way(author.id, target.user_id).await? {
            return Err(laravel::abort(403));
        }
        quoted_post = Some(target);
    }

    let now: Timestamp = laravel::now().into();
    let is_scheduled = params.scheduled_at.is_some_and(|at| at > now);
    let status = if is_scheduled {
        PostStatus::Scheduled
    } else {
        PostStatus::Published
    };
    let published_at = if is_scheduled { None } else { Some(now) };
    let link_preview_json = text::build_link_preview(&body).and_then(|p| serde_json::to_string(&p).ok());

    let post = create!(Post {
        user_id: author.id,
        body: &body,
        reply_to_id: params.reply_to_id,
        thread_root_id,
        quote_of_id: params.quote_of_id,
        reply_policy: params.reply_policy,
        is_sensitive: params.is_sensitive,
        status,
        scheduled_at: params.scheduled_at,
        published_at,
        link_preview_json,
    })
    .await?;

    for (pos, media_id) in params.media_ids.iter().enumerate() {
        if let Some(mut media) = MediaAttachment::first_where(
            MediaAttachment::id.eq(*media_id)
                & MediaAttachment::user_id.eq(author.id)
                & MediaAttachment::post_id.is_null(),
        )
        .await?
        {
            update!(media {
                post_id: post.id,
                position: pos as i32,
            })
            .await?;
        }
    }

    if clean_poll_options.len() >= 2 {
        let minutes = params.poll_duration_minutes.unwrap_or(1440).clamp(5, 10080);
        let expires_at = now + minutes.minutes();
        let poll = create!(Poll {
            post_id: post.id,
            expires_at,
        })
        .await?;

        for (pos, label) in clean_poll_options.iter().enumerate() {
            create!(PollOption {
                poll_id: poll.id,
                label: label.chars().take(80).collect::<String>(),
                position: pos as i32,
            })
            .await?;
        }
    }

    if is_scheduled {
        if let Some(at) = params.scheduled_at {
            let _ = PublishScheduledPost {
                post_id: post.id,
                scheduled_at: at,
            }
            .start()
            .await;
        }
    } else {
        finalize_published_post(author, &post, parent_post, quoted_post).await?;
    }

    Ok(post)
}

pub async fn create_thread(author: &User, items: Vec<CreatePostParams>) -> laravel::Result<Vec<Post>> {
    if items.is_empty() || items.len() > 25 {
        return Err(laravel::abort(422));
    }

    let mut created = Vec::with_capacity(items.len());
    let mut prev_id: Option<i64> = None;

    for mut item in items {
        if let Some(pid) = prev_id {
            item.reply_to_id = Some(pid);
        }
        let post = create_post(author, item).await?;
        prev_id = Some(post.id);
        created.push(post);
    }

    Ok(created)
}

pub async fn publish_scheduled_post(post_id: i64) -> laravel::Result<bool> {
    let Some(mut post) = Post::find(post_id).await? else {
        return Ok(false);
    };

    if post.status != PostStatus::Scheduled {
        return Ok(false);
    }

    let now = laravel::now();
    update!(post {
        status: PostStatus::Published,
        published_at: now,
    })
    .await?;

    let Some(author) = User::find(post.user_id).await? else {
        return Ok(true);
    };

    let parent_post = match post.reply_to_id {
        Some(id) => Post::find(id).await?,
        None => None,
    };
    let quoted_post = match post.quote_of_id {
        Some(id) => Post::find(id).await?,
        None => None,
    };

    finalize_published_post(&author, &post, parent_post, quoted_post).await?;

    Ok(true)
}

async fn finalize_published_post(
    author: &User,
    post: &Post,
    parent_post: Option<Post>,
    quoted_post: Option<Post>,
) -> laravel::Result<()> {
    if let Some(mut author_row) = User::find(author.id).await? {
        update!(author_row { posts_count += 1 }).await?;
    }

    if let Some(mut parent) = parent_post {
        update!(parent { replies_count += 1 }).await?;
        social_graph::notify_user(
            parent.user_id,
            Some(author.id),
            NotificationKind::Reply,
            Some(post.id),
            format!("@{} replied to your post", author.handle),
        )
        .await?;
    }

    if let Some(mut quoted) = quoted_post {
        update!(quoted { quotes_count += 1 }).await?;
        social_graph::notify_user(
            quoted.user_id,
            Some(author.id),
            NotificationKind::Quote,
            Some(post.id),
            format!("@{} quoted your post", author.handle),
        )
        .await?;
    }

    PostCreated {
        post_id: post.id,
        user_id: author.id,
        author_handle: author.handle.clone(),
        is_reply: post.reply_to_id.is_some(),
        is_repost: post.repost_of_id.is_some(),
    }
    .dispatch()
    .await?;

    hot_cache::bump_feed_epoch();

    Ok(())
}

async fn enforce_reply_policy(author: &User, parent: &Post) -> laravel::Result<()> {
    if parent.user_id == author.id {
        return Ok(());
    }

    match parent.reply_policy {
        ReplyPolicy::Everyone => Ok(()),
        ReplyPolicy::Following => {
            let parent_follows_author =
                Follow::first_where(Follow::follower_id.eq(parent.user_id) & Follow::followed_id.eq(author.id))
                    .await?
                    .is_some();

            if !parent_follows_author {
                return Err(laravel::abort(403));
            }
            Ok(())
        }
        ReplyPolicy::Mentioned => {
            let mentioned = text::extract_mentions(&parent.body);
            if !mentioned.contains(&author.handle.to_lowercase()) {
                return Err(laravel::abort(403));
            }
            Ok(())
        }
    }
}

pub async fn edit_post(user: &User, mut post: Post, new_body: &str) -> laravel::Result<Post> {
    if post.user_id != user.id || post.repost_of_id.is_some() {
        return Err(laravel::abort(403));
    }

    let trimmed = new_body.trim();
    let max_len = max_post_length(user).await;
    if trimmed.is_empty() || trimmed.chars().count() > max_len {
        return Err(laravel::abort(422));
    }

    let link_preview_json = text::build_link_preview(trimmed).and_then(|p| serde_json::to_string(&p).ok());

    update!(post {
        body: trimmed,
        edited_at: laravel::now(),
        link_preview_json,
    })
    .await?;

    crate::listeners::sync_post_hashtags(&post).await?;
    hot_cache::bump_feed_epoch();

    Ok(post)
}

pub async fn delete_post(user: &User, post: Post) -> laravel::Result<()> {
    if post.user_id != user.id {
        return Err(laravel::abort(403));
    }

    if let Some(reply_to_id) = post.reply_to_id
        && let Some(mut parent) = Post::find(reply_to_id).await?
    {
        let next = (parent.replies_count - 1).max(0);
        update!(parent { replies_count: next }).await?;
    }

    if let Some(repost_of_id) = post.repost_of_id
        && let Some(mut orig) = Post::find(repost_of_id).await?
    {
        let next = (orig.reposts_count - 1).max(0);
        update!(orig { reposts_count: next }).await?;
    }

    if let Some(quote_of_id) = post.quote_of_id
        && let Some(mut orig) = Post::find(quote_of_id).await?
    {
        let next = (orig.quotes_count - 1).max(0);
        update!(orig { quotes_count: next }).await?;
    }

    if let Some(mut author) = User::find(user.id).await? {
        let next_count = if post.status == PostStatus::Published && post.repost_of_id.is_none() {
            (author.posts_count - 1).max(0)
        } else {
            author.posts_count
        };
        let next_pinned = if author.pinned_post_id == Some(post.id) {
            None
        } else {
            author.pinned_post_id
        };
        update!(author {
            posts_count: next_count,
            pinned_post_id: next_pinned,
        })
        .await?;
    }

    post.delete().await?;
    hot_cache::bump_feed_epoch();
    Ok(())
}

pub async fn toggle_like(user: &User, post_id: i64) -> laravel::Result<(bool, i64)> {
    let mut post = Post::find_or_fail(post_id).await?;
    if social_graph::is_blocked_either_way(user.id, post.user_id).await? {
        return Err(laravel::abort(403));
    }

    if let Some(existing) = Like::first_where(Like::user_id.eq(user.id) & Like::post_id.eq(post.id)).await? {
        existing.delete().await?;
        let next = (post.likes_count - 1).max(0);
        update!(post { likes_count: next }).await?;
        hot_cache::bump_feed_epoch();
        return Ok((false, post.likes_count));
    }

    create!(Like {
        user_id: user.id,
        post_id: post.id,
        created_at: laravel::now(),
    })
    .await?;

    update!(post { likes_count += 1 }).await?;

    social_graph::notify_user(
        post.user_id,
        Some(user.id),
        NotificationKind::Like,
        Some(post.id),
        format!("@{} liked your post", user.handle),
    )
    .await?;

    hot_cache::bump_feed_epoch();
    Ok((true, post.likes_count))
}

pub async fn toggle_repost(user: &User, post_id: i64) -> laravel::Result<(bool, i64)> {
    let mut target = Post::find_or_fail(post_id).await?;
    if target.repost_of_id.is_some() {
        return Err(laravel::abort(422));
    }
    if social_graph::is_blocked_either_way(user.id, target.user_id).await? {
        return Err(laravel::abort(403));
    }

    if let Some(existing) = Post::first_where(Post::user_id.eq(user.id) & Post::repost_of_id.eq(target.id)).await? {
        existing.delete().await?;
        let next = (target.reposts_count - 1).max(0);
        update!(target { reposts_count: next }).await?;
        hot_cache::bump_feed_epoch();
        return Ok((false, target.reposts_count));
    }

    let now = laravel::now();
    let repost = create!(Post {
        user_id: user.id,
        body: "",
        repost_of_id: target.id,
        status: PostStatus::Published,
        published_at: now,
    })
    .await?;

    update!(target { reposts_count += 1 }).await?;

    social_graph::notify_user(
        target.user_id,
        Some(user.id),
        NotificationKind::Repost,
        Some(target.id),
        format!("@{} reposted your post", user.handle),
    )
    .await?;

    let _ = PostCreated {
        post_id: repost.id,
        user_id: user.id,
        author_handle: user.handle.clone(),
        is_reply: false,
        is_repost: true,
    }
    .dispatch()
    .await;

    hot_cache::bump_feed_epoch();
    Ok((true, target.reposts_count))
}

pub async fn toggle_bookmark(user: &User, post_id: i64) -> laravel::Result<(bool, i64)> {
    let mut post = Post::find_or_fail(post_id).await?;

    if let Some(existing) = Bookmark::first_where(Bookmark::user_id.eq(user.id) & Bookmark::post_id.eq(post.id)).await?
    {
        existing.delete().await?;
        let next = (post.bookmarks_count - 1).max(0);
        update!(post { bookmarks_count: next }).await?;
        hot_cache::bump_feed_epoch();
        return Ok((false, post.bookmarks_count));
    }

    create!(Bookmark {
        user_id: user.id,
        post_id: post.id,
        created_at: laravel::now(),
    })
    .await?;

    update!(post { bookmarks_count += 1 }).await?;
    hot_cache::bump_feed_epoch();
    Ok((true, post.bookmarks_count))
}

pub async fn vote_poll(user: &User, poll_id: i64, option_id: i64) -> laravel::Result<PollView> {
    let mut poll = Poll::find_or_fail(poll_id).await?;
    if poll.expires_at < laravel::now().into() {
        return Err(laravel::abort(422));
    }

    let mut option = PollOption::first_where(PollOption::id.eq(option_id) & PollOption::poll_id.eq(poll.id))
        .await?
        .or_abort(404)?;

    let already = PollVote::first_where(PollVote::poll_id.eq(poll.id) & PollVote::user_id.eq(user.id)).await?;

    if already.is_none() {
        create!(PollVote {
            poll_id: poll.id,
            poll_option_id: option.id,
            user_id: user.id,
            created_at: laravel::now(),
        })
        .await?;

        update!(option { votes_count += 1 }).await?;
        update!(poll { total_votes += 1 }).await?;
        hot_cache::bump_feed_epoch();
    }

    build_poll_view(&poll, Some(user.id)).await
}

pub async fn pin_post(user: &User, post_id: i64) -> laravel::Result<bool> {
    let post = Post::find_or_fail(post_id).await?;
    if post.user_id != user.id || post.repost_of_id.is_some() {
        return Err(laravel::abort(403));
    }

    let mut me = User::find_or_fail(user.id).await?;
    let next = if me.pinned_post_id == Some(post.id) {
        None
    } else {
        Some(post.id)
    };
    let is_pinned = next.is_some();
    update!(me { pinned_post_id: next }).await?;
    hot_cache::bump_feed_epoch();
    Ok(is_pinned)
}

async fn build_poll_view(poll: &Poll, viewer_id: Option<i64>) -> laravel::Result<PollView> {
    let options = PollOption::query()
        .filter(PollOption::poll_id.eq(poll.id))
        .order_by(PollOption::position.asc())
        .get()
        .await?;

    let viewer_vote_option_id = if let Some(vid) = viewer_id {
        PollVote::first_where(PollVote::poll_id.eq(poll.id) & PollVote::user_id.eq(vid))
            .await?
            .map(|v| v.poll_option_id)
    } else {
        None
    };

    let total = poll.total_votes.max(0);
    let now: Timestamp = laravel::now().into();

    Ok(PollView {
        id: poll.id,
        expires_at: poll.expires_at,
        is_expired: poll.expires_at <= now,
        total_votes: total,
        viewer_vote_option_id,
        options: options
            .into_iter()
            .map(|opt| PollOptionView {
                id: opt.id,
                label: opt.label,
                votes_count: opt.votes_count,
                percentage: if total > 0 {
                    ((opt.votes_count as f64 / total as f64) * 1000.0).round() / 10.0
                } else {
                    0.0
                },
            })
            .collect(),
    })
}

pub async fn hydrate_posts(raw_posts: Vec<Post>, viewer_id: Option<i64>) -> laravel::Result<Vec<PostView>> {
    if raw_posts.is_empty() {
        return Ok(Vec::new());
    }

    let repost_target_ids: Vec<i64> = raw_posts
        .iter()
        .filter_map(|p| p.repost_of_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let repost_targets: HashMap<i64, Post> = if repost_target_ids.is_empty() {
        HashMap::new()
    } else {
        Post::query()
            .filter(Post::id.is_in(repost_target_ids))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect()
    };

    let mut effective_posts: Vec<(Option<Post>, Post)> = Vec::with_capacity(raw_posts.len());
    for post in raw_posts {
        if let Some(target_id) = post.repost_of_id {
            if let Some(target) = repost_targets.get(&target_id) {
                effective_posts.push((Some(post), target.clone()));
            }
        } else {
            effective_posts.push((None, post));
        }
    }

    if effective_posts.is_empty() {
        return Ok(Vec::new());
    }

    let quote_ids: Vec<i64> = effective_posts
        .iter()
        .filter_map(|(_, p)| p.quote_of_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let reply_ids: Vec<i64> = effective_posts
        .iter()
        .filter_map(|(_, p)| p.reply_to_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let extra_post_ids: Vec<i64> = quote_ids
        .iter()
        .chain(reply_ids.iter())
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let extra_posts: HashMap<i64, Post> = if extra_post_ids.is_empty() {
        HashMap::new()
    } else {
        Post::query()
            .filter(Post::id.is_in(extra_post_ids))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect()
    };

    let mut all_post_ids = HashSet::new();
    let mut all_user_ids = HashSet::new();
    for (wrapper, post) in &effective_posts {
        all_post_ids.insert(post.id);
        all_user_ids.insert(post.user_id);
        if let Some(w) = wrapper {
            all_user_ids.insert(w.user_id);
        }
    }
    for extra in extra_posts.values() {
        all_post_ids.insert(extra.id);
        all_user_ids.insert(extra.user_id);
    }

    let post_id_vec: Vec<i64> = all_post_ids.into_iter().collect();
    let user_id_vec: Vec<i64> = all_user_ids.into_iter().collect();

    let (users_rows, media_rows, polls, viewer_flags) = Box::pin(async {
        tokio::try_join!(
            async { User::query().filter(User::id.is_in(user_id_vec)).get().await },
            async {
                MediaAttachment::query()
                    .filter(MediaAttachment::post_id.is_in(post_id_vec.clone()))
                    .order_by(MediaAttachment::position.asc())
                    .get()
                    .await
            },
            async {
                Poll::query()
                    .filter(Poll::post_id.is_in(post_id_vec.clone()))
                    .get()
                    .await
            },
            async {
                if let Some(vid) = viewer_id {
                    let (likes, reposts, bookmarks) = tokio::try_join!(
                        async {
                            Like::query()
                                .filter(Like::user_id.eq(vid) & Like::post_id.is_in(post_id_vec.clone()))
                                .pluck(Like::post_id)
                                .await
                        },
                        async {
                            Post::query()
                                .filter(Post::user_id.eq(vid) & Post::repost_of_id.is_in(post_id_vec.clone()))
                                .pluck(Post::repost_of_id)
                                .await
                        },
                        async {
                            Bookmark::query()
                                .filter(Bookmark::user_id.eq(vid) & Bookmark::post_id.is_in(post_id_vec.clone()))
                                .pluck(Bookmark::post_id)
                                .await
                        },
                    )?;
                    Ok::<_, laravel::Error>((
                        likes.into_iter().collect::<HashSet<_>>(),
                        reposts.into_iter().flatten().collect::<HashSet<_>>(),
                        bookmarks.into_iter().collect::<HashSet<_>>(),
                    ))
                } else {
                    Ok((HashSet::new(), HashSet::new(), HashSet::new()))
                }
            }
        )
    })
    .await?;

    let users_map: HashMap<i64, User> = users_rows.into_iter().map(|u| (u.id, u)).collect();
    let (liked_ids, reposted_ids, bookmarked_ids) = viewer_flags;

    let mut media_by_post: HashMap<i64, Vec<MediaView>> = HashMap::new();
    for m in media_rows {
        if let Some(pid) = m.post_id {
            media_by_post.entry(pid).or_default().push(MediaView {
                id: m.id,
                url: m.url,
                kind: m.kind,
                mime_type: m.mime_type,
                width: m.width,
                height: m.height,
                alt_text: m.alt_text,
            });
        }
    }

    let poll_ids: Vec<i64> = polls.iter().map(|p| p.id).collect();
    let mut poll_options_map: HashMap<i64, Vec<PollOption>> = HashMap::new();
    let mut viewer_poll_votes: HashMap<i64, i64> = HashMap::new();

    if !poll_ids.is_empty() {
        let (all_opts, votes) = tokio::try_join!(
            async {
                PollOption::query()
                    .filter(PollOption::poll_id.is_in(poll_ids.clone()))
                    .order_by(PollOption::position.asc())
                    .get()
                    .await
            },
            async {
                if let Some(vid) = viewer_id {
                    PollVote::query()
                        .filter(PollVote::poll_id.is_in(poll_ids.clone()) & PollVote::user_id.eq(vid))
                        .get()
                        .await
                } else {
                    Ok(Vec::new())
                }
            }
        )?;

        for opt in all_opts {
            poll_options_map.entry(opt.poll_id).or_default().push(opt);
        }
        for v in votes {
            viewer_poll_votes.insert(v.poll_id, v.poll_option_id);
        }
    }

    let now: Timestamp = laravel::now().into();
    let mut poll_by_post: HashMap<i64, PollView> = HashMap::new();
    for poll in polls {
        let opts = poll_options_map.remove(&poll.id).unwrap_or_default();
        let total = poll.total_votes.max(0);
        poll_by_post.insert(
            poll.post_id,
            PollView {
                id: poll.id,
                expires_at: poll.expires_at,
                is_expired: poll.expires_at <= now,
                total_votes: total,
                viewer_vote_option_id: viewer_poll_votes.get(&poll.id).copied(),
                options: opts
                    .into_iter()
                    .map(|opt| PollOptionView {
                        id: opt.id,
                        label: opt.label,
                        votes_count: opt.votes_count,
                        percentage: if total > 0 {
                            ((opt.votes_count as f64 / total as f64) * 1000.0).round() / 10.0
                        } else {
                            0.0
                        },
                    })
                    .collect(),
            },
        );
    }

    let mut views = Vec::with_capacity(effective_posts.len());
    for (wrapper, post) in effective_posts {
        let Some(author_user) = users_map.get(&post.user_id) else {
            continue;
        };

        let reposted_by = wrapper
            .as_ref()
            .and_then(|w| users_map.get(&w.user_id))
            .map(AuthorSummary::from);
        let repost_wrapper_id = wrapper.as_ref().map(|w| w.id);

        let reply_to_handle = post
            .reply_to_id
            .and_then(|pid| extra_posts.get(&pid))
            .and_then(|parent| users_map.get(&parent.user_id))
            .map(|u| u.handle.clone());

        let quoted_post = post.quote_of_id.and_then(|qid| {
            let q = extra_posts.get(&qid)?;
            let q_author = users_map.get(&q.user_id)?;
            Some(EmbeddedPostView {
                id: q.id,
                body: q.body.clone(),
                author: AuthorSummary::from(q_author),
                media: media_by_post.get(&q.id).cloned().unwrap_or_default(),
                published_at: q.published_at,
                created_at: q.created_at,
                is_sensitive: q.is_sensitive,
            })
        });

        let link_preview = post
            .link_preview_json
            .as_deref()
            .and_then(|raw| serde_json::from_str::<LinkPreview>(raw).ok());

        let is_owner = viewer_id == Some(post.user_id);

        views.push(PostView {
            id: post.id,
            body: post.body,
            author: AuthorSummary::from(author_user),
            reply_to_id: post.reply_to_id,
            reply_to_handle,
            thread_root_id: post.thread_root_id,
            reposted_by,
            repost_wrapper_id,
            quoted_post,
            media: media_by_post.get(&post.id).cloned().unwrap_or_default(),
            poll: poll_by_post.get(&post.id).cloned(),
            link_preview,
            reply_policy: post.reply_policy,
            is_sensitive: post.is_sensitive,
            status: post.status,
            scheduled_at: post.scheduled_at,
            published_at: post.published_at,
            edited_at: post.edited_at,
            created_at: post.created_at,
            likes_count: post.likes_count,
            reposts_count: post.reposts_count,
            replies_count: post.replies_count,
            quotes_count: post.quotes_count,
            bookmarks_count: post.bookmarks_count,
            views_count: post.views_count,
            is_liked: liked_ids.contains(&post.id),
            is_reposted: reposted_ids.contains(&post.id),
            is_bookmarked: bookmarked_ids.contains(&post.id),
            is_pinned: author_user.pinned_post_id == Some(post.id),
            can_edit: is_owner && post.repost_of_id.is_none(),
            can_delete: is_owner,
        });
    }

    Ok(views)
}
