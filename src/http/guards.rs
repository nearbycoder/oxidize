use std::time::{Duration, Instant};

use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::{ApiToken, User};
use crate::support::hot_cache::{self, CachedApiToken};

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        resolve_token_user(token).await
    }
}

pub fn hash_token(plaintext: &str) -> String {
    hex::encode(Sha256::digest(plaintext.as_bytes()))
}

pub async fn resolve_token_user(plaintext: &str) -> laravel::Result<Option<User>> {
    let hash = hash_token(plaintext.trim());

    if let Some(cached) = hot_cache::get_api_token(&hash) {
        if let Some(expires_at) = cached.expires_at
            && expires_at < laravel::now().into()
        {
            return Ok(None);
        }

        if cached.last_db_touch.elapsed() >= Duration::from_secs(60) {
            let token_id = cached.token_id;
            hot_cache::put_api_token(
                hash,
                CachedApiToken {
                    token_id,
                    user: cached.user.clone(),
                    expires_at: cached.expires_at,
                    last_db_touch: Instant::now(),
                },
            );
            touch_token_last_used(token_id).await;
        }

        return Ok(Some(cached.user.clone()));
    }

    let Some(mut record) = ApiToken::first_where(ApiToken::token_hash.eq(&hash)).await? else {
        return Ok(None);
    };

    if let Some(expires_at) = record.expires_at
        && expires_at < laravel::now().into()
    {
        return Ok(None);
    }

    let Some(user) = User::find(record.user_id).await? else {
        return Ok(None);
    };

    let should_touch = record
        .last_used_at
        .map(|ts| ts < (laravel::now() - 60.seconds()).into())
        .unwrap_or(true);

    if should_touch {
        let _ = update!(record {
            last_used_at: laravel::now()
        })
        .await;
    }

    hot_cache::put_api_token(
        hash,
        CachedApiToken {
            token_id: record.id,
            user: user.clone(),
            expires_at: record.expires_at,
            last_db_touch: Instant::now(),
        },
    );

    Ok(Some(user))
}

async fn touch_token_last_used(token_id: i64) {
    if let Ok(Some(mut rec)) = ApiToken::find(token_id).await {
        let _ = update!(rec {
            last_used_at: laravel::now()
        })
        .await;
    }
}
