from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict, Field


class StrictModel(BaseModel):
    model_config = ConfigDict(extra="forbid", populate_by_name=True)


class FireflyErrorResponse(StrictModel):
    message: str
    errors: dict[str, list[str]] = Field(default_factory=dict)


class TokenRequest(StrictModel):
    label: str


class TokenIssuanceData(StrictModel):
    id: int
    label: str
    token: str
    status: str
    created_at: str


class TokenIssuanceResponse(StrictModel):
    data: TokenIssuanceData


class PaginationLink(StrictModel):
    url: str | None
    label: str
    page: int | None
    active: bool


class Pagination(StrictModel):
    current_page: int
    first_page_url: str
    from_: int | None = Field(alias="from")
    last_page: int
    last_page_url: str
    links: list[PaginationLink]
    next_page_url: str | None
    path: str
    per_page: int
    prev_page_url: str | None
    to: int | None
    total: int


class Account(StrictModel):
    id: int
    user_id: int
    account_type: str
    name: str
    current_balance: str
    currency_code: str
    active: bool
    initial_balance: str
    initial_balance_date: str | None
    virtual_balance: str
    notes: str | None
    include_net_worth: bool
    account_role: str | None
    iban: str | None
    bic: str | None
    account_number: str | None
    liability_type: str | None
    liability_direction: str | None
    interest: str | None
    interest_period: str | None
    cc_type: str | None
    cc_monthly_payment_date: str | None
    opening_balance_date: str | None
    created_at: str
    updated_at: str


class AccountListResponse(Pagination):
    data: list[Account]


class AccountSingleResponse(StrictModel):
    data: Account


class CreateAccountRequest(StrictModel):
    name: str
    account_type: str
    currency_code: str
    opening_balance: str | None = None
    opening_balance_date: str | None = None
    virtual_balance: str | None = None
    active: bool | None = None
    include_net_worth: bool | None = None
    account_role: str | None = None
    iban: str | None = None
    bic: str | None = None
    account_number: str | None = None
    notes: str | None = None
    liability_type: str | None = None
    liability_direction: str | None = None
    interest: str | None = None
    interest_period: str | None = None


class UpdateAccountRequest(StrictModel):
    name: str | None = None
    account_type: str | None = None
    currency_code: str | None = None
    opening_balance: str | None = None
    opening_balance_date: str | None = None
    virtual_balance: str | None = None
    active: bool | None = None
    include_net_worth: bool | None = None
    account_role: str | None = None
    iban: str | None = None
    bic: str | None = None
    account_number: str | None = None
    notes: str | None = None
    liability_type: str | None = None
    liability_direction: str | None = None
    interest: str | None = None
    interest_period: str | None = None


class Transaction(StrictModel):
    id: int
    user_id: int
    group_id: str
    transaction_type: Literal["withdrawal", "deposit", "transfer"]
    description: str
    amount: str
    currency_code: str
    date: str
    source_id: int | None
    destination_id: int | None
    category_name: str | None
    notes: str | None
    reconciled: bool
    created_at: str
    updated_at: str


class TransactionListResponse(Pagination):
    data: list[Transaction]


class TransactionSingleResponse(StrictModel):
    data: Transaction


class CreateTransactionRequest(StrictModel):
    group_id: str
    transaction_type: Literal["withdrawal", "deposit", "transfer"]
    description: str
    amount: str
    currency_code: str
    date: str | None = None
    source_id: int | None = None
    destination_id: int | None = None
    category_name: str | None = None
    notes: str | None = None


class UpdateTransactionRequest(StrictModel):
    description: str | None = None
    amount: str | None = None
    currency_code: str | None = None
    date: str | None = None
    source_id: int | None = None
    destination_id: int | None = None
    category_name: str | None = None
    notes: str | None = None
    reconciled: bool | None = None


class Currency(StrictModel):
    id: int
    code: str
    name: str
    symbol: str
    decimal_places: int
    created_at: str
    updated_at: str


class CurrencyListResponse(StrictModel):
    data: list[Currency]


class AboutResponse(StrictModel):
    name: str
    version: str
    description: str


class UserSummary(StrictModel):
    id: int
    name: str
    email: str


class AboutUserResponse(StrictModel):
    data: UserSummary
