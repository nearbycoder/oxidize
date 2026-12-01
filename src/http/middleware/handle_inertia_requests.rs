use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, OnceLock, RwLock};

use laravel::inertia::{self, PageObject, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::{self, Html};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::actions::{messages, social_graph};
use crate::models::User;
use crate::support::hot_cache;

const DEFAULT_DESCRIPTION: &str = "Full-stack microblogging powered by Laravel for Rust, Inertia v3, Reverb WebSockets, Durable Workflows, and a 28-tool MCP server.";

#[derive(Serialize)]
struct AuthProp {
    user: Option<User>,
}

#[derive(Serialize)]
struct CountsProp {
    notifications: i64,
    messages: i64,
}

#[derive(Serialize)]
struct RealtimeProp {
    enabled: bool,
}

struct SocialMeta {
    title: String,
    description: String,
    og_type: &'static str,
    url: String,
    image: String,
    image_alt: String,
}

fn reverb_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var("BROADCAST_CONNECTION")
            .map(|v| v == "reverb")
            .unwrap_or(false)
    })
}

fn cached_manifest_version() -> Option<String> {
    if laravel::config().app.debug || !hot_cache::is_enabled() {
        return None;
    }

    static VERSION: OnceLock<Option<String>> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            let path = laravel::config().app.public_path("build/manifest.json");
            let bytes = std::fs::read(path).ok()?;
            Some(hex::encode(Sha256::digest(&bytes)))
        })
        .clone()
}

fn cached_head_prefix(component: &str) -> Arc<String> {
    static PREFIXES: OnceLock<RwLock<HashMap<String, Arc<String>>>> = OnceLock::new();
    let map = PREFIXES.get_or_init(|| RwLock::new(HashMap::with_capacity(32)));

    if let Ok(guard) = map.read()
        && let Some(prefix) = guard.get(component)
    {
        return Arc::clone(prefix);
    }

    let refresh = view::vite_react_refresh();
    let page_entry = format!("resources/js/pages/{component}.tsx");
    let vite_tags = view::vite(["resources/js/app.tsx", page_entry.as_str()]);

    let mut prefix = String::with_capacity(768 + vite_tags.as_str().len());
    prefix.push_str(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"lights_out\">\n<head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">\n\
         <meta name=\"theme-color\" content=\"#000000\">\n\
         <link rel=\"icon\" href=\"/favicon.ico\" sizes=\"any\">\n\
         <link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"/favicon-32x32.png\">\n\
         <link rel=\"icon\" type=\"image/png\" sizes=\"16x16\" href=\"/favicon-16x16.png\">\n\
         <link rel=\"apple-touch-icon\" sizes=\"180x180\" href=\"/apple-touch-icon.png\">\n\
         <link rel=\"manifest\" href=\"/site.webmanifest\">\n\
         <link rel=\"preconnect\" href=\"https://fonts.bunny.net\">\n\
         <link rel=\"stylesheet\" href=\"https://fonts.bunny.net/css?family=instrument-sans:400,500,600,700|jetbrains-mono:400,500\">\n",
    );
    prefix.push_str(refresh.as_str());
    prefix.push_str(vite_tags.as_str());

    let arc = Arc::new(prefix);
    if let Ok(mut guard) = map.write() {
        guard.insert(component.to_owned(), Arc::clone(&arc));
    }
    arc
}

fn collapse_whitespace(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut count = 0usize;
    let mut truncated = false;

    for word in text.split_whitespace() {
        let word_len = word.chars().count();
        let sep = usize::from(!out.is_empty());
        if count + sep + word_len > max_chars {
            truncated = true;
            break;
        }
        if sep == 1 {
            out.push(' ');
            count += 1;
        }
        out.push_str(word);
        count += word_len;
    }

    if truncated {
        out.push_str("...");
    }
    out
}

fn short_version_hash(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    hex::encode(&digest[..5])
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn str_at<'a>(val: &'a Value, keys: &[&str]) -> Option<&'a str> {
    let mut cur = val;
    for k in keys {
        cur = cur.get(*k)?;
    }
    cur.as_str()
}

fn i64_at(val: &Value, keys: &[&str]) -> Option<i64> {
    let mut cur = val;
    for k in keys {
        cur = cur.get(*k)?;
    }
    cur.as_i64()
}

