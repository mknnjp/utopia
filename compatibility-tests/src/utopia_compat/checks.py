from __future__ import annotations

import json
from pathlib import Path
from typing import cast

from jsonschema_rs import Draft7Validator

from utopia_compat.models import (
    AccountListResponse,
    FireflyErrorResponse,
    Pagination,
    TransactionListResponse,
)


def load_fixture(path: Path) -> dict[str, object]:
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise TypeError(f"Fixture must be a JSON object: {path}")
    return cast(dict[str, object], data)


def validate_fixture(schema: dict[str, object], instance: dict[str, object]) -> None:
    Draft7Validator(schema, validate_formats=True).validate(instance)


def assert_pagination_consistent(pagination: Pagination, item_count: int) -> None:
    assert pagination.count == item_count
    assert pagination.total >= pagination.count
    assert pagination.current_page >= 1
    if item_count > 0:
        assert pagination.total_pages >= 1
    assert pagination.per_page >= 1


def _as_object(payload: object) -> dict[str, object]:
    if not isinstance(payload, dict):
        raise TypeError(f"Expected JSON object, got {type(payload)!r}")
    return cast(dict[str, object], payload)


def assert_account_list_response(payload: object, *, fixture_path: Path) -> AccountListResponse:
    body = _as_object(payload)
    schema = cast(dict[str, object], load_fixture(fixture_path)["listEnvelope"])
    validate_fixture(schema, body)
    parsed = AccountListResponse.model_validate(body)
    assert_pagination_consistent(parsed.meta.pagination, len(parsed.data))
    for item in parsed.data:
        assert item.type == "accounts"
        assert item.id
        assert isinstance(item.attributes.name, str)
        assert isinstance(item.attributes.type, str)
        assert isinstance(item.attributes.currency_code, str)
        assert isinstance(item.attributes.current_balance, str)
        assert isinstance(item.attributes.active, bool)
    return parsed


def assert_transaction_list_response(
    payload: object, *, fixture_path: Path
) -> TransactionListResponse:
    body = _as_object(payload)
    schema = cast(dict[str, object], load_fixture(fixture_path)["listEnvelope"])
    validate_fixture(schema, body)
    parsed = TransactionListResponse.model_validate(body)
    assert_pagination_consistent(parsed.meta.pagination, len(parsed.data))
    for item in parsed.data:
        assert item.type == "transactions"
        assert item.id
        attrs = item.attributes
        assert isinstance(attrs.description, str)
        assert isinstance(attrs.amount, str)
        assert isinstance(attrs.currency_code, str)
        assert attrs.type in {"withdrawal", "deposit", "transfer"}
        assert isinstance(attrs.reconciled, bool)
    return parsed


def assert_error_response(payload: object, *, fixture_path: Path) -> FireflyErrorResponse:
    body = _as_object(payload)
    schema = cast(dict[str, object], load_fixture(fixture_path)["errorResponse"])
    validate_fixture(schema, body)
    parsed = FireflyErrorResponse.model_validate(body)
    assert isinstance(parsed.message, str)
    assert isinstance(parsed.errors, dict)
    return parsed
