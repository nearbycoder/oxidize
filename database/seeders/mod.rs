use laravel::db::seeder;
use laravel::model::create;

use crate::actions::{lists, messages, posts, social_graph};
use crate::jobs::RefreshTrendingTopics;
use crate::models::{User, VerifiedKind};
use crate::support::media;

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    if User::first_where(User::handle.eq("ferris")).await?.is_some() {
        return Ok(());
    }

    let ferris = create!(User {
        name: "Ferris Core",
        handle: "ferris",
        email: "ferris@oxidize.dev",
        email_verified_at: laravel::now(),
        password: "password",
        bio: "Building Oxidize on Laravel for Rust — typed models, Inertia v3, Reverb WebSockets, Durable Workflows, and a 28-tool MCP server. 🦀🔥",
        location: "Cargo.toml",
        website: "https://laravel.com/rust",
        verified_kind: VerifiedKind::Dev,
    })
    .await?;

    let taylor = create!(User {
        name: "Taylor Rustwell",
        handle: "taylor",
        email: "taylor@oxidize.dev",
        email_verified_at: laravel::now(),
        password: "password",
        bio: "Developer ergonomics at native Rust speed. Shipping single binaries with zero compromises.",
        location: "Little Rock, AR",
        website: "https://laravel.com",
        verified_kind: VerifiedKind::Blue,
    })
    .await?;

    let ada = create!(User {
        name: "Ada Systems",
        handle: "ada",
        email: "ada@oxidize.dev",
        email_verified_at: laravel::now(),
        password: "password",
        bio: "Distributed systems, Coolify self-hosting, and AI agent MCP integrations.",
        location: "London, UK",
        website: "https://coolify.io",
        verified_kind: VerifiedKind::Gold,
    })
    .await?;

    let nova = create!(User {
        name: "Nova Pixel",
        handle: "nova",
        email: "nova@oxidize.dev",
        email_verified_at: laravel::now(),
        password: "password",
        bio: "Animated GIF enthusiast, frontend craft, Tailwind v4 + React 19.",
        location: "Tokyo",
        verified_kind: VerifiedKind::Blue,
    })
    .await?;

    let _ = social_graph::toggle_follow(&ferris, taylor.id).await;
    let _ = social_graph::toggle_follow(&ferris, ada.id).await;
    let _ = social_graph::toggle_follow(&ferris, nova.id).await;
    let _ = social_graph::toggle_follow(&taylor, ferris.id).await;
    let _ = social_graph::toggle_follow(&ada, ferris.id).await;
    let _ = social_graph::toggle_follow(&nova, ferris.id).await;
    let _ = social_graph::toggle_follow(&nova, taylor.id).await;

    let gif_media = media::store_external_gif(
        ferris.id,
        "/gifs/ship-it.gif",
        "Ship it! Ferris launch celebration".to_owned(),
        Some(240),
        Some(144),
    )
    .await?;

    let launch_post = posts::create_post(
        &ferris,
        posts::CreatePostParams {
            body: "Welcome to Oxidize! 🦀🔥 Built end-to-end with #LaravelRust + Inertia v3 + Reverb WebSockets + Durable Workflows + a 28-tool #MCP server. Ready to push straight to #Coolify! Shoutout to @taylor and @ada.".into(),
            media_ids: vec![gif_media.id],
            ..Default::default()
        },
    )
    .await?;

    let _ = posts::pin_post(&ferris, launch_post.id).await;
    let _ = posts::toggle_like(&taylor, launch_post.id).await;
    let _ = posts::toggle_like(&ada, launch_post.id).await;
    let _ = posts::toggle_like(&nova, launch_post.id).await;
    let _ = posts::toggle_repost(&taylor, launch_post.id).await;
    let _ = posts::toggle_bookmark(&ferris, launch_post.id).await;

    let _poll_post = posts::create_post(
        &taylor,
        posts::CreatePostParams {
            body: "What's your favorite feature in #LaravelRust so far? Vote below! 👇 #RustLang".into(),
            poll_options: vec![
                "Compile-time typed Models & Queries".into(),
                "Built-in Inertia v3 + Reverb WebSockets".into(),
                "Durable Workflows (survives deploys!)".into(),
                "Single release binary for #Coolify".into(),
            ],
            poll_duration_minutes: Some(4320),
            ..Default::default()
        },
    )
    .await?;

    let _thread = posts::create_thread(
        &ada,
        vec![
            posts::CreatePostParams {
                body: "1/3 Just wired up the Oxidize #MCP server to my coding agent. Generate a Bearer token in /settings and point any MCP client at /api/mcp — or run `laravel mcp:serve` locally over stdio! 🤖".into(),
                ..Default::default()
            },
            posts::CreatePostParams {
                body: "2/3 It exposes 28 tools: create_post, create_thread, upload_media (base64 PNG/WebP/GIF!), vote_poll, send_direct_message, search_posts, get_analytics, and more. #LaravelRust #MCP".into(),
                ..Default::default()
            },
            posts::CreatePostParams {
                body: "3/3 And because every MCP tool shares the exact same Rust actions & policies as the web app, authorization, rate limits, notifications, and broadcasts all stay 100% consistent. #Oxidize".into(),
                ..Default::default()
            },
        ],
    )
    .await?;

    let gif2 = media::store_external_gif(
        nova.id,
        "/gifs/blazing-fast.gif",
        "Blazingly fast Rust compile".to_owned(),
        Some(240),
        Some(144),
    )
    .await?;

    let _quote = posts::create_post(
        &nova,
        posts::CreatePostParams {
            body: "GIF uploads, multi-image grids, ALT text, dark/dim/light themes, and 228ms Vite Plus builds. This stack flies! ⚡ #Oxidize #LaravelRust".into(),
            quote_of_id: Some(launch_post.id),
            media_ids: vec![gif2.id],
            ..Default::default()
        },
    )
    .await?;

    let _reply = posts::create_post(
        &taylor,
        posts::CreatePostParams {
            body: "Shipping a full Twitter/X clone in a single Rust binary feels surreal. Welcome aboard @ferris! 🚀 #LaravelRust".into(),
            reply_to_id: Some(launch_post.id),
            ..Default::default()
        },
    )
    .await?;

    let core_list = lists::create_list(
        &ferris,
        "Laravel Rust & Coolify Builders",
        "Core engineers shipping Oxidize, Laravel Rust, and MCP tools.",
        false,
    )
    .await?;
    let _ = lists::add_member(&ferris, core_list.clone(), taylor.id).await;
    let _ = lists::add_member(&ferris, core_list.clone(), ada.id).await;
    let _ = lists::add_member(&ferris, core_list, nova.id).await;

    let conv = messages::find_or_create_conversation(ada.id, ferris.id).await?;
    let _ = messages::send_message(
        &ada,
        conv,
        "Hey @ferris! Try generating an MCP token in /settings and testing `get_analytics` in the live MCP Playground.",
        None,
        None,
    )
    .await;

    let _ = RefreshTrendingTopics.handle().await;

    Ok(())
}
