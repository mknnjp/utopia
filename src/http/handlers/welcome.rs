use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn show() -> Json<Value> {
    Json(json!({
        "name": "Utopia",
        "version": "0.1.0",
        "description": "Personal finance API with partial Firefly-III compatibility",
    }))
}
