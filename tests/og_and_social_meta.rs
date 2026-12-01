use app::models::{MediaAttachment, MediaKind, Post, PostStatus, User, UserList, VerifiedKind};
use app::support::og_image::{self, PostOgData, ProfileOgData};
use laravel::model::create;
use laravel::testing::prelude::*;

fn assert_png_http_response(resp: &laravel::testing::TestResponse) {
    resp.assert_ok().assert_header("content-type", "image/png");
    let body = resp.text();
    assert!(
        body.starts_with("\u{FFFD}PNG\r\n"),
        "response should start with PNG signature"
    );
    assert!(
        body.len() > 2000,
        "PNG response unexpectedly small: {} bytes",
        body.len()
    );
}

#[laravel::test]
async fn pages_emit_favicons_and_dynamic_open_graph_cards(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() {
        name: "Ferris Core",
        handle: "ferris_og",
        bio: "Building high-speed Rust web apps with #LaravelRust",
        verified_kind: VerifiedKind::Dev,
    })
    .await?;

    let post = create!(Post::factory() {
        user: &author,
        body: "Shipping dynamic 1200x630 Open Graph social cards straight from Rust! #LaravelRust #Oxidize",
        likes_count: 42,
        reposts_count: 11,
        replies_count: 5,
        views_count: 1280,
    })
    .await?;

    let _media = create!(MediaAttachment {
        user_id: author.id,
        post_id: Some(post.id),
        url: "/gifs/ship-it.gif",
        path: "gifs/ship-it.gif",
        kind: MediaKind::Gif,
        mime_type: "image/gif",
        size_bytes: 1024,
        alt_text: "Ship it celebration",
        position: 0,
    })
    .await?;

    let scheduled = create!(Post::factory() {
        user: &author,
        body: "Secret scheduled draft should not render an OG image",
        status: PostStatus::Scheduled,
    })
    .await?;

    let public_list = create!(UserList {
        owner_id: author.id,
        name: "Rust Core Builders",
        description: "Systems engineers building on Laravel for Rust",
        is_private: false,
        members_count: 12,
    })
    .await?;

    let private_list = create!(UserList {
        owner_id: author.id,
        name: "Private Notes",
        description: "Secret list",
        is_private: true,
        members_count: 1,
    })
    .await?;

    // Home page: favicons + default OG card
    let home_html = app.get("/").await.assert_ok().text();
    assert!(home_html.contains("apple-touch-icon.png"));
    assert!(home_html.contains("favicon-32x32.png"));
    assert!(home_html.contains("og/default.png"));
    assert!(home_html.contains("summary_large_image"));

    assert_png_http_response(&app.get("/og/default.png").await);

    // Post page: post-specific OG tags + rendered PNG card
    let post_html = app.get(format!("/posts/{}", post.id)).await.assert_ok().text();
    assert!(post_html.contains("Ferris Core (@ferris_og) on Oxidize"));
    assert!(post_html.contains(&format!("/og/posts/{}/card.png", post.id)));
    assert!(post_html.contains("Shipping dynamic 1200x630 Open Graph social cards"));

    assert_png_http_response(&app.get(format!("/og/posts/{}/card.png", post.id)).await);

    // Scheduled / unpublished posts must return 404 for OG card
    app.get(format!("/og/posts/{}/card.png", scheduled.id))
        .await
        .assert_not_found();

    // Profile page: profile OG tags + rendered PNG card
    let profile_html = app.get("/@ferris_og").await.assert_ok().text();
    assert!(profile_html.contains("Ferris Core (@ferris_og) — Oxidize"));
    assert!(profile_html.contains("/og/users/ferris_og/card.png"));

    assert_png_http_response(&app.get("/og/users/ferris_og/card.png").await);

    // Hashtag page & card
    let tag_html = app.get("/hashtag/laravelrust").await.assert_ok().text();
    assert!(tag_html.contains("/og/hashtags/laravelrust/card.png"));
    assert_png_http_response(&app.get("/og/hashtags/laravelrust/card.png").await);

    // Public list OG card works; private list OG card returns 404
    let list_html = app.get(format!("/lists/{}", public_list.id)).await.assert_ok().text();
    assert!(list_html.contains(&format!("/og/lists/{}/card.png", public_list.id)));
    assert_png_http_response(&app.get(format!("/og/lists/{}/card.png", public_list.id)).await);

    app.get(format!("/og/lists/{}/card.png", private_list.id))
        .await
        .assert_not_found();

    // Direct PNG decode sanity check for exact 1200x630 social card geometry
    let post_bytes = og_image::cached_png("test-post-geometry", false, || {
        og_image::render_post_card(&PostOgData {
            post_id: post.id,
            body: &post.body,
            author_name: &author.name,
            author_handle: &author.handle,
            author_verified: author.verified_kind,
            author_avatar_url: None,
            date_label: "2026-12-01",
            media_url: Some("/gifs/ship-it.gif"),
            is_sensitive: false,
            quoted_author_handle: None,
            quoted_body: None,
            poll_options: Vec::new(),
            likes_count: 42,
            reposts_count: 11,
            replies_count: 5,
            views_count: 1280,
            app_host: "rust.yeeet.dev",
        })
    });
    let decoded = image::load_from_memory(&post_bytes).expect("post card should decode as valid PNG");
    assert_eq!((decoded.width(), decoded.height()), (1200, 630));

    let profile_bytes = og_image::cached_png("test-profile-geometry", false, || {
        og_image::render_profile_card(&ProfileOgData {
            name: &author.name,
            handle: &author.handle,
            verified: author.verified_kind,
            bio: &author.bio,
            avatar_url: None,
            banner_url: None,
            followers_count: 420,
            following_count: 18,
            posts_count: 99,
            app_host: "rust.yeeet.dev",
        })
    });
    let decoded_profile = image::load_from_memory(&profile_bytes).expect("profile card should decode as valid PNG");
    assert_eq!((decoded_profile.width(), decoded_profile.height()), (1200, 630));

    Ok(())
}
