use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transaction_journals", |table| {
            table.id();
            table.big_integer("user_id");
            table.string("group_id");
            table.string("transaction_type");
            table.text("description");
            table.decimal("amount", 20, 8);
            table.string("currency_code");
            table.timestamp("date");
            table.big_integer("source_id").nullable();
            table.big_integer("destination_id").nullable();
            table.string("category_name").nullable();
            table.text("notes").nullable();
            table.boolean("reconciled").default(false);
            table.timestamps();

            table.index("user_id");
            table.index("date");
            table.index("source_id");
            table.index("destination_id");
            table.index("group_id");
        })
        .await
}
