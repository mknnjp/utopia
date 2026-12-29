from __future__ import annotations

import argparse
import sys

from utopia_compat.auth import TokenBootstrapError, bootstrap_token, get_configured_token
from utopia_compat.config import get_settings


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Issue or resolve a Utopia API token for compatibility tests."
    )
    parser.add_argument("--format", choices=["env", "raw"], default="env")
    args = parser.parse_args(argv)

    settings = get_settings()
    try:
        token = get_configured_token(settings) or bootstrap_token(settings)
    except TokenBootstrapError as exc:
        print(str(exc), file=sys.stderr)
        return 1

    if args.format == "raw":
        print(token)
    else:
        print(f"UTOPIA_API_TOKEN={token}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
