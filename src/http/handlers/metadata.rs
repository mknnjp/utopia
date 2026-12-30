use axum::http::StatusCode;
use axum::response::Json;
use serde_json::json;

pub async fn list_currencies() -> Json<serde_json::Value> {
    Json(json!({
        "data": [
            {
                "code": "JPY",
                "name": "Japanese Yen",
                "symbol": "¥",
                "decimal_places": 0,
            },
            {
                "code": "USD",
                "name": "US Dollar",
                "symbol": "$",
                "decimal_places": 2,
            },
            {
                "code": "EUR",
                "name": "Euro",
                "symbol": "€",
                "decimal_places": 2,
            },
            {
                "code": "GBP",
                "name": "British Pound",
                "symbol": "£",
                "decimal_places": 2,
            },
        ]
    }))
}

pub async fn get_about() -> Json<serde_json::Value> {
    Json(json!({
        "name": "Utopia",
        "version": "0.1.0",
        "description": "Personal finance API with partial Firefly-III compatibility",
    }))
}

pub async fn get_about_user() -> Json<serde_json::Value> {
    Json(json!({
        "data": {
            "id": "1",
            "name": "User",
            "email": "user@example.com",
        }
    }))
}
