use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::posts::AuthorSummary;
use crate::actions::social_graph;
use crate::models::{AppNotification, NotificationKind, Post, User};

#[laravel::query]
pub struct NotificationsQuery {
    #[default = "all".to_string()]
    pub tab: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct NotificationView {
    pub id: i64,
    pub kind: NotificationKind,
    pub message: String,
    pub post_id: Option<i64>,
    pub post_excerpt: Option<String>,
    pub actor: Option<AuthorSummary>,
    pub read_at: Option<laravel::time::Timestamp>,
    pub created_at: laravel::time::Timestamp,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<NotificationsQuery>,
) -> laravel::Result<Page> {
    let tab = if query.tab == "mentions" {
        "mentions".to_owned()
    } else {
        "all".to_owned()
    };

    let mut q = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .order_by(AppNotification::created_at.desc())
        .limit(60);

    if tab == "mentions" {
        q = q.filter(
            AppNotification::kind.eq(NotificationKind::Mention) | AppNotification::kind.eq(NotificationKind::Reply),
        );
    }

    let rows = q.get().await?;
    let actor_ids: Vec<i64> = rows.iter().filter_map(|n| n.actor_id).collect();
    let post_ids: Vec<i64> = rows.iter().filter_map(|n| n.post_id).collect();

    let actors: HashMap<i64, User> = if actor_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(actor_ids))
            .get()
            .await?
            .into_iter()
            .map(|u| (u.id, u))
            .collect()
    };

    let posts_map: HashMap<i64, Post> = if post_ids.is_empty() {
        HashMap::new()
    } else {
        Post::query()
            .filter(Post::id.is_in(post_ids))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect()
    };

    let notifications: Vec<NotificationView> = rows
        .into_iter()
        .map(|n| NotificationView {
            id: n.id,
            kind: n.kind,
            message: n.message,
            post_id: n.post_id,
            post_excerpt: n
                .post_id
                .and_then(|pid| posts_map.get(&pid))
                .map(|p| p.body.chars().take(140).collect()),
            actor: n.actor_id.and_then(|aid| actors.get(&aid)).map(AuthorSummary::from),
            read_at: n.read_at,
            created_at: n.created_at,
        })
        .collect();

    let viewer_id = user.id;
    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(6),
        social_graph::who_to_follow_shared(Some(viewer_id), 4),
    )?;

    Ok(inertia::render(
        "Notifications",
        props! {
            tab,
            notifications,
            trends,
            suggestions,
        },
    ))
}

pub async fn mark_read(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let unread =
        AppNotification::query().filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null());
    update!(unread {
        read_at: laravel::now()
    })
    .await?;
    inertia::flash("toast", "All notifications marked as read.")?;
    Ok(Redirect::back())
}
