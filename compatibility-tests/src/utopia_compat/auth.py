from __future__ import annotations

import os
import threading
from dataclasses import dataclass

import httpx

from utopia_compat.config import Settings, get_settings


class TokenBootstrapError(RuntimeError):
    """Raised when the compatibility suite cannot obtain an API token."""


@dataclass(slots=True)
class TokenState:
    token: str | None = None
    source: str | None = None


_state = TokenState()
_lock = threading.Lock()


def reset_token_state() -> None:
    with _lock:
        _state.token = None
        _state.source = None


def get_configured_token(settings: Settings | None = None) -> str | None:
    cfg = settings or get_settings()
    token = cfg.api_token or os.environ.get("UTOPIA_API_TOKEN")
    if token:
        return token.strip()
    return None


def bootstrap_token(settings: Settings | None = None) -> str:
    """Issue a bootstrap token once and cache it for the current process."""
    cfg = settings or get_settings()
    configured = get_configured_token(cfg)
    if configured:
        with _lock:
            _state.token = configured
            _state.source = "env"
        return configured

    with _lock:
        if _state.token:
            return _state.token

        response = httpx.post(
            f"{cfg.normalized_base_url}/api/v1/bootstrap/tokens",
            headers={
                "Content-Type": "application/json",
                "Accept": "application/json",
                "X-Bootstrap-Key": cfg.bootstrap_key,
            },
            json={"label": "schemathesis-compat"},
            timeout=30.0,
        )

        if response.status_code != 200:
            message = _bootstrap_error_hint(response, cfg)
            raise TokenBootstrapError(message)

        body = response.json()
        data = body.get("data")
        if not isinstance(data, dict):
            raise TokenBootstrapError("Bootstrap token response did not contain a `data` object.")
        token = data.get("token")
        if not isinstance(token, str) or not token:
            raise TokenBootstrapError("Bootstrap token response did not contain `data.token`.")

        _state.token = token
        _state.source = "bootstrap"
        return token


def _bootstrap_error_hint(response: httpx.Response, settings: Settings) -> str:
    body_text = response.text
    hint = (
        f"Failed to bootstrap token (HTTP {response.status_code}) at "
        f"{settings.normalized_base_url}/api/v1/bootstrap/tokens: {body_text}\n"
        "The bootstrap key is single-use per seeded database. "
        "If the database was already bootstrapped, re-seed it and retry, or set "
        "UTOPIA_API_TOKEN to an existing valid token."
    )
    if response.status_code == 401 and "bootstrap_key_already_used" in body_text:
        hint += (
            "\nDetected `bootstrap_key_already_used`. Re-run seed (bun run scripts/seed/index.ts) "
            "before issuing a new bootstrap token."
        )
    if response.status_code == 429:
        hint += (
            "\nDetected rate limiting on bootstrap endpoint; wait for the retry window or re-seed."
        )
    return hint
