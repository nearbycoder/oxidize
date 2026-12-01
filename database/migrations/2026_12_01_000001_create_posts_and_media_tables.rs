use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.foreign_id("reply_to_id").nullable().references("posts").null_on_delete();
            table.foreign_id("thread_root_id").nullable().references("posts").null_on_delete();
            table.foreign_id("repost_of_id").nullable().references("posts").cascade_on_delete();
            table.foreign_id("quote_of_id").nullable().references("posts").null_on_delete();
            table.string("reply_policy").length(24).default("everyone");
            table.boolean("is_sensitive").default(false);
            table.string("status").length(24).default("published");
            table.timestamp("scheduled_at").nullable();
            table.timestamp("published_at").nullable();
            table.timestamp("edited_at").nullable();
            table.big_integer("likes_count").default(0);
            table.big_integer("reposts_count").default(0);
            table.big_integer("replies_count").default(0);
            table.big_integer("quotes_count").default(0);
            table.big_integer("bookmarks_count").default(0);
            table.big_integer("views_count").default(0);
            table.text("link_preview_json").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
            table.index(["user_id", "published_at"]);
            table.index(["reply_to_id"]);
            table.index(["thread_root_id"]);
            table.index(["repost_of_id"]);
            table.index(["quote_of_id"]);
        })
        .await?;

    tx.schema()
        .create("media_attachments", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").nullable().constrained().cascade_on_delete();
            table.big_integer("direct_message_id").nullable().index();
            table.string("disk").length(32).default("public");
            table.string("path").length(512);
            table.string("url").length(512);
            table.string("kind").length(16).default("image");
            table.string("mime_type").length(100);
            table.big_integer("size_bytes").default(0);
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.string("alt_text").length(1000).default("");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["post_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("polls", |table| {
            table.id();
            table.foreign_id("post_id").unique().constrained().cascade_on_delete();
            table.timestamp("expires_at");
            table.big_integer("total_votes").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("poll_options", |table| {
            table.id();
            table.foreign_id("poll_id").constrained().cascade_on_delete();
            table.string("label").length(80);
            table.integer("position").default(0);
            table.big_integer("votes_count").default(0);

            table.index(["poll_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("poll_votes", |table| {
            table.id();
            table.foreign_id("poll_id").constrained().cascade_on_delete();
            table.foreign_id("poll_option_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamp("created_at");

            table.unique(["poll_id", "user_id"]);
        })
        .await
}
