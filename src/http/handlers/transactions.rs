use laravel::http::NoContent;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde_json::{Value, json};

use crate::models::{Account, Currency, Transaction, User};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ListTransactionsQuery {
    #[validate(min_value(1), max_value(100))]
    pub limit: Option<u64>,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTransaction {
    #[validate(required, max_length(255))]
    pub group_id: String,
    #[validate(required, one_of(["withdrawal", "deposit", "transfer"]))]
    pub transaction_type: String,
    #[validate(required)]
    pub description: String,
    #[validate(required)]
    pub amount: Decimal,
    #[validate(required, max_length(3), exists(Currency::code))]
    pub currency_code: String,
    pub date: Option<Timestamp>,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
    pub category_name: Option<String>,
    pub notes: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTransaction {
    pub description: Sometimes<String>,
    pub amount: Sometimes<Decimal>,
    #[validate(max_length(3), exists(Currency::code))]
    pub currency_code: Sometimes<String>,
    pub date: Sometimes<Timestamp>,
    pub source_id: Sometimes<Option<u64>>,
    pub destination_id: Sometimes<Option<u64>>,
    pub category_name: Sometimes<Option<String>>,
    pub notes: Sometimes<Option<String>>,
    pub reconciled: Sometimes<bool>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ListTransactionsQuery>,
) -> laravel::Result<Json<Paginator<Transaction>>> {
    let transactions = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .filter(Transaction::source_id.eq_if_some(filters.source_id))
        .filter(Transaction::destination_id.eq_if_some(filters.destination_id))
        .order_by(Transaction::id.desc())
        .paginate(filters.limit.unwrap_or(25))
        .await?
        .appends(&filters);

    Ok(Json(transactions))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let transaction = Transaction::query()
        .filter(Transaction::user_id.eq(user.id) & Transaction::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    Ok(Json(json!({ "data": transaction })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTransaction>,
) -> laravel::Result<Json<Value>> {
    if let Some(id) = input.source_id {
        let owned = Account::query()
            .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
            .first()
            .await?;
        if owned.is_none() {
            invalid!(source_id => "No account exists with this ID.");
        }
    }

    if let Some(id) = input.destination_id {
        let owned = Account::query()
            .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
            .first()
            .await?;
        if owned.is_none() {
            invalid!(destination_id => "No account exists with this ID.");
        }
    }

    let transaction = create!(Transaction {
        user_id: user.id,
        group_id: input.group_id.clone(),
        transaction_type: input.transaction_type.clone(),
        description: input.description.clone(),
        amount: input.amount,
        currency_code: input.currency_code.clone(),
        date: input.date.unwrap_or_else(Timestamp::now),
        source_id: input.source_id,
        destination_id: input.destination_id,
        category_name: input.category_name.clone(),
        notes: input.notes.clone(),
        reconciled: false,
    })
    .await?;

    Ok(Json(json!({ "data": transaction })))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<UpdateTransaction>,
) -> laravel::Result<Json<Value>> {
    let mut transaction = Transaction::query()
        .filter(Transaction::user_id.eq(user.id) & Transaction::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    if let Some(description) = input.description.present() {
        transaction.description = description.clone();
    }
    if let Some(amount) = input.amount.present() {
        transaction.amount = amount.clone();
    }
    if let Some(currency_code) = input.currency_code.present() {
        transaction.currency_code = currency_code.clone();
    }
    if let Some(date) = input.date.present() {
        transaction.date = *date;
    }
    if let Some(source_id) = input.source_id.present() {
        if let Some(source_id) = source_id {
            let owned = Account::query()
                .filter(Account::user_id.eq(user.id) & Account::id.eq(*source_id))
                .first()
                .await?;
            if owned.is_none() {
                invalid!(source_id => "No account exists with this ID.");
            }
        }

        transaction.source_id = *source_id;
    }
    if let Some(destination_id) = input.destination_id.present() {
        if let Some(destination_id) = destination_id {
            let owned = Account::query()
                .filter(Account::user_id.eq(user.id) & Account::id.eq(*destination_id))
                .first()
                .await?;
            if owned.is_none() {
                invalid!(destination_id => "No account exists with this ID.");
            }
        }

        transaction.destination_id = *destination_id;
    }
    if let Some(category_name) = input.category_name.present() {
        transaction.category_name = category_name.clone();
    }
    if let Some(notes) = input.notes.present() {
        transaction.notes = notes.clone();
    }
    if let Some(reconciled) = input.reconciled.present() {
        transaction.reconciled = *reconciled;
    }

    update!(transaction {
        description: transaction.description.clone(),
        amount: transaction.amount.clone(),
        currency_code: transaction.currency_code.clone(),
        date: transaction.date,
        source_id: transaction.source_id,
        destination_id: transaction.destination_id,
        category_name: transaction.category_name.clone(),
        notes: transaction.notes.clone(),
        reconciled: transaction.reconciled,
    })
    .await?;

    Ok(Json(json!({ "data": transaction })))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<NoContent> {
    let transaction = Transaction::query()
        .filter(Transaction::user_id.eq(user.id) & Transaction::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    transaction.delete().await?;

    Ok(NoContent)
}
