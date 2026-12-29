from __future__ import annotations

from pathlib import Path

import pytest
import schemathesis

from utopia_compat.config import get_settings

# Import hooks so global auth/filter hooks are registered when running under pytest.
import utopia_compat.hooks as _hooks  # pyright: ignore[reportUnusedImport]

_ = _hooks

REPO_ROOT = Path(__file__).resolve().parents[2]
schema = schemathesis.openapi.from_path(REPO_ROOT / "openapi.yaml")
schema.config.output.sanitization.enabled = False


@pytest.mark.contract
@schema.include(  # pyright: ignore[reportUntypedFunctionDecorator]
    path_regex=(
        r"^/api/v1/(accounts|transactions|about|currencies|tokens|accounts/.+/transactions)$|"
        r"^/api/v1/(accounts|transactions|tokens)/[^/]+$"
    )
).parametrize()
def test_openapi_contract(case: schemathesis.Case) -> None:
    case.call_and_validate(base_url=get_settings().normalized_base_url)
