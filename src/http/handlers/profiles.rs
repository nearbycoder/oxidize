use std::sync::Arc;

use laravel::auth::Auth;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::{feeds, social_graph};
use crate::models::{Follow, User};
use crate::support::hot_cache::{self, CachedProfilePage, Shared};
use crate::support::media;

#[laravel::query]
pub struct ProfileQuery {
    #[default = "posts".to_string()]
    pub tab: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(required, max_length(80))]
    pub name: String,
    #[validate(max_length(500))]
    pub bio: Option<String>,
    #[validate(max_length(120))]
    pub location: Option<String>,
    #[validate(max_length(255))]
    pub website: Option<String>,
    #[serde(default)]
    pub is_protected: bool,
    #[validate(image, max_kilobytes(15360))]
    pub avatar: Option<UploadedFile>,
    #[validate(image, max_kilobytes(15360))]
    pub banner: Option<UploadedFile>,
}

pub async fn show(
    auth: Auth<User>,
    Params(raw_handle): Params<String>,
    Query(query): Query<ProfileQuery>,
) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);
    let handle = raw_handle.trim_start_matches('@').to_lowercase();

    let tab = match query.tab.as_str() {
        "replies" | "media" | "likes" => query.tab.clone(),
        _ => "posts".to_owned(),
    };

    let cache_key = (handle.clone(), tab.clone(), viewer_id);
    let cached = if let Some(hit) = hot_cache::get_profile(&cache_key) {
        hit
    } else {
        let profile_user = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;

        let blocked = match viewer_id {
            Some(vid) if vid != profile_user.id => social_graph::is_blocked_either_way(vid, profile_user.id).await?,
            _ => false,
        };

        let (posts, card, analytics) = tokio::try_join!(
            async {
                if blocked {
                    Ok(Vec::new())
                } else {
                    feeds::profile_posts(&profile_user, &tab, viewer_id, 30).await
                }
            },
            async {
                social_graph::hydrate_user_cards(vec![profile_user.clone()], viewer_id)
                    .await?
                    .into_iter()
                    .next()
                    .or_abort(404)
            },
            async {
                if viewer_id == Some(profile_user.id) {
                    Ok(Some(feeds::user_analytics(&profile_user).await?))
                } else {
                    Ok(None)
                }
            },
        )?;

        hot_cache::put_profile(
            cache_key,
            CachedProfilePage {
                profile: Shared(Arc::new(profile_user)),
                relationship: Shared(Arc::new(card)),
                posts: Shared(Arc::new(posts)),
                analytics: analytics.map(|a| Shared(Arc::new(a))),
                blocked,
            },
        )
    };

    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(6),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    Ok(inertia::render(
        "Profile/Show",
        props! {
            profile => cached.profile.clone(),
            relationship => cached.relationship.clone(),
            tab,
            posts => cached.posts.clone(),
            blocked => cached.blocked,
            analytics => cached.analytics.clone(),
            trends,
            suggestions,
        },
    ))
}

pub async fn connections(
    auth: Auth<User>,
    Params((raw_handle, kind)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);
    let handle = raw_handle.trim_start_matches('@').to_lowercase();

    let profile_user = User::first_where(User::handle.eq(&handle)).await?.or_abort(404)?;

    let ids = if kind == "following" {
        Follow::query()
            .filter(Follow::follower_id.eq(profile_user.id))
            .order_by(Follow::created_at.desc())
            .pluck(Follow::followed_id)
            .await?
    } else {
        Follow::query()
            .filter(Follow::followed_id.eq(profile_user.id))
            .order_by(Follow::created_at.desc())
            .pluck(Follow::follower_id)
            .await?
    };

    let users = if ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(ids)).get().await?
    };
    let cards = social_graph::hydrate_user_cards(users, viewer_id).await?;

    Ok(inertia::render(
        "Profile/Connections",
        props! {
            profile => profile_user,
            kind => if kind == "following" { "following" } else { "followers" },
            users => cards,
        },
    ))
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfileInput>,
) -> laravel::Result<Redirect> {
    let mut avatar_url = user.avatar_url.clone();
    let mut banner_url = user.banner_url.clone();

    if let Some(avatar) = input.avatar {
        let uploaded = media::store_uploaded_media(user.id, avatar, String::new(), "avatars").await?;
        avatar_url = Some(uploaded.url);
    }

    if let Some(banner) = input.banner {
        let uploaded = media::store_uploaded_media(user.id, banner, String::new(), "banners").await?;
        banner_url = Some(uploaded.url);
    }

    let bio = input.bio.as_deref().unwrap_or("").trim();
    let location = input.location.as_deref().unwrap_or("").trim();
    let website = input.website.as_deref().unwrap_or("").trim();

    update!(user {
        name: input.name.trim(),
        bio,
        location,
        website,
        is_protected: input.is_protected,
        avatar_url,
        banner_url,
    })
    .await?;

    hot_cache::bump_feed_epoch();
    hot_cache::bump_auth_epoch();

    inertia::flash("toast", "Profile updated!")?;
    Ok(Redirect::back())
}
