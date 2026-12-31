use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn root_returns_api_info(app: Application) {
    app.get("/").await.assert_ok().assert_json(json!({
        "name": "Utopia",
        "version": "0.1.0",
        "description": "Personal finance API with partial Firefly-III compatibility",
    }));
}
