use laravel::console::{Console, command};

use crate::actions::tokens;
use crate::models::User;

/// Create a Personal Access Token for the Oxidize REST API & MCP server.
#[command("token:create")]
pub async fn create_token_cmd(
    /// The @handle of the user to issue the token for.
    handle: String,
    /// Human-readable label for this token.
    #[arg(long, default_value = "CLI MCP Token")]
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let clean = handle.trim().trim_start_matches('@').to_lowercase();
    let Some(user) = User::first_where(User::handle.eq(&clean)).await? else {
        console.error(format!("User @{clean} not found."));
        return Ok(1);
    };

    let created = tokens::create_token(&user, &name, Some("*")).await?;
    console.success(format!("Issued MCP token for @{}", user.handle));
    console.line(created.plaintext);
    Ok(0)
}
