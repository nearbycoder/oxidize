use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_lists", |table| {
            table.id();
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.string("name").length(100);
            table.string("description").length(255).default("");
            table.boolean("is_private").default(false);
            table.string("banner_url").length(512).nullable();
            table.big_integer("members_count").default(0);
            table.timestamps();

            table.index(["owner_id"]);
        })
        .await?;

    tx.schema()
        .create("user_list_members", |table| {
            table.id();
            table.foreign_id("user_list_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["user_list_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("app_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("actor_id").nullable().references("users").null_on_delete();
            table.string("kind").length(32);
            table.foreign_id("post_id").nullable().constrained().cascade_on_delete();
            table.string("message").length(255).default("");
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");

            table.index(["user_id", "read_at", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("conversations", |table| {
            table.id();
            table.foreign_id("user_one_id").references("users").cascade_on_delete();
            table.foreign_id("user_two_id").references("users").cascade_on_delete();
            table.timestamp("last_message_at").nullable();
            table.timestamps();

            table.unique(["user_one_id", "user_two_id"]);
        })
        .await?;

    tx.schema()
        .create("direct_messages", |table| {
            table.id();
            table.foreign_id("conversation_id").constrained().cascade_on_delete();
            table.foreign_id("sender_id").references("users").cascade_on_delete();
            table.text("body");
            table.string("media_url").length(512).nullable();
            table.string("media_kind").length(16).nullable();
            table.timestamp("read_at").nullable();
            table.timestamp("created_at");

            table.index(["conversation_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.string("token_hash").length(64).unique();
            table.string("token_prefix").length(24);
            table.string("abilities").length(255).default("*");
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}
