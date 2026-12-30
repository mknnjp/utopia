use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transaction_journals", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.string("group_id");
            table.string("transaction_type");
            table.text("description");
            table.decimal("amount", 20, 8);
            table.string("currency_code");
            table.timestamp("date");
            table
                .foreign_id("source_id")
                .nullable()
                .references("accounts")
                .null_on_delete();
            table
                .foreign_id("destination_id")
                .nullable()
                .references("accounts")
                .null_on_delete();
            table.string("category_name").nullable();
            table.text("notes").nullable();
            table.boolean("reconciled").default(false);
            table.timestamps();

            table.index("date");
            table.index("source_id");
            table.index("destination_id");
            table.index("group_id");
        })
        .await
}