fn build_social_meta(page: &PageObject) -> SocialMeta {
    let config = laravel::config();
    let base_url = config.app.url.trim_end_matches('/');
    let path = if page.url.starts_with('/') {
        page.url.as_str()
    } else {
        "/"
    };
    let canonical_url = format!("{base_url}{path}");
    let default_image = format!("{base_url}/og/default.png");

    match page.component.as_str() {
        "Posts/Show" => {
            if let Some(post) = page.props.get("post") {
                let post_id = i64_at(post, &["id"]).unwrap_or(0);
                let author_name = str_at(post, &["author", "name"]).unwrap_or("Oxidize");
                let author_handle = str_at(post, &["author", "handle"]).unwrap_or("oxidize");
                let body = str_at(post, &["body"]).unwrap_or("");
                let excerpt = collapse_whitespace(body, 200);
                let description = if excerpt.is_empty() {
                    format!("View this post by @{author_handle} on Oxidize.")
                } else {
                    excerpt.clone()
                };
                let edited = str_at(post, &["edited_at"]).unwrap_or("");
                let likes = i64_at(post, &["likes_count"]).unwrap_or(0);
                let replies = i64_at(post, &["replies_count"]).unwrap_or(0);
                let reposts = i64_at(post, &["reposts_count"]).unwrap_or(0);
                let ver = short_version_hash(&format!("{post_id}:{edited}:{likes}:{replies}:{reposts}:{body}"));
                let image = if post_id > 0 {
                    format!("{base_url}/og/posts/{post_id}/card.png?v={ver}")
                } else {
                    default_image
                };
                let image_alt = if excerpt.is_empty() {
                    format!("Post by {author_name} (@{author_handle}) on Oxidize")
                } else {
                    format!(
                        "{author_name} (@{author_handle}): {}",
                        collapse_whitespace(&excerpt, 120)
                    )
                };

                return SocialMeta {
                    title: format!("{author_name} (@{author_handle}) on Oxidize"),
                    description,
                    og_type: "article",
                    url: canonical_url,
                    image,
                    image_alt,
                };
            }
        }
        "Profile/Show" => {
            if let Some(profile) = page.props.get("profile") {
                let name = str_at(profile, &["name"]).unwrap_or("Oxidize");
                let handle = str_at(profile, &["handle"]).unwrap_or("oxidize");
                let bio = collapse_whitespace(str_at(profile, &["bio"]).unwrap_or(""), 190);
                let followers = i64_at(profile, &["followers_count"]).unwrap_or(0);
                let posts_count = i64_at(profile, &["posts_count"]).unwrap_or(0);
                let updated = str_at(profile, &["updated_at"]).unwrap_or("");
                let description = if bio.is_empty() {
                    format!("{followers} followers · {posts_count} posts on Oxidize.")
                } else {
                    bio
                };
                let ver = short_version_hash(&format!("{handle}:{updated}:{followers}:{posts_count}"));

                return SocialMeta {
                    title: format!("{name} (@{handle}) — Oxidize"),
                    description,
                    og_type: "profile",
                    url: canonical_url,
                    image: format!("{base_url}/og/users/{handle}/card.png?v={ver}"),
                    image_alt: format!("{name} (@{handle}) profile on Oxidize"),
                };
            }
        }
        "Explore" => {
            let query = page.props.get("query").and_then(Value::as_str).unwrap_or("").trim();
            if let Some(raw_tag) = query.strip_prefix('#').filter(|t| !t.is_empty()) {
                let clean_tag: String = raw_tag
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect::<String>()
                    .to_lowercase();
                if !clean_tag.is_empty() {
                    return SocialMeta {
                        title: format!("#{clean_tag} — Explore Oxidize"),
                        description: format!(
                            "Browse the latest posts and conversations tagged #{clean_tag} on Oxidize."
                        ),
                        og_type: "website",
                        url: canonical_url,
                        image: format!("{base_url}/og/hashtags/{clean_tag}/card.png"),
                        image_alt: format!("#{clean_tag} trending on Oxidize"),
                    };
                }
            }
            let title = if query.is_empty() {
                "Explore — Oxidize".to_owned()
            } else {
                format!("Search \"{}\" — Oxidize", collapse_whitespace(query, 48))
            };
            return SocialMeta {
                title,
                description: "Discover trending hashtags, conversations, and builders on Oxidize.".to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Explore Oxidize".to_owned(),
            };
        }
        "Lists/Show" => {
            if let Some(list) = page.props.get("list") {
                let is_private = list.get("is_private").and_then(Value::as_bool).unwrap_or(false);
                if !is_private {
                    let list_id = i64_at(list, &["id"]).unwrap_or(0);
                    let name = str_at(list, &["name"]).unwrap_or("List");
                    let members = i64_at(list, &["members_count"]).unwrap_or(0);
                    let owner_handle = page
                        .props
                        .get("owner")
                        .and_then(|o| str_at(o, &["handle"]))
                        .unwrap_or("oxidize");
                    let desc = collapse_whitespace(str_at(list, &["description"]).unwrap_or(""), 180);
                    let description = if desc.is_empty() {
                        format!("Curated by @{owner_handle} · {members} members on Oxidize.")
                    } else {
                        desc
                    };
                    let image = if list_id > 0 {
                        format!("{base_url}/og/lists/{list_id}/card.png")
                    } else {
                        default_image
                    };

                    return SocialMeta {
                        title: format!("{name} · List by @{owner_handle} — Oxidize"),
                        description,
                        og_type: "website",
                        url: canonical_url,
                        image,
                        image_alt: format!("{name} curated list on Oxidize"),
                    };
                }
            }
        }
        "Messages/Index" => {
            return SocialMeta {
                title: "Messages — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize — Microblogging on Laravel for Rust".to_owned(),
            };
        }
        "Notifications" => {
            return SocialMeta {
                title: "Notifications — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize — Microblogging on Laravel for Rust".to_owned(),
            };
        }
        "Bookmarks" => {
            return SocialMeta {
                title: "Bookmarks — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize — Microblogging on Laravel for Rust".to_owned(),
            };
        }
        "Lists/Index" => {
            return SocialMeta {
                title: "Lists — Oxidize".to_owned(),
                description: "Curated timelines of accounts on Oxidize.".to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize Lists".to_owned(),
            };
        }
        "Scheduled" => {
            return SocialMeta {
                title: "Scheduled Posts — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize Scheduled Posts".to_owned(),
            };
        }
        "Settings" => {
            return SocialMeta {
                title: "Settings & MCP — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Oxidize Settings & MCP".to_owned(),
            };
        }
        "Auth/Login" => {
            return SocialMeta {
                title: "Sign in — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Sign in to Oxidize".to_owned(),
            };
        }
        "Auth/Register" => {
            return SocialMeta {
                title: "Create account — Oxidize".to_owned(),
                description: DEFAULT_DESCRIPTION.to_owned(),
                og_type: "website",
                url: canonical_url,
                image: default_image,
                image_alt: "Join Oxidize".to_owned(),
            };
        }
        _ => {}
    }

    SocialMeta {
        title: "Oxidize — Microblogging on Laravel for Rust".to_owned(),
        description: DEFAULT_DESCRIPTION.to_owned(),
        og_type: "website",
        url: canonical_url,
        image: default_image,
        image_alt: "Oxidize — Microblogging at native Rust speed".to_owned(),
    }
}

