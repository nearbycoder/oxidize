use app::actions::tokens;
use app::models::User;
use base64::Engine as _;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

const TINY_GIF_BYTES: &[u8] = &[
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x2C, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02, 0x02, 0x44, 0x01, 0x00, 0x3B,
];

#[laravel::test]
async fn mcp_endpoint_requires_valid_bearer_token(app: Application) {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }))
        .await
        .assert_unauthorized();

    app.post("/api/mcp")
        .token("ox_invalid_token")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn mcp_server_executes_tools_media_uploads_resources_and_prompts(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = create!(User::factory() {
        name: "MCP Operator",
        handle: "mcp_ops",
    })
    .await?;
    let peer = create!(User::factory() {
        name: "Peer User",
        handle: "peer_user",
    })
    .await?;

    let created_token = tokens::create_token(&user, "Test MCP", Some("*")).await?;
    let token = &created_token.plaintext;

    let init = app
        .post("/api/mcp")
        .token(token)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize" }))
        .await
        .assert_ok()
        .json();
    assert_eq!(init["result"]["serverInfo"]["name"], "oxidize-mcp");

    let tools_list = app
        .post("/api/mcp")
        .token(token)
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .await
        .assert_ok()
        .json();
    assert!(tools_list["result"]["tools"].as_array().unwrap().len() >= 25);

    let b64 = base64::engine::general_purpose::STANDARD.encode(TINY_GIF_BYTES);
    let upload = app
        .post("/api/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "upload_media",
                "arguments": {
                    "data_base64": b64,
                    "alt_text": "Animated MCP GIF"
                }
            }
        }))
        .await
        .assert_ok()
        .json();
    let media_id = upload["result"]["structuredContent"]["media"]["id"].as_i64().unwrap();

    let created_post = app
        .post("/api/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "create_post",
                "arguments": {
                    "body": "Hello from MCP over #LaravelRust!",
                    "media_ids": [media_id]
                }
            }
        }))
        .await
        .assert_ok()
        .json();
    let post_id = created_post["result"]["structuredContent"]["post"]["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        created_post["result"]["structuredContent"]["post"]["media"][0]["kind"],
        "gif"
    );

    let dm = app
        .post("/api/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "send_direct_message",
                "arguments": {
                    "handle": peer.handle,
                    "body": "Sent on-demand via MCP!"
                }
            }
        }))
        .await
        .assert_ok()
        .json();
    assert_eq!(dm["result"]["isError"], false);

    let resource = app
        .post("/api/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "resources/read",
            "params": { "uri": "oxidize://trending" }
        }))
        .await
        .assert_ok()
        .json();
    assert!(
        resource["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("laravelrust")
    );

    let prompt = app
        .post("/api/mcp")
        .token(token)
        .json(json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "prompts/get",
            "params": {
                "name": "reply_coach",
                "arguments": { "post_id": post_id.to_string() }
            }
        }))
        .await
        .assert_ok()
        .json();
    assert!(
        prompt["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .contains("@mcp_ops")
    );

    Ok(())
}
