use std::sync::OnceLock;

use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{feeds, lists, messages, posts, social_graph};
use crate::http::handlers::posts::parse_optional_timestamp;
use crate::models::{
    AppNotification, Conversation, Post, PostPolicy, PostStatus, ReplyPolicy, User, UserList, UserListPolicy,
};
use crate::support::{hot_cache, media};

pub const PROTOCOL_VERSION: &str = "2025-03-26";
pub const SERVER_NAME: &str = "oxidize-mcp";
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

pub async fn handle_rpc(user: &User, payload: Value) -> Option<Value> {
    if let Value::Array(batch) = payload {
        let mut responses = Vec::new();
        for item in batch {
            if let Some(resp) = handle_single(user, item).await {
                responses.push(resp);
            }
        }
        return if responses.is_empty() {
            None
        } else {
            Some(Value::Array(responses))
        };
    }

    handle_single(user, payload).await
}

async fn handle_single(user: &User, req: Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    if method.starts_with("notifications/") && id.is_none() {
        return None;
    }

    let response_id = id.unwrap_or(Value::Null);

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {
                "tools": { "listChanged": false },
                "resources": { "subscribe": false, "listChanged": false },
                "prompts": { "listChanged": false }
            },
            "serverInfo": {
                "name": SERVER_NAME,
                "version": SERVER_VERSION
            },
            "instructions": format!(
                "Authenticated as @{} ({}). Use tools to publish posts/threads, upload images or GIFs, vote on polls, follow/block/mute accounts, manage bookmarks, lists, notifications, direct messages, scheduled posts, and inspect analytics.",
                user.handle, user.name
            )
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": cached_tool_definitions().clone() })),
        "tools/call" => Box::pin(execute_tool_call(user, params)).await,
        "resources/list" => Ok(json!({ "resources": cached_resource_definitions().clone() })),
        "resources/read" => Box::pin(read_resource(user, params)).await,
        "prompts/list" => Ok(json!({ "prompts": cached_prompt_definitions().clone() })),
        "prompts/get" => get_prompt(user, params),
        other => Err((-32601, format!("Method not found: {other}"))),
    };

    match result {
        Ok(value) => Some(json!({
            "jsonrpc": "2.0",
            "id": response_id,
            "result": value
        })),
        Err((code, message)) => Some(json!({
            "jsonrpc": "2.0",
            "id": response_id,
            "error": {
                "code": code,
                "message": message
            }
        })),
    }
}

pub fn tool_definitions() -> &'static [Value] {
    static TOOLS: OnceLock<Vec<Value>> = OnceLock::new();
    TOOLS.get_or_init(build_tool_definitions)
}

fn cached_tool_definitions() -> &'static Value {
    static VALUE: OnceLock<Value> = OnceLock::new();
    VALUE.get_or_init(|| Value::Array(tool_definitions().to_vec()))
}

fn cached_resource_definitions() -> &'static Value {
    static VALUE: OnceLock<Value> = OnceLock::new();
    VALUE.get_or_init(|| Value::Array(resource_definitions()))
}

fn cached_prompt_definitions() -> &'static Value {
    static VALUE: OnceLock<Value> = OnceLock::new();
    VALUE.get_or_init(|| Value::Array(prompt_definitions()))
}

