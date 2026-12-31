from __future__ import annotations

import os
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

import pytest

from utopia_compat.client import ApiClient
from utopia_compat.config import Settings, get_settings, reset_settings_cache
from utopia_compat.models import TokenIssuanceResponse

REPO_ROOT = Path(__file__).resolve().parents[2]
FIXTURES_DIR = REPO_ROOT / "compatibility-tests" / "fixtures"


@dataclass(slots=True)
class BootstrappedContext:
    settings: Settings
    token: str
    token_id: str
    issuance: TokenIssuanceResponse


@pytest.fixture(scope="session")
def settings() -> Settings:
    reset_settings_cache()
    return get_settings()


@pytest.fixture(scope="session")
def bootstrap_context(settings: Settings) -> Iterator[BootstrappedContext]:
    """Bootstrap once per test session.

    If UTOPIA_API_TOKEN is already present (e.g. CI after explicit bootstrap step),
    use it and fetch token metadata via an authenticated call is not possible; instead
    issue a separate token for revocation tests through /api/v1/tokens.
    """
    configured = os.environ.get("UTOPIA_API_TOKEN")
    with ApiClient(settings=settings) as client:
        if configured:
            client.token = configured.strip()
            about = client.about_user()
            assert about.status_code == 200, about.text
            # No bootstrap issuance payload available; issue a token for metadata.
            issued = client.issue_token(label="pytest-session")
            assert issued.status_code == 200, issued.text
            assert issued.model is not None
            client.token = configured.strip()
            yield BootstrappedContext(
                settings=settings,
                token=configured.strip(),
                token_id=issued.model.data.id,
                issuance=issued.model,
            )
            return

        issued = client.bootstrap_issue_token(label="pytest-bootstrap")
        assert issued.status_code == 200, issued.text
        assert issued.model is not None
        token = issued.model.data.token
        yield BootstrappedContext(
            settings=settings,
            token=token,
            token_id=issued.model.data.id,
            issuance=issued.model,
        )


@pytest.fixture(scope="session")
def api_client(settings: Settings, bootstrap_context: BootstrappedContext) -> Iterator[ApiClient]:
    with ApiClient(settings=settings, token=bootstrap_context.token) as client:
        yield client


@pytest.fixture(scope="session")
def anon_client(settings: Settings) -> Iterator[ApiClient]:
    with ApiClient(settings=settings, token=None) as client:
        yield client


def fixture_path(name: str) -> Path:
    return FIXTURES_DIR / name
