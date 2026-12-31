from __future__ import annotations

import uuid
from decimal import Decimal

from conftest import BootstrappedContext, fixture_path

from utopia_compat.checks import (
    assert_account_list_response,
    assert_account_single_response,
    assert_error_response,
    assert_pagination_consistent,
    assert_token_issuance_response,
    assert_transaction_list_response,
    assert_transaction_single_response,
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
    assert_token_issuance_response(issuance.model_dump(), fixture_path=fixture_path("auth.json"))
    data = issuance.data
    assert isinstance(data.id, int)
    assert data.id >= 1
    assert data.label
    assert data.token
    assert data.status == "Active"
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
    assert "unauthenticated" in parsed.message.lower()


def test_invalid_bootstrap_key_rejected(anon_client: ApiClient) -> None:
    response = anon_client.bootstrap_issue_token(
        label="invalid-key-test", bootstrap_key="invalid-key-12345"
    )
    assert response.status_code == 401
    parsed = assert_error_response(response.json_body, fixture_path=fixture_path("auth.json"))
    assert "bootstrap key" in parsed.message.lower()
    assert "invalid" in parsed.message.lower()


def test_bootstrap_key_reuse_rejected(
    anon_client: ApiClient,
    bootstrap_context: BootstrappedContext,
) -> None:
    # bootstrap_context already consumed the key once for this seeded DB.
    response = anon_client.bootstrap_issue_token(
        label="reuse-test", bootstrap_key=bootstrap_context.settings.bootstrap_key
    )
    assert response.status_code == 409
    parsed = assert_error_response(response.json_body, fixture_path=fixture_path("auth.json"))
    assert "already been used" in parsed.message.lower()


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
        parsed = assert_error_response(rejected.json_body, fixture_path=fixture_path("auth.json"))
        assert "unauthenticated" in parsed.message.lower()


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
    assert_account_single_response(got.json_body, fixture_path=fixture_path("accounts.json"))
    assert got.model.data.id == first.id
    assert isinstance(got.model.data.user_id, int)
    assert got.model.data.account_type
    assert got.model.data.currency_code

    created = api_client.create_account(
        CreateAccountRequest(
            name="pytest Test Account",
            account_type="asset",
            currency_code="JPY",
            opening_balance="1234.50",
            active=True,
            include_net_worth=True,
            account_role="defaultAsset",
        )
    )
    assert created.status_code == 200
    assert created.model is not None
    assert_account_single_response(created.json_body, fixture_path=fixture_path("accounts.json"))
    created_id = created.model.data.id
    assert created.model.data.name == "pytest Test Account"
    assert created.model.data.account_type == "asset"
    assert created.model.data.currency_code == "JPY"
    assert Decimal(created.model.data.current_balance) == Decimal("1234.50")
    assert Decimal(created.model.data.initial_balance) == Decimal("1234.50")
    assert created.model.data.active is True
    assert created.model.data.include_net_worth is True

    updated = api_client.update_account(
        created_id,
        UpdateAccountRequest(name="pytest Updated Account", active=False),
    )
    assert updated.status_code == 200
    assert updated.model is not None
    assert updated.model.data.name == "pytest Updated Account"
    assert updated.model.data.active is False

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
    assert page_body.current_page == 1
    assert page_body.per_page == 2
    assert_pagination_consistent(page_body, len(page_body.data))

    filtered = api_client.list_accounts(account_type="asset")
    assert filtered.status_code == 200
    assert isinstance(filtered.json_body, dict)
    filtered_body = assert_account_list_response(
        filtered.json_body, fixture_path=fixture_path("accounts.json")
    )
    assert filtered_body.data
    assert all(item.account_type == "asset" for item in filtered_body.data)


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
    assert_transaction_single_response(
        got.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert got.model.data.id == first.id
    assert isinstance(got.model.data.user_id, int)
    assert got.model.data.group_id
    assert got.model.data.date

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
        )
    )
    assert created.status_code == 200, created.text
    assert created.model is not None
    assert_transaction_single_response(
        created.json_body, fixture_path=fixture_path("transactions.json")
    )
    tx_id = created.model.data.id
    assert created.model.data.description == "pytest test withdrawal"
    assert Decimal(created.model.data.amount) == Decimal("1500.00")
    assert created.model.data.transaction_type == "withdrawal"
    assert created.model.data.group_id == group_id
    assert created.model.data.source_id == account_id
    assert created.model.data.reconciled is False

    updated = api_client.update_transaction(
        tx_id,
        UpdateTransactionRequest(
            description="pytest updated withdrawal", amount="2000.00", reconciled=True
        ),
    )
    assert updated.status_code == 200
    assert updated.model is not None
    assert updated.model.data.description == "pytest updated withdrawal"
    assert Decimal(updated.model.data.amount) == Decimal("2000.00")
    assert updated.model.data.reconciled is True

    filtered = api_client.list_transactions(source_id=account_id)
    assert filtered.status_code == 200
    assert isinstance(filtered.json_body, dict)
    filtered_body = assert_transaction_list_response(
        filtered.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert filtered_body.data
    assert all(item.source_id == account_id for item in filtered_body.data)
    assert any(item.id == tx_id for item in filtered_body.data)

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
    assert_pagination_consistent(by_account_body, len(by_account_body.data))
    assert all(
        item.source_id == account_id or item.destination_id == account_id
        for item in by_account_body.data
    )

    paginated = api_client.list_transactions(page=1, limit=2)
    assert paginated.status_code == 200
    assert isinstance(paginated.json_body, dict)
    page_body = assert_transaction_list_response(
        paginated.json_body, fixture_path=fixture_path("transactions.json")
    )
    assert len(page_body.data) <= 2
    assert page_body.current_page == 1
    assert page_body.per_page == 2
    assert_pagination_consistent(page_body, len(page_body.data))
