use laravel::console::{Console, command};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::http::guards::resolve_token_user;
use crate::mcp;
use crate::models::User;

/// Run the Oxidize Model Context Protocol (MCP) server over stdio.
#[command("mcp:serve")]
pub async fn mcp_serve(
    /// Authenticate as a specific user handle (e.g. ferris).
    #[arg(long)]
    user: Option<String>,
    /// Authenticate with an Oxidize personal API token (or set OXIDIZE_MCP_TOKEN).
    #[arg(long)]
    token: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let resolved_user = if let Some(tok) = token
        .or_else(|| std::env::var("OXIDIZE_MCP_TOKEN").ok())
        .filter(|s| !s.trim().is_empty())
    {
        resolve_token_user(&tok).await?
    } else if let Some(raw_handle) = user {
        let handle = raw_handle.trim().trim_start_matches('@').to_lowercase();
        User::first_where(User::handle.eq(&handle)).await?
    } else {
        User::query().order_by(User::id.asc()).first().await?
    };

    let Some(acting_user) = resolved_user else {
        console.error("No user found for MCP session. Pass --user <handle> or --token <ox_...>.");
        return Ok(1);
    };

    console.info(format!(
        "Oxidize MCP stdio server ready as @{} (protocol {})",
        acting_user.handle,
        mcp::PROTOCOL_VERSION
    ));

    let stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();
    let mut lines = BufReader::new(stdin).lines();

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let response = match serde_json::from_str::<serde_json::Value>(trimmed) {
            Ok(payload) => mcp::handle_rpc(&acting_user, payload).await,
            Err(err) => Some(serde_json::json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": format!("Parse error: {err}") }
            })),
        };

        if let Some(resp) = response {
            let mut encoded = serde_json::to_string(&resp)?;
            encoded.push('\n');
            stdout.write_all(encoded.as_bytes()).await?;
            stdout.flush().await?;
        }
    }

    Ok(0)
}
