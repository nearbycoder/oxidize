use laravel::model::{create, update};

use crate::actions::posts::{self, PostView};
use crate::models::{Post, PostStatus, User, UserList, UserListMember};

pub async fn create_list(owner: &User, name: &str, description: &str, is_private: bool) -> laravel::Result<UserList> {
    create!(UserList {
        owner_id: owner.id,
        name: name.trim(),
        description: description.trim(),
        is_private,
    })
    .await
}

pub async fn add_member(owner: &User, mut list: UserList, member_user_id: i64) -> laravel::Result<bool> {
    if list.owner_id != owner.id {
        return Err(laravel::abort(403));
    }

    let _ = User::find_or_fail(member_user_id).await?;

    let exists = UserListMember::first_where(
        UserListMember::user_list_id.eq(list.id) & UserListMember::user_id.eq(member_user_id),
    )
    .await?
    .is_some();

    if exists {
        return Ok(false);
    }

    create!(UserListMember {
        user_list_id: list.id,
        user_id: member_user_id,
        created_at: laravel::now(),
    })
    .await?;

    update!(list { members_count += 1 }).await?;
    Ok(true)
}

pub async fn remove_member(owner: &User, mut list: UserList, member_user_id: i64) -> laravel::Result<bool> {
    if list.owner_id != owner.id {
        return Err(laravel::abort(403));
    }

    let Some(existing) = UserListMember::first_where(
        UserListMember::user_list_id.eq(list.id) & UserListMember::user_id.eq(member_user_id),
    )
    .await?
    else {
        return Ok(false);
    };

    existing.delete().await?;
    let next = (list.members_count - 1).max(0);
    update!(list { members_count: next }).await?;
    Ok(true)
}

pub async fn list_timeline(list: &UserList, viewer_id: Option<i64>, limit: u64) -> laravel::Result<Vec<PostView>> {
    if list.is_private && viewer_id != Some(list.owner_id) {
        return Err(laravel::abort(403));
    }

    let member_ids = UserListMember::query()
        .filter(UserListMember::user_list_id.eq(list.id))
        .pluck(UserListMember::user_id)
        .await?;

    if member_ids.is_empty() {
        return Ok(Vec::new());
    }

    let raw = Post::query()
        .filter(Post::user_id.is_in(member_ids) & Post::status.eq(PostStatus::Published))
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .limit(limit)
        .get()
        .await?;

    posts::hydrate_posts(raw, viewer_id).await
}
