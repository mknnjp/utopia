from __future__ import annotations

import os

import schemathesis
from schemathesis import Case, HookContext

from utopia_compat.auth import bootstrap_token, get_configured_token


@schemathesis.auth().apply_to(path_regex=r"^/api/v1/").skip_for(path="/api/v1/bootstrap/tokens")
class BearerAuth:
    def get(self, case: Case, ctx: object) -> str | None:
        # For invalid-auth checks Schemathesis may generate auth; return a real token.
        token = get_configured_token() or os.environ.get("UTOPIA_API_TOKEN")
        if token:
            return token.strip()
        return bootstrap_token()

    def set(self, case: Case, data: str, ctx: object) -> None:
        headers = dict(case.headers) if case.headers else {}
        headers["Authorization"] = f"Bearer {data}"
        if case.headers:
            case.headers.clear()
            case.headers.update(headers)
        else:
            case.headers = headers  # type: ignore[assignment]  # ty: ignore[invalid-assignment]


@schemathesis.hook
def before_call(context: HookContext, case: Case, **kwargs: object) -> None:
    """Ensure bootstrap endpoint uses configured bootstrap key when fuzzed path is excluded.

    The bootstrap operation is excluded via config, but keep this as a defensive guard.
    """
    if case.operation.path == "/api/v1/bootstrap/tokens":
        # Keep request as-is; bootstrap tests are covered by pytest flows.
        return

    # Remove explicit auth for /metrics (security: []) is handled by schema, but be defensive.
    if case.operation.path == "/metrics":
        headers = dict(case.headers) if case.headers else {}
        headers.pop("Authorization", None)
        if case.headers:
            case.headers.clear()
            case.headers.update(headers)
        else:
            case.headers = headers  # type: ignore[assignment]  # ty: ignore[invalid-assignment]


@schemathesis.hook
def map_headers(
    context: HookContext,
    headers: dict[str, object] | None,
) -> dict[str, object] | None:
    # Avoid non-ASCII/control header values that crash ASGI/HTTP stacks and are not API logic bugs.
    if not headers:
        return headers
    cleaned: dict[str, object] = {}
    for key, value in headers.items():
        if isinstance(value, str):
            try:
                value.encode("latin-1")
            except UnicodeEncodeError:
                value = "x"
        cleaned[key] = value
    return cleaned
