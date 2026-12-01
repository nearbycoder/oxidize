use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{LimitUploads, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    auth, bookmarks, explore, lists, mcp, media, messages, notifications, post_interactions, posts, profiles,
    relationships, scheduled_posts, settings, social, timeline,
};

pub fn routes(route: &mut Router) {
    route.get("/", timeline::index);
    route.redirect("/home", "/");
    route.get("/explore", explore::index);
    route.redirect("/search", "/explore");
    route.get("/hashtag/{tag}", explore::hashtag);
    route.get("/posts/{post}", posts::show);
    route.get("/gifs/search", media::search_gifs);
    route.get("/lists", lists::index);
    route.get("/lists/{user_list}", lists::show);
    route.get("/@{handle}", profiles::show);
    route.get("/@{handle}/{kind}", profiles::connections);
    route.get("/u/{handle}", async |Params(handle): Params<String>| {
        Redirect::to(format!("/@{handle}"))
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    // Social login redirect & callback support both guests (login/signup) and signed-in users (account linking).
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);

        route
            .post("/posts", posts::store)
            .middleware(Throttle::per_minute(40).bucket("posts"));
        route.patch("/posts/{post}", posts::update_post);
        route.delete("/posts/{post}", posts::destroy);

        route.post("/posts/{post}/like", post_interactions::toggle_like);
        route.post("/posts/{post}/repost", post_interactions::toggle_repost);
        route.post("/posts/{post}/bookmark", post_interactions::toggle_bookmark);
        route.post("/posts/{post}/pin", post_interactions::toggle_pin);
        route.post("/polls/{poll}/vote", post_interactions::vote_poll);

        route
            .post("/media", media::store)
            .middleware(LimitUploads::megabytes(20))
            .middleware(Throttle::per_minute(30).bucket("media"));

        route.post("/users/{user}/follow", relationships::toggle_follow);
        route.post("/users/{user}/block", relationships::toggle_block);
        route.post("/users/{user}/mute", relationships::toggle_mute);

        route
            .post("/profile", profiles::update_profile)
            .middleware(LimitUploads::megabytes(20));

        route.get("/bookmarks", bookmarks::index);

        route.get("/notifications", notifications::index);
        route.post("/notifications/read", notifications::mark_read);

        route.get("/messages", messages::index);
        route.get("/messages/recipients", messages::search_recipients);
        route.post("/messages/start", messages::start);
        route.get("/messages/{conversation}", messages::show);
        route
            .post("/messages/{conversation}", messages::store)
            .middleware(LimitUploads::megabytes(15))
            .middleware(Throttle::per_minute(60).bucket("messages"));

        route.post("/lists", lists::store);
        route.delete("/lists/{user_list}", lists::destroy);
        route.post("/lists/{user_list}/members", lists::add_member);
        route.delete("/lists/{user_list}/members/{user}", lists::remove_member);

        route.get("/scheduled", scheduled_posts::index);
        route.post("/scheduled/{post}/publish", scheduled_posts::publish_now);
        route.delete("/scheduled/{post}", scheduled_posts::destroy);

        route.get("/settings", settings::index);
        route.post("/settings/theme", settings::update_theme);
        route.post("/settings/password", settings::update_password);
        route.post("/settings/tokens", settings::store_token);
        route.delete("/settings/tokens/{token}", settings::destroy_token);
        route.delete("/settings/social/{provider}", social::unlink);
        route.post("/settings/mcp/invoke", mcp::invoke_from_session);
    });

    route.fallback(async || laravel::abort(404));
}
