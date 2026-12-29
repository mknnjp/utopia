from __future__ import annotations

import uuid

from conftest import BootstrappedContext, fixture_path

from utopia_compat.checks import (
    assert_account_list_response,
    assert_error_response,
    assert_pagination_consistent,
    assert_transaction_list_response,
)
from utopia_compat.client import ApiClient
from utopia_compat.models import (
    CreateAccountRequest,
    CreateTransactionRequest,
    UpdateAccountRequest,
    UpdateTransactionRequest,
)


def test_bootstrap_issuance_shape(bootstrap_context: BootstrappedContext) -> None:
    issuance = bootstrap_context.issuance
    data = issuance.data
    assert uuid.UUID(data.id)
    assert data.label
    assert data.token
    assert isinstance(data.status, str)
    assert data.created_at


def test_authenticated_accounts_list(api_client: ApiClient) -> None:
    response = api_client.list_accounts()
    assert response.status_code == 200
    assert isinstance(response.json_body, dict)
    parsed = assert_account_list_response(
        response.json_body, fixture_path=fixture_path("accounts.json")
    )
    assert len(parsed.data) >= 1


def test_unauthenticated_request_rejected(anon_client: ApiClient) -> None:
    response = anon_client.list_accounts()
    assert response.status_code == 401
    parsed = assert_error_response(response.json_body, fixture_path=fixture_path("auth.json"))
    assert "unauthenticated" in parsed.message or "token" in parsed.message


def test_invalid_bootstrap_key_rejected(anon_client: ApiClient) -> None:
    response = anon_client.bootstrap_issue_token(
        label="invalid-key-test", bootstrap_key="invalid-key-12345"
    )
    assert response.status_code == 401
    parsed = assert_error_response(response.json_body, fixture_path=fixture_path("auth.json"))
    assert "bootstrap_key_invalid" in parsed.message


def test_bootstrap_key_reuse_rejected(
    anon_client: ApiClient,
    bootstrap_context: BootstrappedContext,
) -> None:
    # bootstrap_context already consumed the key once for this seeded DB.
    response = anon_client.bootstrap_issue_token(
        label="reuse-test", bootstrap_key=bootstrap_context.settings.bootstrap_key
    )
    assert response.status_code == 401
    parsed = assert_error_response(response.json_body, fixture_path=fixture_path("auth.json"))
    assert "bootstrap_key_already_used" in parsed.message or "invalid" in parsed.message


def test_token_revocation_flow(api_client: ApiClient) -> None:
    issued = api_client.issue_token(label="pytest-revoke")
    assert issued.status_code == 200, issued.text
    assert issued.model is not None
    token_id = issued.model.data.id
    token_value = issued.model.data.token

    # token works
    with ApiClient(settings=api_client.settings, token=token_value) as token_client:
        ok = token_client.list_accounts()
        assert ok.status_code == 200

        revoked = token_client.revoke_token(token_id)
        assert revoked.status_code == 204

        rejected = token_client.list_accounts()
        assert rejected.status_code == 401
        assert isinstance(rejected.json_body, dict)
        err = rejected.json_body
        assert isinstance(err, dict)
        assert err["message"]
        assert isinstance(err["errors"], dict)


