use app::models::{Account, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_transaction_can_be_created_with_source_and_destination(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wallet = Account::factory().for_(Account::user, &user).create().await?;
    let savings = Account::factory().for_(Account::user, &user).create().await?;

    app.post("/api/v1/transactions")
        .acting_as(&user)
        .json(json!({
            "group_id": "group-1",
            "transaction_type": "transfer",
            "description": "Monthly saving",
            "amount": "5000",
            "currency_code": "JPY",
            "date": "2026-12-01T09:00:00Z",
            "source_id": wallet.id,
            "destination_id": savings.id,
            "notes": "first",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.source_id", wallet.id)
        .assert_json_path("data.destination_id", savings.id);

    app.assert_database_has(
        "transaction_journals",
        json!({
            "description": "Monthly saving",
            "source_id": wallet.id,
            "destination_id": savings.id,
            "user_id": user.id,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_transaction_cannot_reference_another_users_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let theirs = Account::factory().for_(Account::user, &stranger).create().await?;

    app.post("/api/v1/transactions")
        .acting_as(&user)
        .json(json!({
            "group_id": "group-1",
            "transaction_type": "withdrawal",
            "description": "Sneaky",
            "amount": "100",
            "currency_code": "JPY",
            "source_id": theirs.id,
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn a_transaction_requires_a_known_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/transactions")
        .acting_as(&user)
        .json(json!({
            "group_id": "group-1",
            "transaction_type": "shenanigans",
            "description": "Bad type",
            "amount": "100",
            "currency_code": "JPY",
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn an_amount_must_be_a_valid_decimal(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/transactions")
        .acting_as(&user)
        .json(json!({
            "group_id": "group-1",
            "transaction_type": "deposit",
            "description": "Bad amount",
            "amount": "not-a-number",
            "currency_code": "JPY",
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn a_transaction_can_be_marked_reconciled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let transaction = Transaction::factory().for_(Transaction::user, &user).create().await?;

    app.put(format!("/api/v1/transactions/{}", transaction.id))
        .acting_as(&user)
        .json(json!({ "reconciled": true }))
        .await
        .assert_ok()
        .assert_json_path("data.reconciled", true);

    Ok(())
}

#[laravel::test]
async fn transactions_can_be_filtered_by_source_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wallet = Account::factory().for_(Account::user, &user).create().await?;

    create!(Transaction::factory() {
        user: &user,
        source_id: Some(wallet.id),
    })
    .await?;
    create!(Transaction::factory() { user: &user }).await?;

    app.get(format!("/api/v1/transactions?source_id={}", wallet.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.source_id", wallet.id);

    Ok(())
}
