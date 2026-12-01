use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::{auth as auth_handlers, settings, timeline};
use crate::models::{SocialAccount, User};
use crate::support::social as social_support;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => {
            return Ok(redirect!(auth_handlers::show_login).with("status", "Social login was cancelled."));
        }
        Err(error) => return Err(error.into()),
    };

    if let Some(current_user) = auth.user().await? {
        let already_other = SocialAccount::first_where(
            SocialAccount::provider.eq(profile.provider.as_str())
                & SocialAccount::provider_id.eq(&profile.id)
                & SocialAccount::user_id.ne(current_user.id),
        )
        .await?;

        if already_other.is_some() {
            inertia::flash("toast", "That social account is already linked to another user.")?;
            return Ok(redirect!(settings::index));
        }

        social_support::upsert_social_account(current_user.id, &profile).await?;
        inertia::flash("toast", format!("Connected {} account.", profile.provider.as_str()))?;
        return Ok(redirect!(settings::index));
    }

    let Some(user) = social_support::find_or_create_user(&profile).await? else {
        return Ok(redirect!(auth_handlers::show_login)
            .with("status", "We couldn't confirm your email address from that provider."));
    };

    auth.login(&user).remember(true).await?;
    inertia::flash("toast", format!("Signed in as @{}!", user.handle))?;

    Ok(Redirect::intended(timeline::index, ()))
}

pub async fn unlink(
    Authenticated(user): Authenticated<User>,
    Params(provider): Params<String>,
) -> laravel::Result<Redirect> {
    let linked = SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .get()
        .await?;

    if user.password.is_none() && linked.len() <= 1 {
        inertia::flash("toast", "Set a password before disconnecting your only social login.")?;
        return Ok(Redirect::back());
    }

    if let Some(account) = linked.into_iter().find(|a| a.provider == provider) {
        account.delete().await?;
        inertia::flash("toast", format!("Disconnected {provider}."))?;
    }

    Ok(Redirect::back())
}
