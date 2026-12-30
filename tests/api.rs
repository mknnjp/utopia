use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn accounts_index_returns_empty(app: Application) {
    app.get("/api/v1/accounts")
        .await
        .assert_ok()
        .assert_json(json!({
            "data": [],
            "current_page": 1,
            "per_page": 25,
        }));
}

#[laravel::test]
async fn transactions_index_returns_empty(app: Application) {
    app.get("/api/v1/transactions")
        .await
        .assert_ok()
        .assert_json(json!({
            "data": [],
            "current_page": 1,
            "per_page": 25,
        }));
}

#[laravel::test]
async fn currencies_list_returns_default_currencies(app: Application) {
    app.get("/api/v1/currencies")
        .await
        .assert_ok()
        .assert_json(json!({
            "data": [
                { "code": "JPY", "name": "Japanese Yen", "symbol": "¥", "decimal_places": 0 },
                { "code": "USD", "name": "US Dollar", "symbol": "$", "decimal_places": 2 },
                { "code": "EUR", "name": "Euro", "symbol": "€", "decimal_places": 2 },
                { "code": "GBP", "name": "British Pound", "symbol": "£", "decimal_places": 2 },
            ]
        }));
}

#[laravel::test]
async fn about_endpoint_returns_app_info(app: Application) {
    app.get("/api/v1/about")
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "Utopia",
            "version": "0.1.0",
            "description": "Personal finance API with partial Firefly-III compatibility",
        }));
}