def test_accounts_crud_and_filters(api_client: ApiClient) -> None:
    listed = api_client.list_accounts()
    assert listed.status_code == 200
    assert isinstance(listed.json_body, dict)
    list_body = assert_account_list_response(
        listed.json_body, fixture_path=fixture_path("accounts.json")
    )
    assert list_body.data
    first = list_body.data[0]

    got = api_client.get_account(first.id)
    assert got.status_code == 200
    assert got.model is not None
    assert got.model.data.id == first.id
    attrs = got.model.data.attributes
    assert isinstance(attrs.currency_decimal_places, int)
    assert isinstance(attrs.primary_currency_code, str)
    assert isinstance(attrs.primary_currency_name, str)
    assert isinstance(attrs.primary_currency_symbol, str)
    assert isinstance(attrs.primary_currency_decimal_places, int)

    created = api_client.create_account(
        CreateAccountRequest(
            name="pytest Test Account",
            type="asset",
            currency_code="JPY",
            active=True,
            include_net_worth=True,
            account_role="defaultAsset",
        )
    )
    assert created.status_code == 201
    assert created.model is not None
    created_id = created.model.data.id
    assert created.model.data.attributes.name == "pytest Test Account"
    assert created.model.data.attributes.type == "asset"
    assert created.model.data.attributes.currency_code == "JPY"

    updated = api_client.update_account(
        created_id,
        UpdateAccountRequest(name="pytest Updated Account", active=False),
    )
    assert updated.status_code == 200
    assert updated.model is not None
    assert updated.model.data.attributes.name == "pytest Updated Account"
    assert updated.model.data.attributes.active is False

    deleted = api_client.delete_account(created_id)
    assert deleted.status_code == 204

    missing = api_client.get_account(created_id)
    assert missing.status_code == 404
    assert_error_response(missing.json_body, fixture_path=fixture_path("auth.json"))

    paginated = api_client.list_accounts(page=1, limit=2)
    assert paginated.status_code == 200
    assert isinstance(paginated.json_body, dict)
    page_body = assert_account_list_response(
        paginated.json_body, fixture_path=fixture_path("accounts.json")
    )
    assert len(page_body.data) <= 2
    assert page_body.meta.pagination.per_page == 2
    assert_pagination_consistent(page_body.meta.pagination, len(page_body.data))

    filtered = api_client.list_accounts(account_type="asset")
    assert filtered.status_code == 200
    assert isinstance(filtered.json_body, dict)
    filtered_body = assert_account_list_response(
        filtered.json_body, fixture_path=fixture_path("accounts.json")
    )
    assert filtered_body.data
    assert all(item.attributes.type == "asset" for item in filtered_body.data)


def test_transactions_crud_and_filters(api_client: ApiClient) -> None:
    accounts = api_client.list_accounts(limit=1)
    assert accounts.status_code == 200
    assert accounts.model is not None
    assert accounts.model.data
    account_id = accounts.model.data[0].id

    listed = api_client.list_transactions()
    assert listed.status_code == 200
    assert isinstance(listed.json_body, dict)
    list_body = assert_transaction_list_response(
        listed.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert list_body.data
    first = list_body.data[0]

    got = api_client.get_transaction(first.id)
    assert got.status_code == 200
    assert got.model is not None
    assert got.model.data.id == first.id
    attrs = got.model.data.attributes
    assert isinstance(attrs.group_id, str)
    assert isinstance(attrs.user, str)
    assert isinstance(attrs.date, str)

    group_id = str(uuid.uuid4())
    created = api_client.create_transaction(
        CreateTransactionRequest(
            group_id=group_id,
            transaction_type="withdrawal",
            description="pytest test withdrawal",
            amount="1500.00",
            currency_code="JPY",
            date="2026-06-27T10:00:00Z",
            source_id=account_id,
            category_name="Testing",
            notes="Created by pytest compatibility test",
            reconciled=False,
        )
    )
    assert created.status_code == 201, created.text
    assert created.model is not None
    tx_id = created.model.data.id
    cattrs = created.model.data.attributes
    assert cattrs.description == "pytest test withdrawal"
    assert cattrs.amount == "1500.00"
    assert cattrs.type == "withdrawal"
    assert cattrs.group_id == group_id

    updated = api_client.update_transaction(
        tx_id,
        UpdateTransactionRequest(
            description="pytest updated withdrawal", amount="2000.00", reconciled=True
        ),
    )
    assert updated.status_code == 200
    assert updated.model is not None
    uattrs = updated.model.data.attributes
    assert uattrs.description == "pytest updated withdrawal"
    assert uattrs.amount == "2000.00"
    assert uattrs.reconciled is True

    deleted = api_client.delete_transaction(tx_id)
    assert deleted.status_code == 204

    missing = api_client.get_transaction(tx_id)
    assert missing.status_code == 404
    assert_error_response(missing.json_body, fixture_path=fixture_path("auth.json"))

    by_account = api_client.list_account_transactions(account_id)
    assert by_account.status_code == 200
    assert isinstance(by_account.json_body, dict)
    by_account_body = assert_transaction_list_response(
        by_account.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert_pagination_consistent(by_account_body.meta.pagination, len(by_account_body.data))

    paginated = api_client.list_transactions(page=1, limit=2)
    assert paginated.status_code == 200
    assert isinstance(paginated.json_body, dict)
    page_body = assert_transaction_list_response(
        paginated.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert len(page_body.data) <= 2
    assert_pagination_consistent(page_body.meta.pagination, len(page_body.data))

    filtered = api_client.list_transactions(transaction_type="withdrawal")
    assert filtered.status_code == 200
    assert isinstance(filtered.json_body, dict)
    filtered_body = assert_transaction_list_response(
        filtered.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert all(item.attributes.type == "withdrawal" for item in filtered_body.data)
