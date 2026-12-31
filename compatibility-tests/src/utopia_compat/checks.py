from __future__ import annotations

import json
from pathlib import Path
from typing import cast

from jsonschema_rs import Draft7Validator

from utopia_compat.models import (
    AccountListResponse,
    AccountSingleResponse,
    FireflyErrorResponse,
    Pagination,
    TokenIssuanceResponse,
    TransactionListResponse,
    TransactionSingleResponse,
)


def load_fixture(path: Path) -> dict[str, object]:
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise TypeError(f"Fixture must be a JSON object: {path}")
    return cast(dict[str, object], data)


def validate_fixture(schema: dict[str, object], instance: dict[str, object]) -> None:
    Draft7Validator(schema, validate_formats=True).validate(instance)


def assert_pagination_consistent(pagination: Pagination, item_count: int) -> None:
    assert pagination.current_page >= 1
    assert pagination.per_page >= 1
    assert pagination.total >= item_count
    if pagination.total > 0:
        assert pagination.last_page >= 1
    assert pagination.first_page_url
    assert pagination.last_page_url
    assert pagination.path
    assert isinstance(pagination.links, list)
    if item_count > 0:
        assert pagination.from_ is not None
        assert pagination.to is not None
        assert pagination.to - pagination.from_ + 1 == item_count


def _as_object(payload: object) -> dict[str, object]:
    if not isinstance(payload, dict):
        raise TypeError(f"Expected JSON object, got {type(payload)!r}")
    return cast(dict[str, object], payload)


def _validate_section(payload: object, *, fixture_path: Path, section: str) -> dict[str, object]:
    body = _as_object(payload)
    schema = cast(dict[str, object], load_fixture(fixture_path)[section])
    validate_fixture(schema, body)
    return body


def assert_token_issuance_response(payload: object, *, fixture_path: Path) -> TokenIssuanceResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="tokenIssuance")
    parsed = TokenIssuanceResponse.model_validate(body)
    assert isinstance(parsed.data.id, int)
    assert parsed.data.id >= 1
    assert parsed.data.label
    assert parsed.data.token
    assert parsed.data.status
    assert parsed.data.created_at
    return parsed


def assert_account_list_response(payload: object, *, fixture_path: Path) -> AccountListResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="listEnvelope")
    parsed = AccountListResponse.model_validate(body)
    assert_pagination_consistent(parsed, len(parsed.data))
    for item in parsed.data:
        assert isinstance(item.id, int)
        assert isinstance(item.user_id, int)
        assert isinstance(item.account_type, str)
        assert item.account_type
        assert isinstance(item.name, str)
        assert isinstance(item.currency_code, str)
        assert isinstance(item.current_balance, str)
        assert isinstance(item.active, bool)
        assert isinstance(item.include_net_worth, bool)
        assert isinstance(item.created_at, str)
        assert isinstance(item.updated_at, str)
    return parsed


def assert_account_single_response(payload: object, *, fixture_path: Path) -> AccountSingleResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="singleEnvelope")
    parsed = AccountSingleResponse.model_validate(body)
    assert isinstance(parsed.data.id, int)
    assert parsed.data.id >= 1
    assert isinstance(parsed.data.user_id, int)
    assert parsed.data.account_type
    assert parsed.data.name
    assert parsed.data.currency_code
    assert isinstance(parsed.data.current_balance, str)
    assert isinstance(parsed.data.active, bool)
    return parsed


def assert_transaction_list_response(
    payload: object, *, fixture_path: Path
) -> TransactionListResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="listEnvelope")
    parsed = TransactionListResponse.model_validate(body)
    assert_pagination_consistent(parsed, len(parsed.data))
    for item in parsed.data:
        assert isinstance(item.id, int)
        assert isinstance(item.user_id, int)
        assert isinstance(item.group_id, str)
        assert isinstance(item.description, str)
        assert isinstance(item.amount, str)
        assert isinstance(item.currency_code, str)
        assert item.transaction_type in {"withdrawal", "deposit", "transfer"}
        assert isinstance(item.reconciled, bool)
        assert isinstance(item.date, str)
    return parsed


def assert_transaction_single_response(
    payload: object, *, fixture_path: Path
) -> TransactionSingleResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="singleEnvelope")
    parsed = TransactionSingleResponse.model_validate(body)
    assert isinstance(parsed.data.id, int)
    assert parsed.data.id >= 1
    assert isinstance(parsed.data.user_id, int)
    assert parsed.data.group_id
    assert parsed.data.transaction_type in {"withdrawal", "deposit", "transfer"}
    assert isinstance(parsed.data.amount, str)
    assert isinstance(parsed.data.reconciled, bool)
    return parsed


def assert_error_response(payload: object, *, fixture_path: Path) -> FireflyErrorResponse:
    body = _validate_section(payload, fixture_path=fixture_path, section="errorResponse")
    parsed = FireflyErrorResponse.model_validate(body)
    assert isinstance(parsed.message, str)
    assert parsed.message
    assert isinstance(parsed.errors, dict)
    return parsed
