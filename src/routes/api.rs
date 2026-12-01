use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{feeds, social_graph};
use crate::http::guards::ApiTokens;
use crate::http::handlers::mcp;
use crate::models::User;

fn api_rate_limit_per_minute() -> u32 {
    std::env::var("API_RATE_LIMIT_PER_MINUTE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(600)
}

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({
            "app": "Oxidize",
            "version": env!("CARGO_PKG_VERSION"),
            "laravel": laravel::VERSION,
            "mcp_protocol": crate::mcp::PROTOCOL_VERSION,
        }))
    });

    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(api_rate_limit_per_minute()).bucket("api"))
        .group(|route| {
            route.get("/mcp", mcp::info);
            route.post("/mcp", mcp::handle_http);
            route.delete("/mcp", async || (laravel::http::StatusCode::NO_CONTENT, ""));

            route.get("/v1/me", async |Authenticated(user): Authenticated<User>| {
                Json(json!({ "user": user }))
            });
            route.get(
                "/v1/timeline",
                async |Authenticated(user): Authenticated<User>| -> laravel::Result<Json<serde_json::Value>> {
                    let posts = feeds::for_you_feed_shared(Some(user.id), 25, 0).await?;
                    Ok(Json(json!({ "posts": posts })))
                },
            );
            route.get("/v1/trending", async || -> laravel::Result<Json<serde_json::Value>> {
                let trends = social_graph::trending_hashtags_shared(10).await?;
                Ok(Json(json!({ "trends": trends })))
            });
        });
}
