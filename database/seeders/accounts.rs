use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Account;

use super::bootstrap_user;

/// Static account chart for the Firefly-III-compatible development dataset.
///
/// Names, types, currencies, balances and descriptive fields mirror the
/// canonical TypeScript seed (`scripts/seed/accounts.ts`). Balances are stored
/// on the account itself in this simplified schema (the API never recomputes
/// them from journals), so they are seeded as fixed fixtures rather than
/// derived from the transaction list.
#[derive(Clone, Copy)]
struct AccountFixture {
    name: &'static str,
    account_type: &'static str,
    currency_code: &'static str,
    current_balance: &'static str,
    /// Set only for balance-sheet accounts (asset/cash/liability).
    opening_balance_date: Option<&'static str>,
    active: bool,
    include_net_worth: bool,
    account_role: Option<&'static str>,
    notes: Option<&'static str>,
    liability_type: Option<&'static str>,
    interest: Option<&'static str>,
    interest_period: Option<&'static str>,
}

const ACCOUNTS: &[AccountFixture] = &[
    AccountFixture {
        name: "Default Account",
        account_type: "asset",
        currency_code: "JPY",
        current_balance: "100000.00",
        opening_balance_date: Some("2026-01-01T00:00:00Z"),
        active: true,
        include_net_worth: true,
        account_role: Some("default-account"),
        notes: Some("Primary checking account for compatibility tests"),
        liability_type: None,
        interest: None,
        interest_period: None,
    },
    AccountFixture {
        name: "Savings Account",
        account_type: "asset",
        currency_code: "JPY",
        current_balance: "500000.00",
        opening_balance_date: Some("2026-01-01T00:00:00Z"),
        active: true,
        include_net_worth: true,
        account_role: Some("savings"),
        notes: Some("High-yield savings"),
        liability_type: None,
        interest: Some("0.005"),
        interest_period: Some("monthly"),
    },
    AccountFixture {
        name: "Cash Account",
        account_type: "cash",
        currency_code: "JPY",
        current_balance: "15000.00",
        opening_balance_date: Some("2026-01-01T00:00:00Z"),
        active: true,
        include_net_worth: true,
        account_role: None,
        notes: None,
        liability_type: None,
        interest: None,
        interest_period: None,
    },
    AccountFixture {
        name: "Expense Account",
        account_type: "expense",
        currency_code: "JPY",
        current_balance: "0.00",
        opening_balance_date: None,
        active: true,
        include_net_worth: false,
        account_role: None,
        notes: Some("Groceries and daily expenses"),
        liability_type: None,
        interest: None,
        interest_period: None,
    },
    AccountFixture {
        name: "Revenue Account",
        account_type: "revenue",
        currency_code: "JPY",
        current_balance: "0.00",
        opening_balance_date: None,
        active: true,
        include_net_worth: false,
        account_role: None,
        notes: Some("Salary income"),
        liability_type: None,
        interest: None,
        interest_period: None,
    },
    AccountFixture {
        name: "Credit Card",
        account_type: "liability",
        currency_code: "JPY",
        current_balance: "-25000.00",
        opening_balance_date: Some("2026-01-01T00:00:00Z"),
        active: true,
        include_net_worth: true,
        account_role: None,
        notes: Some("Primary credit card"),
        liability_type: Some("credit card"),
        interest: Some("0.199"),
        interest_period: Some("monthly"),
    },
];

/// Seed the Firefly-III-style account chart owned by the bootstrap user.
///
/// Idempotent: each account is looked up by the stable natural key
/// `(user, name, type)` before insert, so re-running the seeder neither
/// duplicates nor overwrites existing rows.
#[seeder]
pub async fn accounts() -> laravel::Result<()> {
    // Reference currencies first so the seeder is coherent when run on its own.
    super::currencies::currencies().await?;

    let user = bootstrap_user().await?;

    for fixture in ACCOUNTS {
        let balance: Decimal = fixture.current_balance.parse()?;
        let opening_balance_date = fixture
            .opening_balance_date
            .map(|value| value.parse::<Timestamp>())
            .transpose()?;

        Account::first_or_create(
            Account::user_id.eq(user.id)
                & Account::name.eq(fixture.name)
                & Account::account_type.eq(fixture.account_type),
            create!(Account {
                user_id: user.id,
                name: fixture.name.to_string(),
                account_type: fixture.account_type.to_string(),
                currency_code: fixture.currency_code.to_string(),
                current_balance: balance.clone(),
                // The API's own account-creation path stores the opening balance
                // in both `current_balance` and `initial_balance`; mirror that.
                initial_balance: balance,
                opening_balance_date,
                virtual_balance: Decimal::default(),
                active: fixture.active,
                include_net_worth: fixture.include_net_worth,
                account_role: fixture.account_role.map(str::to_string),
                iban: None,
                bic: None,
                account_number: None,
                notes: fixture.notes.map(str::to_string),
                liability_type: fixture.liability_type.map(str::to_string),
                liability_direction: None,
                interest: fixture.interest.map(str::to_string),
                interest_period: fixture.interest_period.map(str::to_string),
            }),
        )
        .await?;
    }

    Ok(())
}
