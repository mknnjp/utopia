use app::models::{Account, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn accounts_index_returns_an_empty_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/v1/accounts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 0)
        .assert_json_path("current_page", 1)
        .assert_json_path("per_page", 25)
        .assert_json_path("total", 0);

    Ok(())
}

#[laravel::test]
async fn accounts_index_paginates(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Account::factory().for_(Account::user, &user).count(30).create().await?;

    app.get("/api/v1/accounts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 25)
        .assert_json_path("current_page", 1)
        .assert_json_path("total", 30);

    Ok(())
}

#[laravel::test]
async fn accounts_index_filters_by_type(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Account::factory().for_(Account::user, &user).count(2).create().await?;
    create!(Account::factory() {
        user: &user,
        account_type: "expense".to_string(),
        name: "Groceries".to_string(),
    })
    .await?;

    app.get("/api/v1/accounts?account_type=expense")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.name", "Groceries");

    Ok(())
}

#[laravel::test]
async fn an_account_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/accounts")
        .acting_as(&user)
        .json(json!({
            "name": "Main account",
            "account_type": "asset",
            "currency_code": "JPY",
            "opening_balance": "1000.00",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Main account");

    app.assert_database_has(
        "accounts",
        json!({
            "name": "Main account",
            "account_type": "asset",
            "currency_code": "JPY",
            "user_id": user.id,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn account_creation_requires_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/accounts")
        .acting_as(&user)
        .json(json!({ "type": "asset", "currency_code": "JPY" }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn account_creation_requires_a_known_currency(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/accounts")
        .acting_as(&user)
        .json(json!({
            "name": "Bad currency",
            "type": "asset",
            "currency_code": "XXX",
        }))
        .await
        .assert_status(422);

    Ok(())
}

#[laravel::test]
async fn accounts_of_other_users_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let account = Account::factory().for_(Account::user, &stranger).create().await?;

    app.get(format!("/api/v1/accounts/{}", account.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_account_can_be_updated_and_fields_can_be_cleared(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = Account::factory().for_(Account::user, &user).create().await?;

    app.put(format!("/api/v1/accounts/{}", account.id))
        .acting_as(&user)
        .json(json!({
            "name": "Renamed",
            "notes": "some notes",
            "account_role": "defaultAsset",
        }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Renamed");

    app.assert_database_has(
        "accounts",
        json!({
            "id": account.id,
            "name": "Renamed",
            "notes": "some notes",
            "account_role": "defaultAsset",
        }),
    )
    .await;

    // A JSON null clears a nullable field.
    app.put(format!("/api/v1/accounts/{}", account.id))
        .acting_as(&user)
        .json(json!({ "notes": null, "account_role": null }))
        .await
        .assert_ok();

    app.assert_database_has(
        "accounts",
        json!({
            "id": account.id,
            "notes": null,
            "account_role": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_account_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = Account::factory().for_(Account::user, &user).create().await?;

    app.delete(format!("/api/v1/accounts/{}", account.id))
        .acting_as(&user)
        .await
        .assert_no_content();

    app.get(format!("/api/v1/accounts/{}", account.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn account_transactions_list_only_that_accounts_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let wallet = Account::factory().for_(Account::user, &user).create().await?;
    let grocery = Account::factory().for_(Account::user, &user).create().await?;
    let other = Account::factory().for_(Account::user, &user).create().await?;

    create!(Transaction::factory() {
        user: &user,
        source_id: Some(wallet.id),
        description: "from wallet".to_string(),
    })
    .await?;
    create!(Transaction::factory() {
        user: &user,
        destination_id: Some(grocery.id),
        description: "to grocery".to_string(),
    })
    .await?;
    create!(Transaction::factory() {
        user: &user,
        source_id: Some(other.id),
        description: "unrelated".to_string(),
    })
    .await?;

    app.get(format!("/api/v1/accounts/{}/transactions", wallet.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.description", "from wallet");

    app.get(format!("/api/v1/accounts/{}/transactions", grocery.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.description", "to grocery");

    Ok(())
}
