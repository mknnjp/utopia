use laravel::model::{create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Account {
    pub id: u64,
    pub user_id: u64,
    pub account_type: String,
    pub name: String,
    pub current_balance: String, // stored as decimal string to avoid float issues
    pub currency_code: String,
    pub active: bool,
    #[serde(skip)]
    pub deleted_at: Option<Timestamp>,
    pub initial_balance: String,
    pub initial_balance_date: Option<Timestamp>,
    pub virtual_balance: String,
    pub notes: Option<String>,
    pub include_net_worth: bool,
    #[serde(skip)]
    pub order: Option<i32>,
    pub account_role: Option<String>,
    pub liability_type: Option<String>,
    pub liability_direction: Option<String>,
    pub interest: Option<String>,
    pub interest_period: Option<String>,
    pub cc_type: Option<String>,
    pub cc_monthly_payment_date: Option<String>,
    pub opening_balance_date: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Account)]
pub struct AccountFactory;

impl AccountFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Account> {
        create!(Account {
            user_id: 1u64,
            account_type: "asset".to_string(),
            name: fake.word(),
            current_balance: "0.00".to_string(),
            currency_code: "JPY".to_string(),
            active: true,
            initial_balance: "0.00".to_string(),
            virtual_balance: "0.00".to_string(),
            include_net_worth: true,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
