use laravel::prelude::*;

use crate::http::handlers::accounts::{
    create_account, delete_account, get_account, list_accounts, list_account_transactions,
    update_account,
};
use crate::http::handlers::metadata::{get_about, get_about_user, list_currencies};
use crate::http::handlers::tokens::{bootstrap_issue_token, issue_token, revoke_token};
use crate::http::handlers::transactions::{
    create_transaction, delete_transaction, get_transaction, list_transactions,
    update_transaction,
};

pub fn routes(route: &mut Router) {
    // Accounts
    route.get("/api/v1/accounts", list_accounts);
    route.post("/api/v1/accounts", create_account);
    route.get("/api/v1/accounts/{id}", get_account);
    route.put("/api/v1/accounts/{id}", update_account);
    route.delete("/api/v1/accounts/{id}", delete_account);
    route.get(
        "/api/v1/accounts/{id}/transactions",
        list_account_transactions,
    );

    // Transactions
    route.get("/api/v1/transactions", list_transactions);
    route.post("/api/v1/transactions", create_transaction);
    route.get("/api/v1/transactions/{id}", get_transaction);
    route.put("/api/v1/transactions/{id}", update_transaction);
    route.delete("/api/v1/transactions/{id}", delete_transaction);

    // Personal Access Tokens
    route.post("/api/v1/tokens", issue_token);
    route.delete("/api/v1/tokens/{id}", revoke_token);
    route.post(
        "/api/v1/bootstrap/tokens",
        bootstrap_issue_token,
    );

    // Metadata
    route.get("/api/v1/currencies", list_currencies);
    route.get("/api/v1/about", get_about);
    route.get("/api/v1/about/user", get_about_user);
}