fn build_tool_definitions() -> Vec<Value> {
    vec![
        tool(
            "get_me",
            "Get the authenticated user's profile, counts, and account metadata.",
            json!({ "type": "object", "properties": {} }),
        ),
        tool(
            "update_profile",
            "Update the authenticated user's display name, bio, location, or website.",
            json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Display name" },
                    "bio": { "type": "string", "description": "Profile bio (max 500 chars)" },
                    "location": { "type": "string" },
                    "website": { "type": "string" }
                }
            }),
        ),
        tool(
            "upload_media",
            "Upload an image (PNG/JPEG/WebP) or animated GIF from base64 data or an external GIF URL, returning a media_id to attach to posts.",
            json!({
                "type": "object",
                "properties": {
                    "data_base64": { "type": "string", "description": "Base64-encoded image or GIF bytes (optional data URI prefix supported)" },
                    "gif_url": { "type": "string", "description": "External or built-in GIF URL if attaching a GIF without raw bytes" },
                    "alt_text": { "type": "string", "description": "Accessible ALT text description" }
                }
            }),
        ),
        tool(
            "search_gifs",
            "Search available animated GIFs (Tenor/GIPHY when configured, or the built-in Oxidize animated GIF library).",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 24 }
                }
            }),
        ),
        tool(
            "create_post",
            "Publish or schedule a microblog post with optional media attachments, poll, quote, reply, reply policy, and sensitive content warning.",
            json!({
                "type": "object",
                "properties": {
                    "body": { "type": "string", "description": "Post text content (supports #hashtags, @mentions, and URLs)" },
                    "reply_to_id": { "type": "integer" },
                    "quote_of_id": { "type": "integer" },
                    "media_ids": { "type": "array", "items": { "type": "integer" }, "maxItems": 4 },
                    "poll_options": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 4 },
                    "poll_duration_minutes": { "type": "integer", "minimum": 5, "maximum": 10080 },
                    "reply_policy": { "type": "string", "enum": ["everyone", "following", "mentioned"] },
                    "is_sensitive": { "type": "boolean" },
                    "scheduled_at": { "type": "string", "description": "Optional RFC3339 timestamp to schedule via Laravel durable workflow" }
                }
            }),
        ),
        tool(
            "create_thread",
            "Publish a multi-post connected thread atomically.",
            json!({
                "type": "object",
                "required": ["posts"],
                "properties": {
                    "posts": {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": 25,
                        "items": {
                            "type": "object",
                            "properties": {
                                "body": { "type": "string" },
                                "media_ids": { "type": "array", "items": { "type": "integer" } },
                                "is_sensitive": { "type": "boolean" }
                            }
                        }
                    },
                    "scheduled_at": { "type": "string" }
                }
            }),
        ),
        tool(
            "edit_post",
            "Edit the text body of one of your existing posts.",
            json!({
                "type": "object",
                "required": ["post_id", "body"],
                "properties": {
                    "post_id": { "type": "integer" },
                    "body": { "type": "string" }
                }
            }),
        ),
        tool(
            "delete_post",
            "Delete one of your posts (or cancel a scheduled post).",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "pin_post",
            "Pin or unpin one of your published posts at the top of your profile.",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "get_timeline",
            "Fetch posts from the `for_you` or `following` timeline.",
            json!({
                "type": "object",
                "properties": {
                    "feed": { "type": "string", "enum": ["for_you", "following"] },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 },
                    "offset": { "type": "integer", "minimum": 0 }
                }
            }),
        ),
        tool(
            "get_post",
            "Fetch a post by ID along with its replies, media, poll, and engagement metrics.",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "search_posts",
            "Full-text search published posts using Laravel Search, or search by #hashtag.",
            json!({
                "type": "object",
                "required": ["query"],
                "properties": {
                    "query": { "type": "string" },
                    "sort": { "type": "string", "enum": ["top", "latest"] },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
                }
            }),
        ),
        tool(
            "search_users",
            "Search users by handle, display name, or bio using Laravel Search.",
            json!({
                "type": "object",
                "required": ["query"],
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 30 }
                }
            }),
        ),
        tool(
            "get_trending",
            "Get current trending hashtags ranked by recent activity.",
            json!({
                "type": "object",
                "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 20 } }
            }),
        ),
        tool(
            "toggle_like",
            "Like or unlike a post.",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "toggle_repost",
            "Repost or undo a repost of a post.",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "toggle_bookmark",
            "Save or remove a post from your private bookmarks.",
            json!({
                "type": "object",
                "required": ["post_id"],
                "properties": { "post_id": { "type": "integer" } }
            }),
        ),
        tool(
            "list_bookmarks",
            "List your bookmarked posts.",
            json!({
                "type": "object",
                "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 50 } }
            }),
        ),
        tool(
            "vote_poll",
            "Cast your vote on an active poll.",
            json!({
                "type": "object",
                "required": ["poll_id", "option_id"],
                "properties": {
                    "poll_id": { "type": "integer" },
                    "option_id": { "type": "integer" }
                }
            }),
        ),
        tool(
            "get_user_profile",
            "Inspect a user's profile and recent posts by @handle.",
            json!({
                "type": "object",
                "required": ["handle"],
                "properties": {
                    "handle": { "type": "string" },
                    "tab": { "type": "string", "enum": ["posts", "replies", "media", "likes"] }
                }
            }),
        ),
        tool(
            "toggle_follow",
            "Follow or unfollow a user by @handle.",
            json!({
                "type": "object",
                "required": ["handle"],
                "properties": { "handle": { "type": "string" } }
            }),
        ),
        tool(
            "toggle_mute_or_block",
            "Mute/unmute or block/unblock a user by @handle.",
            json!({
                "type": "object",
                "required": ["handle", "action"],
                "properties": {
                    "handle": { "type": "string" },
                    "action": { "type": "string", "enum": ["mute", "block"] }
                }
            }),
        ),
        tool(
            "list_notifications",
            "List your recent notifications and optionally mark them all read.",
            json!({
                "type": "object",
                "properties": {
                    "unread_only": { "type": "boolean" },
                    "mark_read": { "type": "boolean" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
                }
            }),
        ),
        tool(
            "send_direct_message",
            "Send a direct message (with optional media/GIF URL) to any user by @handle.",
            json!({
                "type": "object",
                "required": ["handle"],
                "properties": {
                    "handle": { "type": "string" },
                    "body": { "type": "string" },
                    "media_url": { "type": "string" }
                }
            }),
        ),
        tool(
            "list_conversations",
            "List your DM conversations, or fetch messages for a specific conversation_id.",
            json!({
                "type": "object",
                "properties": {
                    "conversation_id": { "type": "integer" }
                }
            }),
        ),
        tool(
            "manage_list",
            "Create a curated list, add/remove a member by @handle, or read a list's timeline.",
            json!({
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": { "type": "string", "enum": ["list_mine", "create", "add_member", "remove_member", "timeline"] },
                    "list_id": { "type": "integer" },
                    "name": { "type": "string" },
                    "description": { "type": "string" },
                    "is_private": { "type": "boolean" },
                    "handle": { "type": "string" }
                }
            }),
        ),
        tool(
            "list_scheduled_posts",
            "List your scheduled posts waiting in durable Laravel Workflows, or publish one immediately.",
            json!({
                "type": "object",
                "properties": {
                    "publish_post_id": { "type": "integer", "description": "Optional scheduled post ID to publish immediately" }
                }
            }),
        ),
        tool(
            "get_analytics",
            "Get account engagement metrics, impressions, engagement rate, and top performing posts.",
            json!({ "type": "object", "properties": {} }),
        ),
    ]
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema
    })
}

