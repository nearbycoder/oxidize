use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("handle").unique();
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password").nullable();
            table.remember_token();
            table.string("provider").nullable();
            table.string("provider_id").nullable();
            table.string("bio").length(500).default("");
            table.string("location").length(120).default("");
            table.string("website").length(255).default("");
            table.string("avatar_url").length(512).nullable();
            table.string("banner_url").length(512).nullable();
            table.string("verified_kind").length(24).default("none");
            table.boolean("is_protected").default(false);
            table.big_integer("pinned_post_id").nullable();
            table.big_integer("followers_count").default(0);
            table.big_integer("following_count").default(0);
            table.big_integer("posts_count").default(0);
            table.string("theme").length(24).default("lights_out");
            table.timestamps();

            table.unique(["provider", "provider_id"]);
        })
        .await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
