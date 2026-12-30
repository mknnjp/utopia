use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Currency, User};

pub async fn currencies() -> laravel::Result<Json<Value>> {
    let currencies = Currency::query().order_by(Currency::code).get().await?;

    Ok(Json(json!({ "data": currencies })))
}

pub async fn about() -> Json<Value> {
    Json(json!({
        "name": "Utopia",
        "version": "0.1.0",
        "description": "Personal finance API with partial Firefly-III compatibility",
    }))
}

pub async fn about_user(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({
        "data": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
        }
    }))
}
