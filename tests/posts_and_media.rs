use app::jobs::PublishScheduledPosts;
use app::models::{MediaAttachment, Poll, PollOption, Post, PostStatus, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

const TINY_GIF_BYTES: &[u8] = &[
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x2C, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02, 0x02, 0x44, 0x01, 0x00, 0x3B,
];

#[laravel::test]
async fn users_can_upload_animated_gif_and_publish_post_with_poll(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let upload_resp = app
        .post("/media")
        .acting_as(&user)
        .attach("file", Attachment::from_data(TINY_GIF_BYTES, "party.gif"))
        .await;

    let uploaded = upload_resp.assert_ok().json();
    let media_id = uploaded["media"]["id"].as_i64().unwrap();
    let stored_path = uploaded["media"]["path"].as_str().unwrap().to_owned();
    assert_eq!(uploaded["media"]["kind"], "gif");
    disk.assert_exists(&stored_path).await;

    app.post("/posts")
        .acting_as(&user)
        .json(json!({
            "body": "Testing #LaravelRust GIF + Poll!",
            "media_ids": [media_id],
            "poll_options": ["Rust", "TypeScript"],
            "poll_duration_minutes": 60
        }))
        .await
        .assert_redirect();

    let post = Post::first_where(Post::user_id.eq(user.id)).await?.unwrap();
    assert_eq!(post.status, PostStatus::Published);

    let attached = MediaAttachment::find_or_fail(media_id).await?;
    assert_eq!(attached.post_id, Some(post.id));

    app.assert_database_has("hashtags", json!({ "tag": "laravelrust" }))
        .await;

    let poll = Poll::first_where(Poll::post_id.eq(post.id)).await?.unwrap();
    let option = PollOption::first_where(PollOption::poll_id.eq(poll.id)).await?.unwrap();

    app.post(format!("/polls/{}/vote", poll.id))
        .acting_as(&user)
        .json(json!({ "option_id": option.id }))
        .await
        .assert_redirect();

    let updated_poll = Poll::find_or_fail(poll.id).await?;
    assert_eq!(updated_poll.total_votes, 1);

    Ok(())
}

#[laravel::test]
async fn users_can_publish_threads_interact_and_enforce_post_policies(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&author)
        .json(json!({
            "body": "Thread 1/2",
            "thread": [
                { "body": "Thread 2/2" }
            ]
        }))
        .await
        .assert_redirect();

    let posts = Post::query()
        .filter(Post::user_id.eq(author.id))
        .order_by(Post::id.asc())
        .get()
        .await?;
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[1].reply_to_id, Some(posts[0].id));

    let root = &posts[0];

    app.post(format!("/posts/{}/like", root.id))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "liked": true, "likes_count": 1 }));

    app.post(format!("/posts/{}/repost", root.id))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "reposted": true, "reposts_count": 1 }));

    app.post(format!("/posts/{}/bookmark", root.id))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "bookmarked": true, "bookmarks_count": 1 }));

    app.patch(format!("/posts/{}", root.id))
        .acting_as(&other)
        .json(json!({ "body": "Hijacked" }))
        .await
        .assert_forbidden();

    app.delete(format!("/posts/{}", root.id))
        .acting_as(&other)
        .await
        .assert_forbidden();

    app.patch(format!("/posts/{}", root.id))
        .acting_as(&author)
        .json(json!({ "body": "Thread 1/2 (edited)" }))
        .await
        .assert_redirect();

    let edited = Post::find_or_fail(root.id).await?;
    assert_eq!(edited.body, "Thread 1/2 (edited)");
    assert!(edited.edited_at.is_some());

    app.post(format!("/posts/{}/pin", root.id))
        .acting_as(&author)
        .await
        .assert_redirect();

    let fresh_author = User::find_or_fail(author.id).await?;
    assert_eq!(fresh_author.pinned_post_id, Some(root.id));

    Ok(())
}

#[laravel::test]
async fn scheduled_posts_publish_when_due(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let due_time = laravel::now() - 2.minutes();

    let scheduled = create!(Post::factory().scheduled(due_time.into()) {
        user: &user,
        body: "Scheduled via durable workflow!",
    })
    .await?;

    assert_eq!(scheduled.status, PostStatus::Scheduled);

    app.job(PublishScheduledPosts).await.assert_succeeded();

    let published = Post::find_or_fail(scheduled.id).await?;
    assert_eq!(published.status, PostStatus::Published);
    assert!(published.published_at.is_some());

    Ok(())
}

#[laravel::test]
async fn built_in_gifs_serve_from_memory_with_immutable_cache_headers(app: Application) -> laravel::Result<()> {
    let gif_resp = app.get("/gifs/ship-it.gif").await;
    gif_resp
        .assert_ok()
        .assert_header("content-type", "image/gif")
        .assert_header("cache-control", "public, max-age=31536000, immutable");
    assert!(gif_resp.text().starts_with("GIF89a"));

    app.get("/gifs/search?q=ship").await.assert_ok();
    app.get("/gifs/does-not-exist.gif").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn users_can_upload_profile_avatar_with_blank_optional_fields(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    // Simulates a newly registered user uploading an avatar while bio/location/website are blank.
    app.post("/profile")
        .acting_as(&user)
        .form(json!({
            "name": "Fresh User",
            "bio": "",
            "location": "",
            "website": "",
            "is_protected": "0"
        }))
        .attach("avatar", Attachment::from_data(TINY_GIF_BYTES, "avatar.gif"))
        .await
        .assert_redirect();

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.name, "Fresh User");
    let avatar_url = updated.avatar_url.expect("avatar_url should be stored");
    assert!(avatar_url.starts_with("/storage/avatars/"));

    let rel_path = avatar_url.trim_start_matches("/storage/");
    disk.assert_exists(rel_path).await;

    // Also confirm image-only post submission works when body is blank.
    let media_resp = app
        .post("/media")
        .acting_as(&user)
        .form(json!({ "alt_text": "" }))
        .attach("file", Attachment::from_data(TINY_GIF_BYTES, "only.gif"))
        .await;
    let media_id = media_resp.assert_ok().json()["media"]["id"].as_i64().unwrap();

    app.post("/posts")
        .acting_as(&user)
        .json(json!({
            "body": "",
            "media_ids": [media_id]
        }))
        .await
        .assert_redirect();

    Ok(())
}