fn render_social_meta_html(page: &PageObject) -> String {
    let meta = build_social_meta(page);
    let title = escape_html(&meta.title);
    let description = escape_html(&meta.description);
    let url = escape_html(&meta.url);
    let image = escape_html(&meta.image);
    let image_alt = escape_html(&meta.image_alt);

    let mut out = String::with_capacity(900);
    let _ = write!(
        out,
        "<title>{title}</title>\n\
         <meta name=\"description\" content=\"{description}\">\n\
         <link rel=\"canonical\" href=\"{url}\">\n\
         <meta property=\"og:site_name\" content=\"Oxidize\">\n\
         <meta property=\"og:type\" content=\"{og_type}\">\n\
         <meta property=\"og:title\" content=\"{title}\">\n\
         <meta property=\"og:description\" content=\"{description}\">\n\
         <meta property=\"og:url\" content=\"{url}\">\n\
         <meta property=\"og:image\" content=\"{image}\">\n\
         <meta property=\"og:image:type\" content=\"image/png\">\n\
         <meta property=\"og:image:width\" content=\"1200\">\n\
         <meta property=\"og:image:height\" content=\"630\">\n\
         <meta property=\"og:image:alt\" content=\"{image_alt}\">\n\
         <meta name=\"twitter:card\" content=\"summary_large_image\">\n\
         <meta name=\"twitter:title\" content=\"{title}\">\n\
         <meta name=\"twitter:description\" content=\"{description}\">\n\
         <meta name=\"twitter:image\" content=\"{image}\">\n\
         <meta name=\"twitter:image:alt\" content=\"{image_alt}\">\n",
        og_type = meta.og_type,
    );
    out
}

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn version(&self) -> Option<String> {
        cached_manifest_version()
    }

    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let social_meta = render_social_meta_html(page.page());

        if laravel::config().app.debug || !hot_cache::is_enabled() {
            return page
                .view("app")
                .with_html("social_meta", Html::raw(social_meta))
                .render();
        }

        let prefix = cached_head_prefix(&page.page().component);
        let head = page.head();
        let body = page.body();

        let mut html =
            String::with_capacity(prefix.len() + social_meta.len() + head.as_str().len() + body.as_str().len() + 64);
        html.push_str(&prefix);
        html.push_str(&social_meta);
        html.push_str(head.as_str());
        html.push_str("</head><body class=\"antialiased\">");
        html.push_str(body.as_str());
        html.push_str("</body></html>");

        Ok(Html::raw(html))
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let (unread_notifications, unread_messages) = match &user {
            Some(u) => {
                let (notifs, dms) = tokio::join!(
                    social_graph::unread_notifications_count(u.id),
                    messages::unread_dm_count(u.id),
                );
                (notifs.unwrap_or(0), dms.unwrap_or(0))
            }
            None => (0, 0),
        };

        Ok(props! {
            name => laravel::config().app.name.as_str(),
            auth => AuthProp { user },
            counts => CountsProp {
                notifications: unread_notifications,
                messages: unread_messages,
            },
            realtime => RealtimeProp {
                enabled: reverb_enabled(),
            },
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
