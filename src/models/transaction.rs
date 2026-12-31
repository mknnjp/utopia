use laravel::model::{BelongsTo, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "transaction_journals")]
pub struct Transaction {
    pub id: u64,
    pub user_id: u64,
    pub group_id: String,
    pub transaction_type: String,
    pub description: String,
    pub amount: Decimal,
    pub currency_code: String,
    pub date: Timestamp,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
    pub category_name: Option<String>,
    pub notes: Option<String>,
    pub reconciled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[serde(skip)]
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Transaction)]
pub struct TransactionFactory;

impl TransactionFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Transaction> {
        let _ = fake;
        create!(Transaction {
            user: User::factory(),
            group_id: laravel::now().to_string(),
            transaction_type: "deposit".to_string(),
            description: fake.word(),
            amount: Decimal::default(),
            currency_code: "JPY".to_string(),
            date: laravel::now(),
            reconciled: false,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
