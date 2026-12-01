use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use laravel::model::{create, update};
use serde_json::Value;

use crate::models::{SocialAccount, User};

pub struct Discord;

impl Driver for Discord {
    fn authorize_url(&self) -> String {
        "https://discord.com/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://discord.com/api/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["identify", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://discord.com/api/users/@me")
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        let id = user["id"].as_str().unwrap_or_default().to_owned();
        let avatar = user["avatar"]
            .as_str()
            .filter(|hash| !hash.is_empty())
            .map(|hash| format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png"));

        Ok(Profile {
            id,
            name: user["global_name"]
                .as_str()
                .or_else(|| user["username"].as_str())
                .map(str::to_owned),
            nickname: user["username"].as_str().map(str::to_owned),
            email: user["email"].as_str().map(|address| Email {
                address: address.to_owned(),
                verified: user["verified"] == true,
            }),
            avatar,
            raw: user,
        })
    }
}

pub fn sanitize_handle(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .trim_start_matches('@')
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();

    let mut collapsed = String::with_capacity(cleaned.len());
    let mut prev_underscore = false;

    for ch in cleaned.chars() {
        if ch == '_' {
            if !prev_underscore && !collapsed.is_empty() {
                collapsed.push(ch);
                prev_underscore = true;
            }
        } else {
            collapsed.push(ch);
            prev_underscore = false;
        }
    }

    let trimmed = collapsed.trim_matches('_').chars().take(24).collect::<String>();

    if trimmed.len() >= 3 {
        trimmed
    } else {
        format!("user_{}", laravel::str::random(6).to_lowercase())
    }
}

pub async fn generate_unique_handle(preferred: &str) -> laravel::Result<String> {
    let base = sanitize_handle(preferred);

    if User::first_where(User::handle.eq(&base)).await?.is_none() {
        return Ok(base);
    }

    for suffix in 1..=25 {
        let candidate = format!("{}_{}", base.chars().take(19).collect::<String>(), suffix);

        if User::first_where(User::handle.eq(&candidate)).await?.is_none() {
            return Ok(candidate);
        }
    }

    Ok(format!(
        "{}_{}",
        base.chars().take(15).collect::<String>(),
        laravel::str::random(6).to_lowercase()
    ))
}

pub async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let provider_name = profile.provider.as_str();

    if let Some(account) = SocialAccount::first_where(
        SocialAccount::provider.eq(provider_name) & SocialAccount::provider_id.eq(&profile.id),
    )
    .await?
    {
        return User::find(account.user_id).await;
    }

    if let Some(linked) =
        User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?
    {
        upsert_social_account(linked.id, profile).await?;
        return Ok(Some(linked));
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };

    let normalized_email = email.to_lowercase();

    if let Some(mut user) = User::first_where(User::email.eq(&normalized_email)).await? {
        if user.email_verified_at.is_none() {
            update!(user {
                password: None::<laravel::hash::PasswordHash>,
                email_verified_at: laravel::now(),
            })
            .await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id,
            })
            .await?;
        }

        if user.avatar_url.is_none()
            && let Some(avatar) = &profile.avatar
        {
            update!(user { avatar_url: avatar }).await?;
        }

        upsert_social_account(user.id, profile).await?;
        return Ok(Some(user));
    }

    let handle_seed = profile
        .nickname
        .as_deref()
        .or(profile.name.as_deref())
        .unwrap_or_else(|| normalized_email.split('@').next().unwrap_or("oxidizer"));
    let handle = generate_unique_handle(handle_seed).await?;
    let display_name = profile
        .name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(&handle);

    let user = create!(User {
        name: display_name,
        handle,
        email: normalized_email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
        avatar_url: profile.avatar.clone(),
    })
    .await?;

    upsert_social_account(user.id, profile).await?;

    Ok(Some(user))
}

pub async fn upsert_social_account(user_id: i64, profile: &social::User) -> laravel::Result<()> {
    let provider_name = profile.provider.as_str();

    if let Some(mut existing) =
        SocialAccount::first_where(SocialAccount::user_id.eq(user_id) & SocialAccount::provider.eq(provider_name))
            .await?
    {
        update!(existing {
            provider_id: &profile.id,
            provider_nickname: profile.nickname.clone(),
            provider_avatar: profile.avatar.clone(),
        })
        .await?;
    } else {
        create!(SocialAccount {
            user_id,
            provider: provider_name,
            provider_id: &profile.id,
            provider_nickname: profile.nickname.clone(),
            provider_avatar: profile.avatar.clone(),
        })
        .await?;
    }

    Ok(())
}
