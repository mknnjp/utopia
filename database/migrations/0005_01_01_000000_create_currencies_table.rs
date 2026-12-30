use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("currencies", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("symbol");
            table.integer("decimal_places");
            table.timestamps();
        })
        .await
}
