use axum::extract::{Path, Query};
use axum::http::StatusCode;
use axum::response::Json;
use laravel::model::{create, update};
use serde::Deserialize;
use serde_json::json;

use crate::models::Transaction;

#[derive(Debug, Deserialize)]
pub struct ListTransactionsQuery {
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTransactionRequest {
    pub group_id: String,
    pub transaction_type: String,
    pub description: String,
    pub amount: String,
    pub currency_code: String,
    pub date: Option<String>,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
    pub category_name: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTransactionRequest {
    pub description: Option<String>,
    pub amount: Option<String>,
    pub currency_code: Option<String>,
    pub date: Option<String>,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
    pub category_name: Option<String>,
    pub notes: Option<String>,
    pub reconciled: Option<bool>,
}

pub async fn list_transactions(
    Query(query): Query<ListTransactionsQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let _page = query.page.unwrap_or(1);
    let _limit = query.limit.unwrap_or(25).min(100);

    let transactions = Transaction::query().get().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    let data: Vec<serde_json::Value> = transactions
        .iter()
        .map(|tx| {
            json!({
                "id": tx.id,
                "user_id": tx.user_id,
                "group_id": tx.group_id,
                "transaction_type": tx.transaction_type,
                "description": tx.description,
                "amount": tx.amount,
                "currency_code": tx.currency_code,
                "date": tx.date,
                "source_id": tx.source_id,
                "destination_id": tx.destination_id,
                "category_name": tx.category_name,
                "notes": tx.notes,
                "reconciled": tx.reconciled,
                "created_at": tx.created_at,
                "updated_at": tx.updated_at,
            })
        })
        .collect();

    Ok(Json(json!({
        "data": data,
        "current_page": _page,
        "per_page": _limit,
    })))
}

pub async fn get_transaction(
    Path(id): Path<u64>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let tx = Transaction::find(id)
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
                Json(json!({ "error": "Transaction not found" })),
            )
        })?;

    Ok(Json(json!({
        "data": {
            "id": tx.id,
            "user_id": tx.user_id,
            "group_id": tx.group_id,
            "transaction_type": tx.transaction_type,
            "description": tx.description,
            "amount": tx.amount,
            "currency_code": tx.currency_code,
            "date": tx.date,
            "source_id": tx.source_id,
            "destination_id": tx.destination_id,
            "category_name": tx.category_name,
            "notes": tx.notes,
            "reconciled": tx.reconciled,
            "created_at": tx.created_at,
            "updated_at": tx.updated_at,
        }
    })))
}

pub async fn create_transaction(
    Json(req): Json<CreateTransactionRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let transaction = create!(Transaction {
        user_id: 1,
        group_id: req.group_id,
        transaction_type: req.transaction_type,
        description: req.description,
        amount: req.amount,
        currency_code: req.currency_code,
        date: laravel::now(),
        reconciled: false,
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
            "id": transaction.id,
            "user_id": transaction.user_id,
            "group_id": transaction.group_id,
            "transaction_type": transaction.transaction_type,
            "description": transaction.description,
            "amount": transaction.amount,
            "currency_code": transaction.currency_code,
            "date": transaction.date,
            "source_id": transaction.source_id,
            "destination_id": transaction.destination_id,
            "category_name": transaction.category_name,
            "notes": transaction.notes,
            "reconciled": transaction.reconciled,
            "created_at": transaction.created_at,
            "updated_at": transaction.updated_at,
        }
    })))
}

pub async fn update_transaction(
    Path(id): Path<u64>,
    Json(req): Json<UpdateTransactionRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let mut tx = Transaction::find(id)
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
                Json(json!({ "error": "Transaction not found" })),
            )
        })?;

    if let Some(description) = req.description {
        tx.description = description;
    }
    if let Some(amount) = req.amount {
        tx.amount = amount;
    }
    if let Some(currency_code) = req.currency_code {
        tx.currency_code = currency_code;
    }
    if let Some(reconciled) = req.reconciled {
        tx.reconciled = reconciled;
    }
    if let Some(category_name) = req.category_name {
        tx.category_name = Some(category_name);
    }
    if let Some(notes) = req.notes {
        tx.notes = Some(notes);
    }

    update!(tx {
        description: tx.description.clone(),
        amount: tx.amount.clone(),
        currency_code: tx.currency_code.clone(),
        reconciled: tx.reconciled,
        category_name: tx.category_name.clone(),
        notes: tx.notes.clone(),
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
            "id": tx.id,
            "user_id": tx.user_id,
            "group_id": tx.group_id,
            "transaction_type": tx.transaction_type,
            "description": tx.description,
            "amount": tx.amount,
            "currency_code": tx.currency_code,
            "date": tx.date,
            "source_id": tx.source_id,
            "destination_id": tx.destination_id,
            "category_name": tx.category_name,
            "notes": tx.notes,
            "reconciled": tx.reconciled,
            "created_at": tx.created_at,
            "updated_at": tx.updated_at,
        }
    })))
}

pub async fn delete_transaction(
    Path(id): Path<u64>,
) -> Result<StatusCode, (StatusCode, Json<serde_json::Value>)> {
    let tx = Transaction::find(id)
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
                Json(json!({ "error": "Transaction not found" })),
            )
        })?;

    tx.delete().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}
