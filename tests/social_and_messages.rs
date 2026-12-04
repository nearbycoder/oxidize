use app::actions::messages;
use app::models::{Conversation, Post, User, UserList};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_follow_search_curate_lists_and_send_direct_messages(app: Application) -> laravel::Result<()> {
    let alice = create!(User::factory() {
        name: "Alice Builder",
        handle: "alice_builder",
    })
    .await?;
    let bob = create!(User::factory() {
        name: "Bob Rustacean",
        handle: "bob_rust",
    })
    .await?;
    let charlie = User::factory().create().await?;

    app.post(format!("/users/{}/follow", bob.id))
        .acting_as(&alice)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "following": true }));

    let bob_fresh = User::find_or_fail(bob.id).await?;
    assert_eq!(bob_fresh.followers_count, 1);

    app.assert_database_has(
        "app_notifications",
        json!({
            "user_id": bob.id,
            "actor_id": alice.id,
            "kind": "follow",
        }),
    )
    .await;

    let _post = create!(Post::factory() {
        user: &bob,
        body: "Oxidize microblogging search engine test #OxidizeRocks",
    })
    .await?;

    app.get("/explore?q=microblogging")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Explore")
        .has("posts");

    app.post("/lists")
        .acting_as(&alice)
        .form([("name", "Core Devs"), ("description", "Favorite Rust builders")])
        .await
        .assert_redirect();

    let list = UserList::first_where(UserList::owner_id.eq(alice.id)).await?.unwrap();

    app.post(format!("/lists/{}/members", list.id))
        .acting_as(&alice)
        .form([("handle", "@bob_rust")])
        .await
        .assert_redirect();

    let list = UserList::find_or_fail(list.id).await?;
    assert_eq!(list.members_count, 1);

    let conv = messages::find_or_create_conversation(alice.id, bob.id).await?;

    app.post(format!("/messages/{}", conv.id))
        .acting_as(&alice)
        .form([("body", "Hey Bob, Oxidize DMs are live!")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "direct_messages",
        json!({
            "conversation_id": conv.id,
            "sender_id": alice.id,
            "body": "Hey Bob, Oxidize DMs are live!",
        }),
    )
    .await;

    let _ = Conversation::find_or_fail(conv.id).await?;
    app.get(format!("/messages/{}", conv.id))
        .acting_as(&charlie)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn dm_quick_search_lists_following_followers_and_allows_random_handles(app: Application) -> laravel::Result<()> {
    let viewer = create!(User::factory() {
        name: "Viewer User",
        handle: "viewer_dm",
    })
    .await?;
    let mutual = create!(User::factory() {
        name: "Maya Mutual",
        handle: "maya_mutual",
    })
    .await?;
    let following_only = create!(User::factory() {
        name: "Finn Following",
        handle: "finn_follow",
    })
    .await?;
    let follower_only = create!(User::factory() {
        name: "Faye Follower",
        handle: "faye_fan",
    })
    .await?;
    let random_user = create!(User::factory() {
        name: "Rory Random",
        handle: "rory_random",
    })
    .await?;
    let blocked_user = create!(User::factory() {
        name: "Bram Blocked",
        handle: "bram_blocked",
    })
    .await?;

    // Set up mutual, following-only, follower-only, and blocked relationships.
    app.post(format!("/users/{}/follow", mutual.id))
        .acting_as(&viewer)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/users/{}/follow", viewer.id))
        .acting_as(&mutual)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/users/{}/follow", following_only.id))
        .acting_as(&viewer)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/users/{}/follow", viewer.id))
        .acting_as(&follower_only)
        .json(json!({}))
        .await
        .assert_ok();
    app.post(format!("/users/{}/block", blocked_user.id))
        .acting_as(&viewer)
        .json(json!({}))
        .await
        .assert_redirect();

    // Inbox includes preloaded contacts sorted mutual -> following -> follower, excluding blocked & random.
    app.get("/messages")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Messages/Index")
        .equals("is_thread_view", false)
        .has_count("contacts", 3)
        .equals("contacts.0.handle", "maya_mutual")
        .equals("contacts.0.relation", "mutual")
        .equals("contacts.1.handle", "finn_follow")
        .equals("contacts.1.relation", "following")
        .equals("contacts.2.handle", "faye_fan")
        .equals("contacts.2.relation", "follower");

    // Quick-search finds following users by handle or name.
    app.get("/messages/recipients?q=@finn")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_json_path("recipients.0.handle", "finn_follow")
        .assert_json_path("recipients.0.relation", "following");

    // Quick-search also surfaces random non-followed users for random messaging.
    app.get("/messages/recipients?q=rory")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_json_path("recipients.0.handle", "rory_random")
        .assert_json_path("recipients.0.relation", "other");

    // Blocked users are never returned in quick-search.
    app.get("/messages/recipients?q=bram")
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_json(json!({ "recipients": [] }));

    // Starting a direct message works with a random non-followed @handle and opens thread view.
    app.post("/messages/start")
        .acting_as(&viewer)
        .form([("handle", "@rory_random")])
        .await
        .assert_redirect();

    let (one, two) = if viewer.id < random_user.id {
        (viewer.id, random_user.id)
    } else {
        (random_user.id, viewer.id)
    };
    let conv = Conversation::first_where(Conversation::user_one_id.eq(one) & Conversation::user_two_id.eq(two))
        .await?
        .expect("conversation with random user should exist");

    app.get(format!("/messages/{}", conv.id))
        .acting_as(&viewer)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Messages/Index")
        .equals("is_thread_view", true)
        .equals("active_conversation_id", conv.id);

    Ok(())
}

#[laravel::test]
async fn public_pages_leave_out_sign_in_details(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() {
        handle: "list_owner",
        email: "owner@example.com",
    })
    .await?;
    let list = create!(UserList {
        owner_id: owner.id,
        name: "Public list",
    })
    .await?;

    for url in [
        "/@list_owner".to_owned(),
        "/@list_owner/followers".to_owned(),
        format!("/lists/{}", list.id),
    ] {
        app.get(url).await.assert_ok().assert_dont_see("owner@example.com");
    }

    Ok(())
}
