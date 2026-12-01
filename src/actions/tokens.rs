use laravel::model::create;
use serde::Serialize;

use crate::http::guards::hash_token;
use crate::models::{ApiToken, User};

#[derive(Clone, Debug, Serialize)]
pub struct CreatedApiToken {
    pub token: ApiToken,
    pub plaintext: String,
}

pub async fn create_token(user: &User, name: &str, abilities: Option<&str>) -> laravel::Result<CreatedApiToken> {
    let raw_secret = laravel::str::random(40);
    let plaintext = format!("ox_{raw_secret}");
    let token_hash = hash_token(&plaintext);
    let token_prefix = plaintext.chars().take(12).collect::<String>();
    let abilities = abilities.unwrap_or("*");

    let token = create!(ApiToken {
        user_id: user.id,
        name: name.trim(),
        token_hash,
        token_prefix,
        abilities,
    })
    .await?;

    Ok(CreatedApiToken { token, plaintext })
}

pub async fn list_tokens(user_id: i64) -> laravel::Result<Vec<ApiToken>> {
    ApiToken::query()
        .filter(ApiToken::user_id.eq(user_id))
        .order_by(ApiToken::created_at.desc())
        .get()
        .await
}

pub async fn revoke_token(user_id: i64, token_id: i64) -> laravel::Result<bool> {
    let Some(token) = ApiToken::first_where(ApiToken::id.eq(token_id) & ApiToken::user_id.eq(user_id)).await? else {
        return Ok(false);
    };

    token.delete().await?;
    crate::support::hot_cache::bump_auth_epoch();
    Ok(true)
}
