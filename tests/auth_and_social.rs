use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register_and_log_in_by_handle_or_email(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Ferris Dev"),
            ("handle", "FerrisDev"),
            ("email", "ferris@example.com"),
            ("password", "secret1234"),
            ("password_confirmation", "secret1234"),
        ])
        .await;

    response.assert_redirect_to("/").assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "handle": "ferrisdev",
            "email": "ferris@example.com",
        }),
    )
    .await;

    let login = app
        .post("/login")
        .form([("identifier", "@ferrisdev"), ("password", "secret1234")])
        .await;

    login.assert_redirect_to("/").assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn users_can_sign_in_with_google_and_custom_discord_provider(app: Application) -> laravel::Result<()> {
    let social = social::fake()
        .with(
            Provider::GOOGLE,
            social::User::fake("google-42")
                .name("Ada Lovelace")
                .verified_email("ada@example.com"),
        )
        .with(
            "discord",
            social::User::fake("discord-99")
                .name("Discord Coder")
                .verified_email("coder@example.com"),
        );

    app.get("/auth/google/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "email": "ada@example.com",
            "provider_id": "google-42",
        }),
    )
    .await;

    app.get("/auth/discord/redirect").await.assert_redirect();
    app.get("/auth/discord/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "handle": "discord_coder",
            "email": "coder@example.com",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn cancelled_social_login_redirects_gracefully_to_login(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(Provider::GITHUB);

    app.get("/auth/github/callback").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn social_login_links_existing_verified_email_account(app: Application) -> laravel::Result<()> {
    let existing = create!(User::factory() {
        handle: "taylor_existing",
        email: "taylor@example.com",
    })
    .await?;

    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("gh-777")
            .name("Taylor")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&existing);

    app.assert_database_has(
        "social_accounts",
        json!({
            "user_id": existing.id,
            "provider": "github",
            "provider_id": "gh-777",
        }),
    )
    .await;

    Ok(())
}
