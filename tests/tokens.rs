use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

const BOOTSTRAP_KEY: &str = "test-bootstrap-key-2026";

#[laravel::test]
async fn bootstrap_requires_a_key_header(app: Application) {
    app.post("/api/v1/bootstrap/tokens")
        .json(json!({ "label": "first" }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn bootstrap_rejects_an_invalid_key(app: Application) {
    app.post("/api/v1/bootstrap/tokens")
        .header("x-bootstrap-key", "wrong-key")
        .json(json!({ "label": "first" }))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn bootstrap_exchanges_a_key_for_a_working_token(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/api/v1/bootstrap/tokens")
        .header("x-bootstrap-key", BOOTSTRAP_KEY)
        .json(json!({ "label": "bootstrap" }))
        .await;

    response.assert_ok();

    let plain = response.json()["data"]["token"]
        .as_str()
        .expect("plain text token")
        .to_string();

    app.get("/api/v1/accounts").token(&plain).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn bootstrap_can_only_be_used_once(app: Application) {
    app.post("/api/v1/bootstrap/tokens")
        .header("x-bootstrap-key", BOOTSTRAP_KEY)
        .json(json!({ "label": "bootstrap" }))
        .await
        .assert_ok();

    app.post("/api/v1/bootstrap/tokens")
        .header("x-bootstrap-key", BOOTSTRAP_KEY)
        .json(json!({ "label": "again" }))
        .await
        .assert_status(409);
}

#[laravel::test]
async fn tokens_can_be_issued_and_revoked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/api/v1/tokens")
        .acting_as(&user)
        .json(json!({ "label": "integration" }))
        .await;

    response.assert_ok();

    let plain = response.json()["data"]["token"]
        .as_str()
        .expect("plain text token")
        .to_string();
    let id = response.json()["data"]["id"].as_i64().expect("token id");

    // The issued token authenticates API requests.
    app.get("/api/v1/accounts").token(&plain).await.assert_ok();

    // ...and stops working once revoked.
    app.delete(format!("/api/v1/tokens/{id}"))
        .acting_as(&user)
        .await
        .assert_no_content();

    app.get("/api/v1/accounts").token(&plain).await.assert_status(401);

    Ok(())
}
