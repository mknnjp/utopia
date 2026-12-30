use laravel::model::{BelongsTo, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Account {
    pub id: u64,
    pub user_id: u64,
    pub account_type: String,
    pub name: String,
    pub current_balance: Decimal,
    pub currency_code: String,
    pub active: bool,
    #[serde(skip)]
    pub deleted_at: Option<Timestamp>,
    pub initial_balance: Decimal,
    pub initial_balance_date: Option<Timestamp>,
    pub virtual_balance: Decimal,
    pub notes: Option<String>,
    pub include_net_worth: bool,
    #[serde(skip)]
    pub order: Option<i32>,
    pub account_role: Option<String>,
    pub iban: Option<String>,
    pub bic: Option<String>,
    pub account_number: Option<String>,
    pub liability_type: Option<String>,
    pub liability_direction: Option<String>,
    pub interest: Option<String>,
    pub interest_period: Option<String>,
    pub cc_type: Option<String>,
    pub cc_monthly_payment_date: Option<String>,
    pub opening_balance_date: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[serde(skip)]
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Account> {
        let _ = fake;
        create!(Account {
            user: User::factory(),
            account_type: "asset".to_string(),
            name: fake.word(),
            current_balance: Decimal::default(),
            currency_code: "JPY".to_string(),
            active: true,
            initial_balance: Decimal::default(),
            virtual_balance: Decimal::default(),
            include_net_worth: true,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
