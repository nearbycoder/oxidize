use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{LimitBody, LimitUploads};
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::support::social::Discord;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.social().extend("discord", |_| Discord);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .routes(|route| {
                    route.get("/gifs/{name}", crate::http::handlers::media::serve_gif);
                    route.get("/og/default.png", crate::http::handlers::og::default_card);
                    route.get("/og/posts/{post}/card.png", crate::http::handlers::og::post_card);
                    route.get("/og/users/{handle}/card.png", crate::http::handlers::og::profile_card);
                    route.get("/og/hashtags/{tag}/card.png", crate::http::handlers::og::hashtag_card);
                    route.get("/og/lists/{user_list}/card.png", crate::http::handlers::og::list_card);
                })
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .trust_proxies(["*"])
                .append(LimitBody::megabytes(16))
                .append(LimitUploads::megabytes(32));

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
