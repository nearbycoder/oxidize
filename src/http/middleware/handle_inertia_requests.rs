use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::{self, Html};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::actions::{messages, social_graph};
use crate::models::User;
use crate::support::hot_cache;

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

    let mut prefix = String::with_capacity(512 + vite_tags.as_str().len());
    prefix.push_str(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"lights_out\">\n<head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1, viewport-fit=cover\">\n\
         <meta name=\"theme-color\" content=\"#000000\">\n\
         <title>Oxidize — Microblogging on Laravel for Rust</title>\n\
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

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn version(&self) -> Option<String> {
        cached_manifest_version()
    }

    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        if laravel::config().app.debug || !hot_cache::is_enabled() {
            return page.view("app").render();
        }

        let prefix = cached_head_prefix(&page.page().component);
        let head = page.head();
        let body = page.body();

        let mut html = String::with_capacity(prefix.len() + head.as_str().len() + body.as_str().len() + 64);
        html.push_str(&prefix);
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
