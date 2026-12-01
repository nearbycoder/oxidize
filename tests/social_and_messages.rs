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
