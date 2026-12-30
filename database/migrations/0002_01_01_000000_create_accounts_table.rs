use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("accounts", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.string("account_type");
            table.string("name");
            table.decimal("current_balance", 20, 8);
            table.string("currency_code");
            table.boolean("active").default(true);
            table.decimal("initial_balance", 20, 8).default("0");
            table.timestamp("initial_balance_date").nullable();
            table.decimal("virtual_balance", 20, 8).default("0");
            table.text("notes").nullable();
            table.boolean("include_net_worth").default(true);
            table.integer("order").nullable();
            table.string("account_role").nullable();
            table.string("iban").nullable();
            table.string("bic").nullable();
            table.string("account_number").nullable();
            table.string("liability_type").nullable();
            table.string("liability_direction").nullable();
            table.string("interest").nullable();
            table.string("interest_period").nullable();
            table.string("cc_type").nullable();
            table.string("cc_monthly_payment_date").nullable();
            table.timestamp("opening_balance_date").nullable();
            table.timestamp("deleted_at").nullable();
            table.timestamps();

            table.index("account_type");
            table.index("currency_code");
        })
        .await
}
