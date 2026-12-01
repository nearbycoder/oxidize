use laravel::prelude::*;
use serde_json::{Value, json};

use crate::mcp;
use crate::models::User;

pub async fn handle_http(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let payload: Value = request.parse()?;

    match mcp::handle_rpc(&user, payload).await {
        Some(response) => Ok(Json(response).into_response()),
        None => Ok((laravel::http::StatusCode::ACCEPTED, "").into_response()),
    }
}

pub async fn info(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({
        "name": mcp::SERVER_NAME,
        "version": mcp::SERVER_VERSION,
        "protocolVersion": mcp::PROTOCOL_VERSION,
        "transport": "streamable-http",
        "authenticated_as": user.handle,
        "tools_count": mcp::tool_definitions().len(),
    }))
}

pub async fn invoke_from_session(
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let payload: Value = request.parse()?;
    let response = mcp::handle_rpc(&user, payload)
        .await
        .unwrap_or_else(|| json!({ "ok": true }));
    Ok(Json(response))
}
