use laravel::db::seeder;
use laravel::model::create;

use crate::models::Currency;

#[seeder]
pub async fn currencies() -> laravel::Result<()> {
    let currencies = [
        ("JPY", "Japanese Yen", "¥", 0),
        ("USD", "US Dollar", "$", 2),
        ("EUR", "Euro", "€", 2),
        ("GBP", "British Pound", "£", 2),
    ];

    for (code, name, symbol, decimal_places) in currencies {
        Currency::first_or_create(
            Currency::code.eq(code),
            create!(Currency {
                code,
                name: name.to_string(),
                symbol: symbol.to_string(),
                decimal_places,
            }),
        )
        .await?;
    }

    Ok(())
}
