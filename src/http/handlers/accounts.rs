use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::Json;
use laravel::model::{create, update};
use serde::Deserialize;
use serde_json::json;

use crate::models::Account;

#[derive(Debug, Deserialize)]
pub struct ListAccountsQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub account_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAccountRequest {
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub currency_code: Option<String>,
    pub active: Option<bool>,
    pub include_net_worth: Option<bool>,
    pub account_role: Option<String>,
    pub iban: Option<String>,
    pub bic: Option<String>,
    pub account_number: Option<String>,
    pub opening_balance: Option<String>,
    pub opening_balance_date: Option<String>,
    pub virtual_balance: Option<String>,
    pub notes: Option<String>,
    pub liability_type: Option<String>,
    pub liability_direction: Option<String>,
    pub interest: Option<String>,
    pub interest_period: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountRequest {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub account_type: Option<String>,
    pub currency_code: Option<String>,
    pub active: Option<bool>,
    pub include_net_worth: Option<bool>,
    pub account_role: Option<Option<String>>,
    pub iban: Option<Option<String>>,
    pub bic: Option<Option<String>>,
    pub account_number: Option<Option<String>>,
    pub opening_balance: Option<Option<String>>,
    pub opening_balance_date: Option<Option<String>>,
    pub virtual_balance: Option<String>,
    pub notes: Option<Option<String>>,
    pub liability_type: Option<Option<String>>,
    pub liability_direction: Option<Option<String>>,
    pub interest: Option<Option<String>>,
    pub interest_period: Option<Option<String>>,
}

pub async fn list_accounts(
    Query(query): Query<ListAccountsQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _page = query.page.unwrap_or(1);
    let _limit = query.limit.unwrap_or(25).min(100);
    let _account_type = query.account_type;

    let accounts = Account::query().get().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    let data: Vec<serde_json::Value> = accounts
        .iter()
        .map(|a| {
            json!({
                "id": a.id,
                "account_type": a.account_type,
                "name": a.name,
                "current_balance": a.current_balance,
                "currency_code": a.currency_code,
                "active": a.active,
                "created_at": a.created_at,
                "updated_at": a.updated_at,
            })
        })
        .collect();

    Ok(Json(json!({
        "data": data,
        "current_page": _page,
        "per_page": _limit,
    })))
}

pub async fn get_account(
    Path(id): Path<u64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let account = Account::find(id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "Account not found" })),
            )
        })?;

    Ok(Json(json!({
        "data": {
            "id": account.id,
            "account_type": account.account_type,
            "name": account.name,
            "current_balance": account.current_balance,
            "currency_code": account.currency_code,
            "active": account.active,
            "created_at": account.created_at,
            "updated_at": account.updated_at,
        }
    })))
}

pub async fn create_account(
    Json(req): Json<CreateAccountRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let opening_balance = req.opening_balance.as_deref().unwrap_or("0").to_string();
    let currency_code = req.currency_code.as_deref().unwrap_or("JPY").to_string();
    let virtual_balance = req.virtual_balance.as_deref().unwrap_or("0").to_string();

    let account = create!(Account {
        user_id: 1,
        account_type: req.account_type,
        name: req.name,
        current_balance: opening_balance.clone(),
        currency_code,
        active: req.active.unwrap_or(true),
        include_net_worth: req.include_net_worth.unwrap_or(true),
        initial_balance: opening_balance,
        virtual_balance,
    })
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    Ok(Json(json!({
        "data": {
            "id": account.id,
            "account_type": account.account_type,
            "name": account.name,
            "current_balance": account.current_balance,
            "currency_code": account.currency_code,
            "active": account.active,
            "created_at": account.created_at,
            "updated_at": account.updated_at,
        }
    })))
}

pub async fn update_account(
    Path(id): Path<u64>,
    Json(req): Json<UpdateAccountRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let mut account = Account::find(id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "Account not found" })),
            )
        })?;

    if let Some(name) = req.name {
        account.name = name;
    }
    if let Some(account_type) = req.account_type {
        account.account_type = account_type;
    }
    if let Some(currency_code) = req.currency_code {
        account.currency_code = currency_code;
    }
    if let Some(active) = req.active {
        account.active = active;
    }
    if let Some(include_net_worth) = req.include_net_worth {
        account.include_net_worth = include_net_worth;
    }
    if let Some(virtual_balance) = req.virtual_balance {
        account.virtual_balance = virtual_balance;
    }

    update!(account {
        name: account.name.clone(),
        account_type: account.account_type.clone(),
        currency_code: account.currency_code.clone(),
        active: account.active,
        include_net_worth: account.include_net_worth,
        virtual_balance: account.virtual_balance.clone(),
    })
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    Ok(Json(json!({
        "data": {
            "id": account.id,
            "account_type": account.account_type,
            "name": account.name,
            "current_balance": account.current_balance,
            "currency_code": account.currency_code,
            "active": account.active,
            "created_at": account.created_at,
            "updated_at": account.updated_at,
        }
    })))
}

pub async fn delete_account(
    Path(id): Path<u64>,
) -> Result<StatusCode, (StatusCode, Json<serde_json::Value>)> {
    let account = Account::find(id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "Account not found" })),
            )
        })?;

    account.delete().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_account_transactions(
    Path(account_id): Path<u64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _account_id = account_id;

    Ok(Json(json!({
        "data": []
    })))
}
