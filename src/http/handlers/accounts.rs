use laravel::http::NoContent;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use serde_json::{Value, json};

use crate::models::{Account, Currency, Transaction, User};

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ListAccountsQuery {

    #[validate(min_value(1), max_value(100))]
    pub limit: Option<u64>,
    pub account_type: Option<String>,
}

#[laravel::query]
#[derive(serde::Serialize)]
pub struct ListAccountTransactionsQuery {
    #[validate(min_value(1), max_value(100))]
    pub limit: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAccount {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub account_type: String,
    #[validate(required, max_length(3), exists(Currency::code))]
    pub currency_code: String,
    pub opening_balance: Option<Decimal>,
    pub opening_balance_date: Option<Timestamp>,
    pub virtual_balance: Option<Decimal>,
    pub active: Option<bool>,
    pub include_net_worth: Option<bool>,
    pub account_role: Option<String>,
    pub iban: Option<String>,
    pub bic: Option<String>,
    pub account_number: Option<String>,
    pub notes: Option<String>,
    pub liability_type: Option<String>,
    pub liability_direction: Option<String>,
    pub interest: Option<String>,
    pub interest_period: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccount {
    #[validate(max_length(255))]
    pub name: Sometimes<String>,
    #[validate(max_length(255))]
    pub account_type: Sometimes<String>,
    #[validate(max_length(3), exists(Currency::code))]
    pub currency_code: Sometimes<String>,
    pub opening_balance: Sometimes<Decimal>,
    pub opening_balance_date: Sometimes<Option<Timestamp>>,
    pub virtual_balance: Sometimes<Decimal>,
    pub active: Sometimes<bool>,
    pub include_net_worth: Sometimes<bool>,
    pub account_role: Sometimes<Option<String>>,
    pub iban: Sometimes<Option<String>>,
    pub bic: Sometimes<Option<String>>,
    pub account_number: Sometimes<Option<String>>,
    pub notes: Sometimes<Option<String>>,
    pub liability_type: Sometimes<Option<String>>,
    pub liability_direction: Sometimes<Option<String>>,
    pub interest: Sometimes<Option<String>>,
    pub interest_period: Sometimes<Option<String>>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ListAccountsQuery>,
) -> laravel::Result<Json<Paginator<Account>>> {
    let accounts = Account::query()
        .filter(Account::user_id.eq(user.id))
        .filter(Account::account_type.eq_if_some(filters.account_type.clone()))
        .order_by(Account::id.desc())
        .paginate(filters.limit.unwrap_or(25))
        .await?
        .appends(&filters);

    Ok(Json(accounts))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Json<Value>> {
    let account = Account::query()
        .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    Ok(Json(json!({ "data": account })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreAccount>,
) -> laravel::Result<Json<Value>> {
    let opening_balance = input.opening_balance.unwrap_or_default();

    let account = create!(Account {
        user_id: user.id,
        name: input.name.clone(),
        account_type: input.account_type.clone(),
        currency_code: input.currency_code.clone(),
        current_balance: opening_balance.clone(),
        initial_balance: opening_balance.clone(),
        opening_balance_date: input.opening_balance_date,
        virtual_balance: input.virtual_balance.unwrap_or_default(),
        active: input.active.unwrap_or(true),
        include_net_worth: input.include_net_worth.unwrap_or(true),
        account_role: input.account_role.clone(),
        iban: input.iban.clone(),
        bic: input.bic.clone(),
        account_number: input.account_number.clone(),
        notes: input.notes.clone(),
        liability_type: input.liability_type.clone(),
        liability_direction: input.liability_direction.clone(),
        interest: input.interest.clone(),
        interest_period: input.interest_period.clone(),
    })
    .await?;

    Ok(Json(json!({ "data": account })))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(input): Valid<UpdateAccount>,
) -> laravel::Result<Json<Value>> {
    let mut account = Account::query()
        .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    if let Some(name) = input.name.present() {
        account.name = name.clone();
    }
    if let Some(account_type) = input.account_type.present() {
        account.account_type = account_type.clone();
    }
    if let Some(currency_code) = input.currency_code.present() {
        account.currency_code = currency_code.clone();
    }
    if let Some(opening_balance) = input.opening_balance.present() {
        account.initial_balance = opening_balance.clone();
    }
    if let Some(opening_balance_date) = input.opening_balance_date.present() {
        account.opening_balance_date = *opening_balance_date;
    }


    if let Some(virtual_balance) = input.virtual_balance.present() {
        account.virtual_balance = virtual_balance.clone();
    }
    if let Some(active) = input.active.present() {
        account.active = *active;
    }
    if let Some(include_net_worth) = input.include_net_worth.present() {
        account.include_net_worth = *include_net_worth;
    }
    if let Some(account_role) = input.account_role.present() {
        account.account_role = account_role.clone();
    }
    if let Some(iban) = input.iban.present() {
        account.iban = iban.clone();
    }
    if let Some(bic) = input.bic.present() {
        account.bic = bic.clone();
    }
    if let Some(account_number) = input.account_number.present() {
        account.account_number = account_number.clone();
    }
    if let Some(notes) = input.notes.present() {
        account.notes = notes.clone();
    }
    if let Some(liability_type) = input.liability_type.present() {
        account.liability_type = liability_type.clone();
    }
    if let Some(liability_direction) = input.liability_direction.present() {
        account.liability_direction = liability_direction.clone();
    }
    if let Some(interest) = input.interest.present() {
        account.interest = interest.clone();
    }
    if let Some(interest_period) = input.interest_period.present() {
        account.interest_period = interest_period.clone();
    }

    update!(account {
        name: account.name.clone(),
        account_type: account.account_type.clone(),
        currency_code: account.currency_code.clone(),
        initial_balance: account.initial_balance.clone(),
        opening_balance_date: account.opening_balance_date,
        virtual_balance: account.virtual_balance.clone(),
        active: account.active,
        include_net_worth: account.include_net_worth,
        account_role: account.account_role.clone(),
        iban: account.iban.clone(),
        bic: account.bic.clone(),
        account_number: account.account_number.clone(),
        notes: account.notes.clone(),
        liability_type: account.liability_type.clone(),
        liability_direction: account.liability_direction.clone(),
        interest: account.interest.clone(),
        interest_period: account.interest_period.clone(),
    })
    .await?;

    Ok(Json(json!({ "data": account })))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<NoContent> {
    let account = Account::query()
        .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    account.delete().await?;

    Ok(NoContent)
}

pub async fn transactions(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Query(filters): Query<ListAccountTransactionsQuery>,
) -> laravel::Result<Json<Paginator<Transaction>>> {
    let account = Account::query()
        .filter(Account::user_id.eq(user.id) & Account::id.eq(id))
        .first()
        .await?
        .or_abort(404)?;

    let transactions = Transaction::query()
        .filter(
            Transaction::user_id.eq(user.id)
                & (Transaction::source_id.eq(account.id) | Transaction::destination_id.eq(account.id)),
        )
        .order_by(Transaction::date.desc())
        .order_by(Transaction::id.desc())
        .paginate(filters.limit.unwrap_or(25))
        .await?
        .appends(&filters);

    Ok(Json(transactions))
}
