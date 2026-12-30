use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.big_integer("user_id");
            table.string("name");
            table.string("token").unique();
            table.text("abilities").default("*");
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();

            table.index("user_id");
            table.index("token");
        })
        .await
}
