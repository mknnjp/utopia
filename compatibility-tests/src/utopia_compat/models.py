from __future__ import annotations

from typing import Literal

from pydantic import BaseModel, ConfigDict, Field, JsonValue


class StrictModel(BaseModel):
    model_config = ConfigDict(extra="forbid")


class FireflyLink(StrictModel):
    rel: str
    uri: str


class Pagination(StrictModel):
    total: int
    count: int
    per_page: int
    current_page: int
    total_pages: int


class ListMeta(StrictModel):
    pagination: Pagination


class FireflyErrorResponse(StrictModel):
    message: str
    errors: dict[str, list[str]] = Field(default_factory=dict)


class TokenIssuanceData(StrictModel):
    id: str
    label: str
    token: str
    status: str
    created_at: str


class TokenIssuanceResponse(StrictModel):
    data: TokenIssuanceData


class TokenRequest(StrictModel):
    label: str


class AccountAttributes(StrictModel):
    created_at: str
    updated_at: str
    name: str
    type: str
    currency_code: str
    current_balance: str
    active: bool
    order: int | None = None
    currency_name: str | None = None
    currency_symbol: str | None = None
    currency_decimal_places: int
    primary_currency_code: str
    primary_currency_name: str
    primary_currency_symbol: str
    primary_currency_decimal_places: int
    initial_balance: str | None = None
    virtual_balance: str | None = None
    current_balance_date: str
    notes: str | None = None
    iban: str | None = None
    bic: str | None = None
    account_number: str | None = None
    opening_balance: str | None = None
    opening_balance_date: str | None = None
    include_net_worth: bool
    account_role: str | None = None
    liability_type: str | None = None
    liability_direction: str | None = None
    interest: str | None = None
    interest_period: str | None = None
    credit_card_type: str | None = None
    monthly_payment_date: str | None = None


class AccountResource(StrictModel):
    type: Literal["accounts"]
    id: str
    attributes: AccountAttributes
    links: list[FireflyLink]


class AccountListResponse(StrictModel):
    data: list[AccountResource]
    meta: ListMeta


class AccountSingleResponse(StrictModel):
    data: AccountResource


class CreateAccountRequest(StrictModel):
    name: str
    type: str
    currency_code: str | None = None
    active: bool | None = None
    include_net_worth: bool | None = None
    account_role: str | None = None
    iban: str | None = None
    bic: str | None = None
    account_number: str | None = None
    opening_balance: str | None = None
    opening_balance_date: str | None = None
    virtual_balance: str | None = None
    notes: str | None = None
    liability_type: str | None = None
    liability_direction: str | None = None
    interest: str | None = None
    interest_period: str | None = None


class UpdateAccountRequest(StrictModel):
    name: str | None = None
    type: str | None = None
    currency_code: str | None = None
    active: bool | None = None
    include_net_worth: bool | None = None
    account_role: str | None = None
    iban: str | None = None
    bic: str | None = None
    account_number: str | None = None
    opening_balance: str | None = None
    opening_balance_date: str | None = None
    virtual_balance: str | None = None
    notes: str | None = None
    liability_type: str | None = None
    liability_direction: str | None = None
    interest: str | None = None
    interest_period: str | None = None


class TransactionAttributes(StrictModel):
    created_at: str
    updated_at: str
    user: str
    group_id: str
    type: Literal["withdrawal", "deposit", "transfer"]
    date: str
    description: str
    amount: str
    currency_code: str
    source_id: str | None = None
    source_name: str | None = None
    destination_id: str | None = None
    destination_name: str | None = None
    category_name: str | None = None
    notes: str | None = None
    reconciled: bool


class TransactionResource(StrictModel):
    type: Literal["transactions"]
    id: str
    attributes: TransactionAttributes
    links: list[FireflyLink]


class TransactionListResponse(StrictModel):
    data: list[TransactionResource]
    meta: ListMeta


class TransactionSingleResponse(StrictModel):
    data: TransactionResource


class CreateTransactionRequest(StrictModel):
    group_id: str | None = None
    transaction_type: Literal["withdrawal", "deposit", "transfer"]
    description: str
    amount: str
    currency_code: str
    date: str | None = None
    source_id: str | None = None
    destination_id: str | None = None
    category_name: str | None = None
    notes: str | None = None
    reconciled: bool | None = None


class UpdateTransactionRequest(StrictModel):
    transaction_type: Literal["withdrawal", "deposit", "transfer"] | None = None
    description: str | None = None
    amount: str | None = None
    currency_code: str | None = None
    date: str | None = None
    source_id: str | None = None
    destination_id: str | None = None
    category_name: str | None = None
    notes: str | None = None
    reconciled: bool | None = None


class AboutAttributes(StrictModel):
    title: str
    value: str


class AboutResource(StrictModel):
    type: str
    id: int
    attributes: AboutAttributes


class AboutListResponse(StrictModel):
    data: list[AboutResource]
    meta: ListMeta


class UserAttributes(StrictModel):
    created_at: str
    updated_at: str
    email: str
    blocked: bool
    blocked_code: str | None = None
    role: str


class UserResource(StrictModel):
    type: str
    id: str
    attributes: UserAttributes


class UserSingleResponse(StrictModel):
    data: UserResource


class CurrencyAttributes(StrictModel):
    created_at: str
    updated_at: str
    code: str
    name: str
    symbol: str
    decimal_places: int
    default: bool
    enabled: bool


class CurrencyResource(StrictModel):
    type: str
    id: str
    attributes: CurrencyAttributes
    links: list[FireflyLink]


class CurrencyListResponse(StrictModel):
    data: list[CurrencyResource]
    meta: ListMeta


JsonObject = dict[str, JsonValue]
