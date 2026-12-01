use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{lists, social_graph};
use crate::models::{User, UserList, UserListMember, UserListPolicy};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreListInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[serde(default)]
    pub is_private: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddListMemberInput {
    #[validate(required, max_length(64))]
    pub handle: String,
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);

    let own_lists = match viewer_id {
        Some(vid) => {
            UserList::query()
                .filter(UserList::owner_id.eq(vid))
                .order_by(UserList::created_at.desc())
                .get()
                .await?
        }
        None => Vec::new(),
    };

    let public_lists = UserList::query()
        .filter(UserList::is_private.eq(false))
        .order_by(UserList::members_count.desc())
        .limit(20)
        .get()
        .await?;

    let (trends, suggestions) = tokio::try_join!(
        social_graph::trending_hashtags_shared(6),
        social_graph::who_to_follow_shared(viewer_id, 4),
    )?;

    Ok(inertia::render(
        "Lists/Index",
        props! {
            own_lists,
            public_lists,
            trends,
            suggestions,
        },
    ))
}

pub async fn show(auth: Auth<User>, list: UserList) -> laravel::Result<Page> {
    let viewer = auth.user().await?;
    let viewer_id = viewer.as_ref().map(|u| u.id);

    if list.is_private && viewer_id != Some(list.owner_id) {
        return Err(laravel::abort(403));
    }

    let owner = User::find_or_fail(list.owner_id).await?;
    let member_ids = UserListMember::query()
        .filter(UserListMember::user_list_id.eq(list.id))
        .pluck(UserListMember::user_id)
        .await?;

    let member_users = if member_ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(member_ids)).get().await?
    };
    let members = social_graph::hydrate_user_cards(member_users, viewer_id).await?;
    let posts = lists::list_timeline(&list, viewer_id, 40).await?;

    Ok(inertia::render(
        "Lists/Show",
        props! {
            list,
            owner,
            members,
            posts,
            is_owner => viewer_id == Some(owner.id),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreListInput>,
) -> laravel::Result<Redirect> {
    let list = lists::create_list(
        &user,
        &input.name,
        input.description.as_deref().unwrap_or(""),
        input.is_private,
    )
    .await?;
    inertia::flash("toast", format!("Created list \"{}\".", list.name))?;
    Ok(redirect!(show, &list))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, list: UserList) -> laravel::Result<Redirect> {
    user.authorize(UserListPolicy::delete, &list).await?;
    list.delete().await?;
    inertia::flash("toast", "List deleted.")?;
    Ok(redirect!(index))
}

pub async fn add_member(
    Authenticated(user): Authenticated<User>,
    list: UserList,
    Valid(input): Valid<AddListMemberInput>,
) -> laravel::Result<Redirect> {
    user.authorize(UserListPolicy::update, &list).await?;
    let handle = input.handle.trim().trim_start_matches('@').to_lowercase();
    let Some(target) = User::first_where(User::handle.eq(&handle)).await? else {
        inertia::flash("toast", format!("User @{handle} not found."))?;
        return Ok(Redirect::back());
    };

    let added = lists::add_member(&user, list, target.id).await?;
    inertia::flash(
        "toast",
        if added {
            format!("Added @{} to list.", target.handle)
        } else {
            format!("@{} is already in this list.", target.handle)
        },
    )?;
    Ok(Redirect::back())
}

pub async fn remove_member(
    Authenticated(user): Authenticated<User>,
    list: UserList,
    target: User,
) -> laravel::Result<Redirect> {
    user.authorize(UserListPolicy::update, &list).await?;
    lists::remove_member(&user, list, target.id).await?;
    inertia::flash("toast", format!("Removed @{} from list.", target.handle))?;
    Ok(Redirect::back())
}