async fn execute_tool_call(user: &User, params: Value) -> Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing tool name".to_owned()))?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    if name == "get_trending" {
        let limit = args["limit"].as_u64().unwrap_or(10).clamp(1, 20) as usize;
        if let Some(cached) = hot_cache::get_mcp_trending(limit) {
            return Ok((*cached).clone());
        }
        let trends = match social_graph::trending_hashtags_shared(limit).await {
            Ok(t) => t,
            Err(err) => {
                return Ok(json!({
                    "content": [{ "type": "text", "text": format!("Tool error ({name}): {err}") }],
                    "isError": true
                }));
            }
        };
        let data = json!({ "trends": trends });
        let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string());
        let wrapped = json!({
            "content": [{ "type": "text", "text": text }],
            "structuredContent": data,
            "isError": false
        });
        let arc = hot_cache::put_mcp_trending(limit, wrapped);
        return Ok((*arc).clone());
    }

    match Box::pin(dispatch_tool(user, name, args)).await {
        Ok(data) => {
            let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string());
            Ok(json!({
                "content": [{ "type": "text", "text": text }],
                "structuredContent": data,
                "isError": false
            }))
        }
        Err(err) => Ok(json!({
            "content": [{ "type": "text", "text": format!("Tool error ({name}): {err}") }],
            "isError": true
        })),
    }
}

