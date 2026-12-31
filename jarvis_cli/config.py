"""Configuration loader and validator for JARVIS Phase 0."""

from __future__ import annotations

import ipaddress
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any


class ConfigError(ValueError):
    """Raised when JARVIS configuration is invalid or unsafe."""


def _is_loopback_host(host: str) -> bool:
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False


@dataclass(frozen=True)
class ModelTier:
    tier_id: str
    label: str
    min_total_ram_gb: float
    model_id: str
    family: str
    file_name: str
    approx_download_gb: float
    context_length: int
    thinking_enabled: bool
    stt_model: str
    tts_backend: str
    keep_alive_seconds: int
    license: str
    sha256: str | None
    download_url: str | None


@dataclass(frozen=True)
class LlmServerConfig:
    host: str
    port: int
    path: str
    timeout_seconds: float
    token_env_var: str
    temperature: float
    max_tokens: int

    @property
    def url(self) -> str:
        return f"http://{self.host}:{self.port}{self.path}"


@dataclass(frozen=True)
class AppConfig:
    root_dir: Path
    active_tier: str
    offline_only: bool
    llm_server: LlmServerConfig
    max_steps: int
    max_repair_attempts: int
    router_target_ms: float
    db_path: Path
    audit_log_path: Path
    allowed_search_dirs: tuple[Path, ...]
    max_search_results: int
    max_file_read_bytes: int
    auto_allow: frozenset[str]
    require_approval: frozenset[str]
    disabled: frozenset[str]
    allow_voice_approval_for_destructive: bool
    model_tier: ModelTier
    raw_models: dict[str, ModelTier]


def _resolve_under_root(root_dir: Path, raw_path: str) -> Path:
    p = Path(raw_path)
    if not p.is_absolute():
        p = root_dir / p
    return p.resolve()


def _load_json(path: Path) -> dict[str, Any]:
    if not path.exists():
        raise ConfigError(f"Missing config file: {path}")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise ConfigError(f"Invalid JSON in {path}: {exc}") from exc
    if not isinstance(data, dict):
        raise ConfigError(f"Config root must be a JSON object: {path}")
    return data


def load_config(
    root_dir: Path,
    app_config_path: Path | None = None,
    models_config_path: Path | None = None,
    override_tier: str | None = None,
) -> AppConfig:
    root_dir = root_dir.resolve()
    app_data = _load_json(app_config_path or (root_dir / "config" / "app.json"))
    models_data = _load_json(models_config_path or (root_dir / "config" / "models.json"))

    tiers_raw = models_data.get("tiers")
    if not isinstance(tiers_raw, dict) or not tiers_raw:
        raise ConfigError("models.json must define a non-empty 'tiers' object.")

    parsed_tiers: dict[str, ModelTier] = {}
    for tier_id, info in tiers_raw.items():
        if not isinstance(info, dict):
            raise ConfigError(f"Tier '{tier_id}' must be an object.")
        parsed_tiers[tier_id] = ModelTier(
            tier_id=tier_id,
            label=str(info["label"]),
            min_total_ram_gb=float(info["min_total_ram_gb"]),
            model_id=str(info["model_id"]),
            family=str(info["family"]),
            file_name=str(info["file_name"]),
            approx_download_gb=float(info["approx_download_gb"]),
            context_length=int(info["context_length"]),
            thinking_enabled=bool(info["thinking_enabled"]),
            stt_model=str(info["stt_model"]),
            tts_backend=str(info["tts_backend"]),
            keep_alive_seconds=int(info["keep_alive_seconds"]),
            license=str(info["license"]),
            sha256=info.get("sha256"),
            download_url=info.get("download_url"),
        )

    active_tier = override_tier or str(app_data.get("active_tier", "tier_1"))
    if active_tier not in parsed_tiers:
        raise ConfigError(f"Unknown active_tier '{active_tier}'. Available: {sorted(parsed_tiers)}")

    offline_only = bool(app_data.get("offline_only", True))
    srv = app_data.get("llm_server", {})
    host = str(srv.get("host", "127.0.0.1"))
    if offline_only and not _is_loopback_host(host):
        raise ConfigError(
            f"Refusing non-loopback llm_server.host '{host}' while offline_only=true."
        )

    port = int(srv.get("port", 8080))
    if not (1 <= port <= 65535):
        raise ConfigError(f"Invalid llm_server.port: {port}")

    agent = app_data.get("agent", {})
    storage = app_data.get("storage", {})
    perms = app_data.get("permissions", {})

    allowed_dirs = tuple(
        _resolve_under_root(root_dir, d) for d in storage.get("allowed_search_dirs", ["workspace"])
    )
    if not allowed_dirs:
        raise ConfigError("storage.allowed_search_dirs must not be empty.")

    return AppConfig(
        root_dir=root_dir,
        active_tier=active_tier,
        offline_only=offline_only,
        llm_server=LlmServerConfig(
            host=host,
            port=port,
            path=str(srv.get("path", "/v1/chat/completions")),
            timeout_seconds=float(srv.get("timeout_seconds", 30)),
            token_env_var=str(srv.get("token_env_var", "JARVIS_LLM_TOKEN")),
            temperature=float(srv.get("temperature", 0.1)),
            max_tokens=int(srv.get("max_tokens", 512)),
        ),
        max_steps=max(1, int(agent.get("max_steps", 4))),
        max_repair_attempts=max(0, int(agent.get("max_repair_attempts", 1))),
        router_target_ms=float(agent.get("router_target_ms", 300)),
        db_path=_resolve_under_root(root_dir, str(storage.get("db_path", "data/jarvis.db"))),
        audit_log_path=_resolve_under_root(
            root_dir, str(storage.get("audit_log_path", "logs/audit.jsonl"))
        ),
        allowed_search_dirs=allowed_dirs,
        max_search_results=max(1, int(storage.get("max_search_results", 20))),
        max_file_read_bytes=max(1024, int(storage.get("max_file_read_bytes", 65536))),
        auto_allow=frozenset(str(x) for x in perms.get("auto_allow", ["read", "navigate"])),
        require_approval=frozenset(
            str(x) for x in perms.get("require_approval", ["write", "execute", "sensitive"])
        ),
        disabled=frozenset(str(x) for x in perms.get("disabled", ["external"])),
        allow_voice_approval_for_destructive=bool(
            perms.get("allow_voice_approval_for_destructive", False)
        ),
        model_tier=parsed_tiers[active_tier],
        raw_models=parsed_tiers,
    )
