from __future__ import annotations

from functools import lru_cache
from pathlib import Path

from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict

REPO_ROOT = Path(__file__).resolve().parents[3]


class Settings(BaseSettings):
    """Runtime settings for compatibility tests.

    Values come from process environment first, then the repository-root `.env`.
    """

    model_config = SettingsConfigDict(
        env_file=(REPO_ROOT / ".env",),
        env_file_encoding="utf-8",
        extra="ignore",
        populate_by_name=True,
    )

    app_base_url: str = Field(default="http://localhost:3001", alias="APP_BASE_URL")
    bootstrap_key: str = Field(
        default="replace-me-with-long-random-bootstrap-secret",
        alias="BOOTSTRAP_KEY",
    )
    bootstrap_user_email: str = Field(
        default="bootstrap@utopia.local",
        alias="BOOTSTRAP_USER_EMAIL",
    )
    api_token: str | None = Field(default=None, alias="UTOPIA_API_TOKEN")

    @property
    def normalized_base_url(self) -> str:
        return self.app_base_url.rstrip("/")


@lru_cache(maxsize=1)
def get_settings() -> Settings:
    return Settings()


def reset_settings_cache() -> None:
    get_settings.cache_clear()
