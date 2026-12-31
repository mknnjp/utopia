use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

mod accounts;
mod currencies;
mod transactions;

pub use accounts::accounts;
pub use currencies::currencies;
pub use transactions::transactions;

/// Resolve the user that bootstrap-issued API tokens belong to.
///
/// The bootstrap endpoint resolves/creates the same email from
/// `BOOTSTRAP_USER_EMAIL` (falling back to `utopia@example.com`), so the
/// compatibility dataset is always owned by the user the test token acts as.
pub(crate) async fn bootstrap_user() -> laravel::Result<User> {
    let email = std::env::var("BOOTSTRAP_USER_EMAIL").unwrap_or_else(|_| "utopia@example.com".to_string());

    User::first_or_create(
        User::email.eq(email.as_str()),
        create!(User::factory() {
            name: "Utopia",
            email: email.clone(),
        }),
    )
    .await
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Reference data every environment needs.
    currencies().await?;

    // Owner of the Firefly-compatible dataset (matches the bootstrap token user).
    bootstrap_user().await?;

    // Preserve the framework's local test user. Keyed by email so re-running
    // the default seeder stays idempotent.
    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        }),
    )
    .await?;

    // Compatibility dataset: chart of accounts, then its journals.
    accounts().await?;
    transactions().await?;

    Ok(())
}
