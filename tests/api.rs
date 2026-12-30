use app::models::User;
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
async fn protected_api_routes_require_authentication(app: Application) {
    app.get("/api/v1/accounts").await.assert_status(401);
    app.get("/api/v1/transactions").await.assert_status(401);
    app.get("/api/v1/currencies").await.assert_status(401);
    app.get("/api/v1/about").await.assert_status(401);
}

#[laravel::test]
async fn about_endpoint_returns_app_info(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/v1/about")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "Utopia",
            "version": "0.1.0",
            "description": "Personal finance API with partial Firefly-III compatibility",
        }));

    Ok(())
}

#[laravel::test]
async fn about_user_returns_the_authenticated_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/v1/about/user")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "data": {
                "id": user.id,
                "name": user.name,
                "email": user.email,
            }
        }));

    Ok(())
}

#[laravel::test]
async fn currencies_list_returns_seeded_currencies(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.get("/api/v1/currencies").acting_as(&user).await;
    response.assert_ok().assert_json_matches(|json| {
        json.has_count("data", 4).each("data", |currency| {
            currency
                .has("id")
                .has("code")
                .has("name")
                .has("symbol")
                .has("decimal_places")
                .etc()
        })
    });

    Ok(())
}
