use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{social_graph, tokens};
use crate::config::services::SocialConfig;
use crate::models::{Block, Mute, SocialAccount, ThemeMode, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateTokenInput {
    #[validate(required, max_length(100))]
    pub name: String,
    pub abilities: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateThemeInput {
    pub theme: ThemeMode,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetPasswordInput {
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let api_tokens = tokens::list_tokens(user.id).await?;
    let social_accounts = SocialAccount::query()
        .filter(SocialAccount::user_id.eq(user.id))
        .get()
        .await?;
    let enabled_providers = laravel::config().section::<SocialConfig>().enabled_providers();

    let blocked_ids = Block::query()
        .filter(Block::blocker_id.eq(user.id))
        .pluck(Block::blocked_id)
        .await?;
    let muted_ids = Mute::query()
        .filter(Mute::muter_id.eq(user.id))
        .pluck(Mute::muted_id)
        .await?;

    let blocked_users = if blocked_ids.is_empty() {
        Vec::new()
    } else {
        let rows = User::query().filter(User::id.is_in(blocked_ids)).get().await?;
        social_graph::hydrate_user_cards(rows, Some(user.id)).await?
    };

    let muted_users = if muted_ids.is_empty() {
        Vec::new()
    } else {
        let rows = User::query().filter(User::id.is_in(muted_ids)).get().await?;
        social_graph::hydrate_user_cards(rows, Some(user.id)).await?
    };

    let app_url = laravel::config().app.url.clone();
    let has_password = user.password.is_some();

    Ok(inertia::render(
        "Settings",
        props! {
            api_tokens,
            social_accounts,
            enabled_providers,
            blocked_users,
            muted_users,
            app_url,
            has_password,
        },
    ))
}

pub async fn store_token(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CreateTokenInput>,
) -> laravel::Result<Redirect> {
    let raw_abilities = input.abilities.as_deref().unwrap_or("").trim();
    let abilities = if raw_abilities.is_empty() { "*" } else { raw_abilities };
    let created = tokens::create_token(&user, &input.name, Some(abilities)).await?;

    inertia::flash("new_token", created.plaintext)?;
    inertia::flash("toast", format!("Created MCP / API token \"{}\".", created.token.name))?;
    Ok(Redirect::back())
}

pub async fn destroy_token(
    Authenticated(user): Authenticated<User>,
    Params(token_id): Params<i64>,
) -> laravel::Result<Redirect> {
    tokens::revoke_token(user.id, token_id).await?;
    inertia::flash("toast", "API token revoked.")?;
    Ok(Redirect::back())
}

pub async fn update_theme(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateThemeInput>,
) -> laravel::Result<Redirect> {
    update!(user { theme: input.theme }).await?;
    Ok(Redirect::back())
}

pub async fn update_password(auth: Auth<User>, Valid(input): Valid<SetPasswordInput>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;
    inertia::flash("toast", "Password updated across devices.")?;
    Ok(Redirect::back())
}