async fn dispatch_tool(user: &User, name: &str, args: Value) -> laravel::Result<Value> {
    match name {
        "get_me" => {
            let fresh = User::find_or_fail(user.id).await?;
            Ok(json!({ "user": fresh }))
        }
        "update_profile" => {
            let mut fresh = User::find_or_fail(user.id).await?;
            let next_name = args["name"].as_str().unwrap_or(&fresh.name).trim().to_owned();
            let next_bio = args["bio"].as_str().unwrap_or(&fresh.bio).trim().to_owned();
            let next_location = args["location"].as_str().unwrap_or(&fresh.location).trim().to_owned();
            let next_website = args["website"].as_str().unwrap_or(&fresh.website).trim().to_owned();

            update!(fresh {
                name: next_name,
                bio: next_bio,
                location: next_location,
                website: next_website,
            })
            .await?;
            hot_cache::bump_feed_epoch();
            hot_cache::bump_auth_epoch();
            Ok(json!({ "user": fresh }))
        }
        "upload_media" => {
            let alt = args["alt_text"].as_str().unwrap_or("").to_owned();
            let attachment = if let Some(b64) = args["data_base64"].as_str() {
                media::store_base64_media(user.id, b64, alt, "media").await?
            } else if let Some(gif_url) = args["gif_url"].as_str() {
                media::store_external_gif(user.id, gif_url, alt, None, None).await?
            } else {
                return Err(laravel::abort(422));
            };
            Ok(json!({ "media": attachment }))
        }
        "search_gifs" => {
            let q = args["query"].as_str().unwrap_or("");
            let limit = args["limit"].as_u64().unwrap_or(10) as usize;
            let gifs = media::search_gifs(q, limit).await;
            Ok(json!({ "gifs": gifs }))
        }
        "create_post" => {
            let reply_policy = match args["reply_policy"].as_str() {
                Some("following") => ReplyPolicy::Following,
                Some("mentioned") => ReplyPolicy::Mentioned,
                _ => ReplyPolicy::Everyone,
            };
            let scheduled_at = parse_optional_timestamp(args["scheduled_at"].as_str())?;
            let media_ids = args["media_ids"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_i64).collect())
                .unwrap_or_default();
            let poll_options = args["poll_options"]
                .as_array()
                .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default();

            let post = posts::create_post(
                user,
                posts::CreatePostParams {
                    body: args["body"].as_str().unwrap_or("").to_owned(),
                    reply_to_id: args["reply_to_id"].as_i64(),
                    quote_of_id: args["quote_of_id"].as_i64(),
                    media_ids,
                    poll_options,
                    poll_duration_minutes: args["poll_duration_minutes"].as_i64(),
                    reply_policy,
                    is_sensitive: args["is_sensitive"].as_bool().unwrap_or(false),
                    scheduled_at,
                },
            )
            .await?;

            let hydrated = posts::hydrate_posts(vec![post], Some(user.id)).await?;
            Ok(json!({ "post": hydrated.into_iter().next() }))
        }
        "create_thread" => {
            let scheduled_at = parse_optional_timestamp(args["scheduled_at"].as_str())?;
            let items_raw = args["posts"].as_array().cloned().unwrap_or_default();
            let items: Vec<posts::CreatePostParams> = items_raw
                .into_iter()
                .map(|item| posts::CreatePostParams {
                    body: item["body"].as_str().unwrap_or("").to_owned(),
                    media_ids: item["media_ids"]
                        .as_array()
                        .map(|arr| arr.iter().filter_map(Value::as_i64).collect())
                        .unwrap_or_default(),
                    is_sensitive: item["is_sensitive"].as_bool().unwrap_or(false),
                    scheduled_at,
                    ..Default::default()
                })
                .collect();

            let created = posts::create_thread(user, items).await?;
            let hydrated = posts::hydrate_posts(created, Some(user.id)).await?;
            Ok(json!({ "thread": hydrated }))
        }
        "edit_post" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let body = args["body"].as_str().or_abort(422)?;
            let post = Post::find_or_fail(post_id).await?;
            user.authorize(PostPolicy::update, &post).await?;
            let updated = posts::edit_post(user, post, body).await?;
            let hydrated = posts::hydrate_posts(vec![updated], Some(user.id)).await?;
            Ok(json!({ "post": hydrated.into_iter().next() }))
        }
        "delete_post" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let post = Post::find_or_fail(post_id).await?;
            user.authorize(PostPolicy::delete, &post).await?;
            posts::delete_post(user, post).await?;
            Ok(json!({ "deleted": true, "post_id": post_id }))
        }
        "pin_post" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let pinned = posts::pin_post(user, post_id).await?;
            Ok(json!({ "pinned": pinned, "post_id": post_id }))
        }
        "get_timeline" => {
            let feed = args["feed"].as_str().unwrap_or("for_you");
            let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 50) as usize;
            let offset = args["offset"].as_u64().unwrap_or(0) as usize;
            let items = if feed == "following" {
                feeds::following_feed(user.id, limit, offset).await?
            } else {
                feeds::for_you_feed(Some(user.id), limit, offset).await?
            };
            Ok(json!({ "feed": feed, "count": items.len(), "posts": items }))
        }
        "get_post" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let post = Post::find_or_fail(post_id).await?;
            let replies_raw = Post::query()
                .filter(Post::reply_to_id.eq(post.id) & Post::status.eq(PostStatus::Published))
                .order_by(Post::published_at.asc())
                .limit(30)
                .get()
                .await?;
            let post_view = posts::hydrate_posts(vec![post], Some(user.id))
                .await?
                .into_iter()
                .next();
            let replies = posts::hydrate_posts(replies_raw, Some(user.id)).await?;
            Ok(json!({ "post": post_view, "replies": replies }))
        }
        "search_posts" => {
            let q = args["query"].as_str().unwrap_or("").trim();
            let limit = args["limit"].as_u64().unwrap_or(20).clamp(1, 50) as usize;
            let results = if q.starts_with('#') {
                feeds::hashtag_feed(q, Some(user.id), limit).await?
            } else {
                let mut search = Post::search(q).limit(limit as u64);
                if args["sort"].as_str() == Some("latest") {
                    search = search.latest(Post::published_at);
                } else {
                    search = search.order_by(Post::likes_count.desc());
                }
                let raw = search.get().await?;
                posts::hydrate_posts(raw, Some(user.id)).await?
            };
            Ok(json!({ "query": q, "count": results.len(), "posts": results }))
        }
        "search_users" => {
            let q = args["query"].as_str().unwrap_or("").trim().trim_start_matches('@');
            let limit = args["limit"].as_u64().unwrap_or(15).clamp(1, 30);
            let raw = User::search(q).limit(limit).get().await?;
            let users = social_graph::hydrate_user_cards(raw, Some(user.id)).await?;
            Ok(json!({ "query": q, "users": users }))
        }
        "get_trending" => {
            let limit = args["limit"].as_u64().unwrap_or(10).clamp(1, 20) as usize;
            let trends = social_graph::trending_hashtags(limit).await?;
            Ok(json!({ "trends": trends }))
        }
        "toggle_like" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let (liked, likes_count) = posts::toggle_like(user, post_id).await?;
            Ok(json!({ "liked": liked, "likes_count": likes_count }))
        }
        "toggle_repost" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let (reposted, reposts_count) = posts::toggle_repost(user, post_id).await?;
            Ok(json!({ "reposted": reposted, "reposts_count": reposts_count }))
        }
        "toggle_bookmark" => {
            let post_id = args["post_id"].as_i64().or_abort(422)?;
            let (bookmarked, bookmarks_count) = posts::toggle_bookmark(user, post_id).await?;
            Ok(json!({ "bookmarked": bookmarked, "bookmarks_count": bookmarks_count }))
        }
        "list_bookmarks" => {
            let limit = args["limit"].as_u64().unwrap_or(25).clamp(1, 50) as usize;
            let items = feeds::bookmarks_feed(user.id, limit).await?;
            Ok(json!({ "bookmarks": items }))
        }
        "vote_poll" => {
            let poll_id = args["poll_id"].as_i64().or_abort(422)?;
            let option_id = args["option_id"].as_i64().or_abort(422)?;
            let poll = posts::vote_poll(user, poll_id, option_id).await?;
            Ok(json!({ "poll": poll }))
        }
        "get_user_profile" => {
            let handle = args["handle"]
                .as_str()
                .unwrap_or("")
                .trim_start_matches('@')
                .to_lowercase();
            let target = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
            let tab = args["tab"].as_str().unwrap_or("posts");
            let card = social_graph::hydrate_user_cards(vec![target.clone()], Some(user.id))
                .await?
                .into_iter()
                .next();
            let user_posts = feeds::profile_posts(&target, tab, Some(user.id), 20).await?;
            Ok(json!({ "profile": card, "posts": user_posts }))
        }
        "toggle_follow" => {
            let handle = args["handle"]
                .as_str()
                .unwrap_or("")
                .trim_start_matches('@')
                .to_lowercase();
            let target = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
            let following = social_graph::toggle_follow(user, target.id).await?;
            Ok(json!({ "handle": target.handle, "following": following }))
        }
        "toggle_mute_or_block" => {
            let handle = args["handle"]
                .as_str()
                .unwrap_or("")
                .trim_start_matches('@')
                .to_lowercase();
            let target = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
            match args["action"].as_str() {
                Some("block") => {
                    let blocked = social_graph::toggle_block(user, target.id).await?;
                    Ok(json!({ "handle": target.handle, "blocked": blocked }))
                }
                _ => {
                    let muted = social_graph::toggle_mute(user, target.id).await?;
                    Ok(json!({ "handle": target.handle, "muted": muted }))
                }
            }
        }
        "list_notifications" => {
            let limit = args["limit"].as_u64().unwrap_or(25).clamp(1, 50);
            let mut query = AppNotification::query()
                .filter(AppNotification::user_id.eq(user.id))
                .order_by(AppNotification::created_at.desc())
                .limit(limit);
            if args["unread_only"].as_bool().unwrap_or(false) {
                query = query.filter(AppNotification::read_at.is_null());
            }
            let items = query.get().await?;

            if args["mark_read"].as_bool().unwrap_or(false) {
                let unread = AppNotification::query()
                    .filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null());
                update!(unread {
                    read_at: laravel::now()
                })
                .await?;
            }

            Ok(json!({ "notifications": items }))
        }
        "send_direct_message" => {
            let handle = args["handle"]
                .as_str()
                .unwrap_or("")
                .trim_start_matches('@')
                .to_lowercase();
            let target = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
            let conv = messages::find_or_create_conversation(user.id, target.id).await?;
            let media_url = args["media_url"].as_str().map(str::to_owned);
            let media_kind = media_url.as_ref().map(|u| {
                if u.ends_with(".gif") {
                    "gif".to_owned()
                } else {
                    "image".to_owned()
                }
            });
            let msg =
                messages::send_message(user, conv, args["body"].as_str().unwrap_or(""), media_url, media_kind).await?;
            Ok(json!({ "message": msg }))
        }
        "list_conversations" => {
            if let Some(cid) = args["conversation_id"].as_i64() {
                let conv = Conversation::find_or_fail(cid).await?;
                let msgs = messages::load_conversation_messages(&conv, user.id, true).await?;
                Ok(json!({ "conversation_id": cid, "messages": msgs }))
            } else {
                let conversations = messages::list_conversations_for(user.id).await?;
                Ok(json!({ "conversations": conversations }))
            }
        }
        "manage_list" => match args["action"].as_str().unwrap_or("list_mine") {
            "create" => {
                let list = lists::create_list(
                    user,
                    args["name"].as_str().or_abort(422)?,
                    args["description"].as_str().unwrap_or(""),
                    args["is_private"].as_bool().unwrap_or(false),
                )
                .await?;
                Ok(json!({ "list": list }))
            }
            "add_member" => {
                let list = UserList::find_or_fail(args["list_id"].as_i64().or_abort(422)?).await?;
                user.authorize(UserListPolicy::update, &list).await?;
                let handle = args["handle"]
                    .as_str()
                    .unwrap_or("")
                    .trim_start_matches('@')
                    .to_lowercase();
                let member = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
                let added = lists::add_member(user, list, member.id).await?;
                Ok(json!({ "added": added, "handle": member.handle }))
            }
            "remove_member" => {
                let list = UserList::find_or_fail(args["list_id"].as_i64().or_abort(422)?).await?;
                user.authorize(UserListPolicy::update, &list).await?;
                let handle = args["handle"]
                    .as_str()
                    .unwrap_or("")
                    .trim_start_matches('@')
                    .to_lowercase();
                let member = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;
                let removed = lists::remove_member(user, list, member.id).await?;
                Ok(json!({ "removed": removed, "handle": member.handle }))
            }
            "timeline" => {
                let list = UserList::find_or_fail(args["list_id"].as_i64().or_abort(422)?).await?;
                let items = lists::list_timeline(&list, Some(user.id), 30).await?;
                Ok(json!({ "list": list, "posts": items }))
            }
            _ => {
                let my_lists = UserList::query()
                    .filter(UserList::owner_id.eq(user.id))
                    .order_by(UserList::created_at.desc())
                    .get()
                    .await?;
                Ok(json!({ "lists": my_lists }))
            }
        },
        "list_scheduled_posts" => {
            if let Some(pid) = args["publish_post_id"].as_i64() {
                let post = Post::find_or_fail(pid).await?;
                user.authorize(PostPolicy::update, &post).await?;
                let published = posts::publish_scheduled_post(pid).await?;
                return Ok(json!({ "published": published, "post_id": pid }));
            }
            let raw = Post::query()
                .filter(Post::user_id.eq(user.id) & Post::status.eq(PostStatus::Scheduled))
                .order_by(Post::scheduled_at.asc())
                .get()
                .await?;
            let hydrated = posts::hydrate_posts(raw, Some(user.id)).await?;
            Ok(json!({ "scheduled_posts": hydrated }))
        }
        "get_analytics" => {
            let fresh = User::find_or_fail(user.id).await?;
            let analytics = feeds::user_analytics(&fresh).await?;
            Ok(json!({ "analytics": analytics }))
        }
        other => Err(laravel::Error::msg(format!("Unknown MCP tool: {other}"))),
    }
}

