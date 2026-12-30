use laravel::model::{create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Currency {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub symbol: String,
    pub decimal_places: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Currency)]
pub struct CurrencyFactory;

impl CurrencyFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl laravel::model::IntoCreate<Currency> {
        create!(Currency {
            code: "JPY".to_string(),
            name: "Japanese Yen".to_string(),
            symbol: "¥".to_string(),
            decimal_places: 0,
            created_at: laravel::now(),
            updated_at: laravel::now(),
        })
    }
}
