use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

mod currencies;

pub use currencies::currencies;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Reference data every environment needs.
    currencies().await?;

    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
