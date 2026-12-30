use laravel::model::{create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Transaction {
    pub id: u64,
    pub user_id: u64,
    pub group_id: String,
    pub transaction_type: String, // withdrawal, deposit, transfer
    pub description: String,
    pub amount: String,
    pub currency_code: String,
    pub date: Timestamp,
    pub source_id: Option<u64>,
    pub destination_id: Option<u64>,
    pub category_name: Option<String>,
    pub notes: Option<String>,
    pub reconciled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Transaction)]
pub struct TransactionFactory;

impl TransactionFactory {
    fn definition(fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Transaction> {
        create!(Transaction {
            user_id: 1u64,
            group_id: laravel::time::Timestamp::now().to_string(),
            transaction_type: "deposit".to_string(),
            description: fake.word(),
            amount: "0.00".to_string(),
            currency_code: "JPY".to_string(),
            date: laravel::now(),
            source_id: None,
            destination_id: None,
            category_name: None,
            notes: None,
            reconciled: false,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