fn resource_definitions() -> Vec<Value> {
    vec![
        json!({ "uri": "oxidize://me", "name": "Current User Profile", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://timeline/for-you", "name": "For You Timeline", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://timeline/following", "name": "Following Timeline", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://trending", "name": "Trending Hashtags", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://notifications/unread", "name": "Unread Notifications", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://bookmarks", "name": "Saved Bookmarks", "mimeType": "application/json" }),
        json!({ "uri": "oxidize://analytics", "name": "Account Analytics", "mimeType": "application/json" }),
    ]
}

async fn read_resource(user: &User, params: Value) -> Result<Value, (i32, String)> {
    let uri = params
        .get("uri")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing resource uri".to_owned()))?;

    let payload: laravel::Result<Value> = match uri {
        "oxidize://me" => Ok(json!(
            User::find_or_fail(user.id).await.unwrap_or_else(|_| user.clone())
        )),
        "oxidize://timeline/for-you" => feeds::for_you_feed(Some(user.id), 20, 0).await.map(|v| json!(v)),
        "oxidize://timeline/following" => feeds::following_feed(user.id, 20, 0).await.map(|v| json!(v)),
        "oxidize://trending" => social_graph::trending_hashtags(12).await.map(|v| json!(v)),
        "oxidize://notifications/unread" => AppNotification::query()
            .filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null())
            .order_by(AppNotification::created_at.desc())
            .limit(30)
            .get()
            .await
            .map(|v| json!(v)),
        "oxidize://bookmarks" => feeds::bookmarks_feed(user.id, 25).await.map(|v| json!(v)),
        "oxidize://analytics" => feeds::user_analytics(user).await.map(|v| json!(v)),
        _ => return Err((-32602, format!("Unknown resource URI: {uri}"))),
    };

    match payload {
        Ok(data) => Ok(json!({
            "contents": [{
                "uri": uri,
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string())
            }]
        })),
        Err(err) => Err((-32603, err.to_string())),
    }
}

