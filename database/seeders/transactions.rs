use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Account, Transaction};

use super::bootstrap_user;

/// One deterministic journal fixture. Account references are resolved by name
/// after the accounts seeder runs, mirroring `scripts/seed/transactions.ts`.
#[derive(Clone, Copy)]
struct TransactionFixture {
    group_id: &'static str,
    transaction_type: &'static str,
    description: &'static str,
    amount: &'static str,
    currency_code: &'static str,
    date: &'static str,
    source_name: Option<&'static str>,
    destination_name: Option<&'static str>,
    category_name: Option<&'static str>,
    notes: Option<&'static str>,
    reconciled: bool,
}

const TRANSACTIONS: &[TransactionFixture] = &[
    TransactionFixture {
        group_id: "00000000-0000-0000-0000-000000000001",
        transaction_type: "deposit",
        description: "Monthly salary",
        amount: "350000.00",
        currency_code: "JPY",
        date: "2026-01-15T09:00:00Z",
        source_name: Some("Revenue Account"),
        destination_name: Some("Default Account"),
        category_name: Some("Salary"),
        notes: Some("January salary payment"),
        reconciled: true,
    },
    TransactionFixture {
        group_id: "00000000-0000-0000-0000-000000000002",
        transaction_type: "withdrawal",
        description: "Grocery shopping",
        amount: "8500.00",
        currency_code: "JPY",
        date: "2026-01-16T18:30:00Z",
        source_name: Some("Default Account"),
        destination_name: Some("Expense Account"),
        category_name: Some("Groceries"),
        notes: Some("Weekly grocery run"),
        reconciled: true,
    },
    TransactionFixture {
        group_id: "00000000-0000-0000-0000-000000000003",
        transaction_type: "transfer",
        description: "Monthly savings transfer",
        amount: "50000.00",
        currency_code: "JPY",
        date: "2026-01-20T10:00:00Z",
        source_name: Some("Default Account"),
        destination_name: Some("Savings Account"),
        category_name: Some("Savings"),
        notes: Some("Automatic monthly transfer"),
        reconciled: true,
    },
    TransactionFixture {
        group_id: "00000000-0000-0000-0000-000000000004",
        transaction_type: "withdrawal",
        description: "Credit card payment",
        amount: "25000.00",
        currency_code: "JPY",
        date: "2026-01-25T12:00:00Z",
        source_name: Some("Default Account"),
        destination_name: Some("Credit Card"),
        category_name: Some("Debt"),
        notes: Some("Credit card bill payment"),
        reconciled: false,
    },
    TransactionFixture {
        group_id: "00000000-0000-0000-0000-000000000005",
        transaction_type: "deposit",
        description: "Cash withdrawal",
        amount: "10000.00",
        currency_code: "JPY",
        date: "2026-01-28T14:00:00Z",
        source_name: Some("Default Account"),
        destination_name: Some("Cash Account"),
        category_name: Some("Cash"),
        notes: Some("ATM withdrawal"),
        reconciled: true,
    },
];

/// Seed the deterministic withdrawal/deposit/transfer journals.
///
/// Idempotent: each journal is looked up by the stable natural key
/// `(user, group_id)` before insert, so re-running the seeder does not create
/// duplicates. Account names are resolved to ids at seed time.
#[seeder]
pub async fn transactions() -> laravel::Result<()> {
    // The journals reference seeded accounts; ensure they exist even when this
    // seeder is invoked directly (`db:seed transactions`).
    super::accounts::accounts().await?;

    let user = bootstrap_user().await?;

    let accounts = Account::query().filter(Account::user_id.eq(user.id)).get().await?;
    let account_id: HashMap<&str, u64> = accounts
        .iter()
        .map(|account| (account.name.as_str(), account.id))
        .collect();

    let resolve =
        |name: Option<&'static str>| -> laravel::Result<Option<u64>> {
            match name {
                Some(name) => account_id.get(name).copied().map(Some).ok_or_else(|| {
                    laravel::Error::msg(format!("transaction fixture references unknown account: {name}"))
                }),
                None => Ok(None),
            }
        };

    for fixture in TRANSACTIONS {
        let amount: Decimal = fixture.amount.parse()?;
        let date: Timestamp = fixture.date.parse()?;
        let source_id = resolve(fixture.source_name)?;
        let destination_id = resolve(fixture.destination_name)?;

        Transaction::first_or_create(
            Transaction::user_id.eq(user.id) & Transaction::group_id.eq(fixture.group_id),
            create!(Transaction {
                user_id: user.id,
                group_id: fixture.group_id.to_string(),
                transaction_type: fixture.transaction_type.to_string(),
                description: fixture.description.to_string(),
                amount,
                currency_code: fixture.currency_code.to_string(),
                date,
                source_id,
                destination_id,
                category_name: fixture.category_name.map(str::to_string),
                notes: fixture.notes.map(str::to_string),
                reconciled: fixture.reconciled,
            }),
        )
        .await?;
    }

    Ok(())
}
