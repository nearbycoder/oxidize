use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("likes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["user_id", "post_id"]);
            table.index(["post_id"]);
        })
        .await?;

    tx.schema()
        .create("bookmarks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["user_id", "post_id"]);
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("follows", |table| {
            table.id();
            table.foreign_id("follower_id").references("users").cascade_on_delete();
            table.foreign_id("followed_id").references("users").cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["follower_id", "followed_id"]);
            table.index(["followed_id"]);
        })
        .await?;

    tx.schema()
        .create("blocks", |table| {
            table.id();
            table.foreign_id("blocker_id").references("users").cascade_on_delete();
            table.foreign_id("blocked_id").references("users").cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["blocker_id", "blocked_id"]);
            table.index(["blocked_id"]);
        })
        .await?;

    tx.schema()
        .create("mutes", |table| {
            table.id();
            table.foreign_id("muter_id").references("users").cascade_on_delete();
            table.foreign_id("muted_id").references("users").cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["muter_id", "muted_id"]);
        })
        .await?;

    tx.schema()
        .create("hashtags", |table| {
            table.id();
            table.string("tag").length(100).unique();
            table.big_integer("posts_count").default(0);
            table.big_integer("recent_count").default(0);
            table.timestamp("last_used_at");
            table.timestamps();

            table.index(["recent_count", "last_used_at"]);
        })
        .await?;

    tx.schema()
        .create("post_hashtags", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.foreign_id("hashtag_id").constrained().cascade_on_delete();

            table.unique(["post_id", "hashtag_id"]);
            table.index(["hashtag_id"]);
        })
        .await?;

    tx.schema()
        .create("social_accounts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("provider").length(32);
            table.string("provider_id").length(191);
            table.string("provider_nickname").length(191).nullable();
            table.string("provider_avatar").length(512).nullable();
            table.timestamps();

            table.unique(["provider", "provider_id"]);
            table.unique(["user_id", "provider"]);
        })
        .await
}
