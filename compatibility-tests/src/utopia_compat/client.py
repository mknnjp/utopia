from __future__ import annotations

from dataclasses import dataclass
from typing import Self

import httpx
from pydantic import BaseModel

from utopia_compat.config import Settings, get_settings
from utopia_compat.models import (
    AboutResponse,
    AboutUserResponse,
    AccountListResponse,
    AccountSingleResponse,
    CreateAccountRequest,
    CreateTransactionRequest,
    CurrencyListResponse,
    FireflyErrorResponse,
    TokenIssuanceResponse,
    TokenRequest,
    TransactionListResponse,
    TransactionSingleResponse,
    UpdateAccountRequest,
    UpdateTransactionRequest,
)


@dataclass(slots=True)
class ApiResponse[T]:
    status_code: int
    headers: httpx.Headers
    text: str
    json_body: object
    model: T | None


class ApiClient:
    def __init__(
        self,
        *,
        settings: Settings | None = None,
        token: str | None = None,
        client: httpx.Client | None = None,
    ) -> None:
        self.settings = settings or get_settings()
        self._owns_client = client is None
        self._client = client or httpx.Client(
            base_url=self.settings.normalized_base_url,
            timeout=30.0,
            headers={"Accept": "application/json"},
        )
        self.token = token

    def close(self) -> None:
        if self._owns_client:
            self._client.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, exc_type: object, exc: object, tb: object) -> None:
        self.close()

    @property
    def auth_headers(self) -> dict[str, str]:
        if not self.token:
            return {}
        return {"Authorization": f"Bearer {self.token}"}

    def request(
        self,
        method: str,
        path: str,
        *,
        headers: dict[str, str] | None = None,
        params: dict[str, str | int] | None = None,
        json: object = None,
        content: bytes | str | None = None,
    ) -> httpx.Response:
        merged_headers = dict(headers or {})
        return self._client.request(
            method,
            path,
            headers=merged_headers,
            params=params,
            json=json,
            content=content,
        )

    def request_json(
        self,
        method: str,
        path: str,
        *,
        headers: dict[str, str] | None = None,
        params: dict[str, str | int] | None = None,
        json: object = None,
    ) -> ApiResponse[object]:
        response = self.request(method, path, headers=headers, params=params, json=json)
        return self._response_any(response)

    def _response_any(self, response: httpx.Response) -> ApiResponse[object]:
        body: object
        try:
            body = response.json()
        except ValueError:
            body = None
        return ApiResponse(
            status_code=response.status_code,
            headers=response.headers,
            text=response.text,
            json_body=body,
            model=body,
        )

    def _response_model[T: BaseModel](
        self, response: httpx.Response, model_type: type[T]
    ) -> ApiResponse[T]:
        base = self._response_any(response)
        parsed: T | None = None
        if 200 <= base.status_code < 300 and base.json_body is not None:
            parsed = model_type.model_validate(base.json_body)
        return ApiResponse(
            status_code=base.status_code,
            headers=base.headers,
            text=base.text,
            json_body=base.json_body,
            model=parsed,
        )

    def bootstrap_issue_token(
        self, *, label: str, bootstrap_key: str | None = None
    ) -> ApiResponse[TokenIssuanceResponse]:
        key = bootstrap_key if bootstrap_key is not None else self.settings.bootstrap_key
        response = self.request(
            "POST",
            "/api/v1/bootstrap/tokens",
            headers={"X-Bootstrap-Key": key, "Content-Type": "application/json"},
            json=TokenRequest(label=label).model_dump(),
        )
        return self._response_model(response, TokenIssuanceResponse)

    def issue_token(self, *, label: str) -> ApiResponse[TokenIssuanceResponse]:
        response = self.request(
            "POST",
            "/api/v1/tokens",
            headers={**self.auth_headers, "Content-Type": "application/json"},
            json=TokenRequest(label=label).model_dump(),
        )
        return self._response_model(response, TokenIssuanceResponse)

    def revoke_token(self, token_id: int) -> ApiResponse[object]:
        response = self.request(
            "DELETE",
            f"/api/v1/tokens/{token_id}",
            headers=self.auth_headers,
        )
        return self._response_any(response)

    def list_accounts(
        self,
        *,
        page: int | None = None,
        limit: int | None = None,
        account_type: str | None = None,
    ) -> ApiResponse[AccountListResponse]:
        params: dict[str, str | int] = {}
        if page is not None:
            params["page"] = page
        if limit is not None:
            params["limit"] = limit
        if account_type is not None:
            params["account_type"] = account_type
        response = self.request(
            "GET", "/api/v1/accounts", headers=self.auth_headers, params=params or None
        )
        return self._response_model(response, AccountListResponse)

    def get_account(self, account_id: int) -> ApiResponse[AccountSingleResponse]:
        response = self.request("GET", f"/api/v1/accounts/{account_id}", headers=self.auth_headers)
        return self._response_model(response, AccountSingleResponse)

    def create_account(self, payload: CreateAccountRequest) -> ApiResponse[AccountSingleResponse]:
        response = self.request(
            "POST",
            "/api/v1/accounts",
            headers={**self.auth_headers, "Content-Type": "application/json"},
            json=payload.model_dump(exclude_none=True),
        )
        return self._response_model(response, AccountSingleResponse)

    def update_account(
        self, account_id: int, payload: UpdateAccountRequest
    ) -> ApiResponse[AccountSingleResponse]:
        response = self.request(
            "PUT",
            f"/api/v1/accounts/{account_id}",
            headers={**self.auth_headers, "Content-Type": "application/json"},
            json=payload.model_dump(exclude_none=True),
        )
        return self._response_model(response, AccountSingleResponse)

    def delete_account(self, account_id: int) -> ApiResponse[object]:
        response = self.request(
            "DELETE", f"/api/v1/accounts/{account_id}", headers=self.auth_headers
        )
        return self._response_any(response)

    def list_transactions(
        self,
        *,
        page: int | None = None,
        limit: int | None = None,
        source_id: int | None = None,
        destination_id: int | None = None,
    ) -> ApiResponse[TransactionListResponse]:
        params: dict[str, str | int] = {}
        if page is not None:
            params["page"] = page
        if limit is not None:
            params["limit"] = limit
        if source_id is not None:
            params["source_id"] = source_id
        if destination_id is not None:
            params["destination_id"] = destination_id
        response = self.request(
            "GET", "/api/v1/transactions", headers=self.auth_headers, params=params or None
        )
        return self._response_model(response, TransactionListResponse)

    def get_transaction(self, transaction_id: int) -> ApiResponse[TransactionSingleResponse]:
        response = self.request(
            "GET", f"/api/v1/transactions/{transaction_id}", headers=self.auth_headers
        )
        return self._response_model(response, TransactionSingleResponse)

    def create_transaction(
        self, payload: CreateTransactionRequest
    ) -> ApiResponse[TransactionSingleResponse]:
        response = self.request(
            "POST",
            "/api/v1/transactions",
            headers={**self.auth_headers, "Content-Type": "application/json"},
            json=payload.model_dump(exclude_none=True),
        )
        return self._response_model(response, TransactionSingleResponse)

    def update_transaction(
        self, transaction_id: int, payload: UpdateTransactionRequest
    ) -> ApiResponse[TransactionSingleResponse]:
        response = self.request(
            "PUT",
            f"/api/v1/transactions/{transaction_id}",
            headers={**self.auth_headers, "Content-Type": "application/json"},
            json=payload.model_dump(exclude_none=True),
        )
        return self._response_model(response, TransactionSingleResponse)

    def delete_transaction(self, transaction_id: int) -> ApiResponse[object]:
        response = self.request(
            "DELETE", f"/api/v1/transactions/{transaction_id}", headers=self.auth_headers
        )
        return self._response_any(response)

    def list_account_transactions(
        self, account_id: int, *, page: int | None = None, limit: int | None = None
    ) -> ApiResponse[TransactionListResponse]:
        params: dict[str, str | int] = {}
        if page is not None:
            params["page"] = page
        if limit is not None:
            params["limit"] = limit
        response = self.request(
            "GET",
            f"/api/v1/accounts/{account_id}/transactions",
            headers=self.auth_headers,
            params=params or None,
        )
        return self._response_model(response, TransactionListResponse)

    def about(self) -> ApiResponse[AboutResponse]:
        response = self.request("GET", "/api/v1/about", headers=self.auth_headers)
        return self._response_model(response, AboutResponse)

    def about_user(self) -> ApiResponse[AboutUserResponse]:
        response = self.request("GET", "/api/v1/about/user", headers=self.auth_headers)
        return self._response_model(response, AboutUserResponse)

    def currencies(self) -> ApiResponse[CurrencyListResponse]:
        response = self.request("GET", "/api/v1/currencies", headers=self.auth_headers)
        return self._response_model(response, CurrencyListResponse)

    def parse_error(self, response: ApiResponse[object]) -> FireflyErrorResponse | None:
        if response.json_body is None:
            return None
        try:
            return FireflyErrorResponse.model_validate(response.json_body)
        except Exception:
            return None
