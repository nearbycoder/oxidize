use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::config::services::SocialConfig;
use crate::http::handlers::timeline;
use crate::models::User;
use crate::support::social;

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    pub identifier: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(80))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(24))]
    pub handle: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    let providers = laravel::config().section::<SocialConfig>().enabled_providers();
    inertia::render("Auth/Login", props! { providers })
}

pub async fn login(auth: Auth<User>, input: ValidRequest<LoginInput>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(10);
    let key = format!("login:{}|{}", input.identifier.trim(), input.request().ip());
    rate_limit::check(&key, limit).await??;

    let identifier = input.identifier.trim().trim_start_matches('@');
    let email = if identifier.contains('@') {
        identifier.to_owned()
    } else {
        match User::first_where(User::handle.eq(identifier)).await? {
            Some(user) => user.email,
            None => {
                rate_limit::hit(&key, limit).await?;
                invalid!(identifier => "These credentials do not match our records.");
            }
        }
    };

    if auth
        .attempt(&email, &input.password)
        .remember(input.remember)
        .await
        .is_err()
    {
        rate_limit::hit(&key, limit).await?;
        invalid!(identifier => "These credentials do not match our records.");
    }

    rate_limit::clear(&key).await?;
    Ok(Redirect::intended(timeline::index, ()))
}

pub async fn show_register() -> Page {
    let providers = laravel::config().section::<SocialConfig>().enabled_providers();
    inertia::render("Auth/Register", props! { providers })
}

pub async fn register(auth: Auth<User>, Valid(input): Valid<RegisterInput>) -> laravel::Result<Redirect> {
    let clean_handle = social::sanitize_handle(&input.handle);
    if User::first_where(User::handle.eq(&clean_handle)).await?.is_some() {
        invalid!(handle => "That @handle is already taken.");
    }

    let user = create!(User {
        name: input.name.trim(),
        handle: clean_handle,
        email: input.email.trim(),
        email_verified_at: laravel::now(),
        password: &input.password,
    })
    .await?;

    auth.login(&user).remember(true).await?;
    inertia::flash("toast", format!("Welcome to Oxidize, @{}!", user.handle))?;

    Ok(redirect!(timeline::index))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
