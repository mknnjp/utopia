use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{accounts, metadata, tokens, transactions};

pub fn routes(route: &mut Router) {
    // Bootstrap stays public: it exchanges the deployment's bootstrap key
    // (x-bootstrap-key header) for the very first API token.
    route
        .post("/v1/bootstrap/tokens", tokens::bootstrap_store)
        .middleware(Throttle::per_minute(5).bucket("bootstrap"));

    route.middleware(Authenticate).group(|route| {
        // Accounts
        route.get("/v1/accounts", accounts::index);
        route.post("/v1/accounts", accounts::store);
        route.get("/v1/accounts/{id}", accounts::show);
        route.put("/v1/accounts/{id}", accounts::update);
        route.delete("/v1/accounts/{id}", accounts::destroy);
        route.get("/v1/accounts/{id}/transactions", accounts::transactions);

        // Transactions
        route.get("/v1/transactions", transactions::index);
        route.post("/v1/transactions", transactions::store);
        route.get("/v1/transactions/{id}", transactions::show);
        route.put("/v1/transactions/{id}", transactions::update);
        route.delete("/v1/transactions/{id}", transactions::destroy);

        // Personal access tokens
        route.post("/v1/tokens", tokens::store);
        route.delete("/v1/tokens/{id}", tokens::destroy);

        // Metadata
        route.get("/v1/currencies", metadata::currencies);
        route.get("/v1/about", metadata::about);
        route.get("/v1/about/user", metadata::about_user);
    });
}