fn prompt_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "compose_thread",
            "description": "Draft and publish a punchy multi-post Oxidize thread on any topic.",
            "arguments": [
                { "name": "topic", "description": "Subject of the thread", "required": true },
                { "name": "parts", "description": "Number of posts (default 4)", "required": false }
            ]
        }),
        json!({
            "name": "daily_digest",
            "description": "Summarize the user's unread notifications, trending hashtags, and top Following posts.",
            "arguments": []
        }),
        json!({
            "name": "reply_coach",
            "description": "Inspect a post and craft thoughtful reply options.",
            "arguments": [
                { "name": "post_id", "description": "ID of the post to reply to", "required": true }
            ]
        }),
    ]
}

fn get_prompt(user: &User, params: Value) -> Result<Value, (i32, String)> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or((-32602, "Missing prompt name".to_owned()))?;
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));

    let text = match name {
        "compose_thread" => {
            let topic = args["topic"].as_str().unwrap_or("Laravel for Rust");
            let parts = args["parts"].as_str().unwrap_or("4");
            format!(
                "You are helping @{} craft a {parts}-part thread on Oxidize about: {topic}. Check `get_trending` for relevant hashtags, draft crisp posts under 280 characters each, and ask before calling `create_thread`.",
                user.handle
            )
        }
        "daily_digest" => format!(
            "Read `list_notifications` (unread_only: true), `get_trending`, and `get_timeline` (feed: 'following', limit: 15) for @{}, then present a concise daily briefing.",
            user.handle
        ),
        "reply_coach" => {
            let post_id = args["post_id"].as_str().unwrap_or("1");
            format!(
                "Call `get_post` with post_id {post_id}, analyze the conversation tone, and propose 3 concise reply angles for @{}.",
                user.handle
            )
        }
        other => return Err((-32602, format!("Unknown prompt: {other}"))),
    };

    Ok(json!({
        "description": format!("Oxidize MCP prompt: {name}"),
        "messages": [{
            "role": "user",
            "content": { "type": "text", "text": text }
        }]
    }))
}
