"""Minimal OpenAI-compatible HTTP client for local llama.cpp server (127.0.0.1 only)."""

from __future__ import annotations

import json
import os
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from typing import Any

from .config import AppConfig


class LlmUnavailableError(RuntimeError):
    """Raised when the local llama.cpp server cannot be reached or fails."""


@dataclass(frozen=True)
class LlmResponse:
    content: str
    latency_ms: float
    prompt_tokens: int | None
    completion_tokens: int | None


class LocalLlmClient:
    def __init__(self, config: AppConfig) -> None:
        self.config = config
        self.srv = config.llm_server

    def _headers(self) -> dict[str, str]:
        headers = {"Content-Type": "application/json"}
        token = os.environ.get(self.srv.token_env_var, "").strip()
        if token:
            headers["Authorization"] = f"Bearer {token}"
        return headers

    def chat(self, messages: list[dict[str, str]], timeout: float | None = None) -> LlmResponse:
        payload: dict[str, Any] = {
            "model": self.config.model_tier.model_id,
            "messages": messages,
            "temperature": self.srv.temperature,
            "max_tokens": self.srv.max_tokens,
            "stream": False,
        }
        # Hint for llama.cpp / Qwen3.5 thinking toggle when supported.
        if not self.config.model_tier.thinking_enabled:
            payload["chat_template_kwargs"] = {"enable_thinking": False}

        body = json.dumps(payload).encode("utf-8")
        req = urllib.request.Request(
            url=self.srv.url,
            data=body,
            headers=self._headers(),
            method="POST",
        )
        t0 = time.perf_counter()
        try:
            with urllib.request.urlopen(req, timeout=timeout or self.srv.timeout_seconds) as resp:
                raw = resp.read().decode("utf-8")
        except urllib.error.URLError as exc:
            raise LlmUnavailableError(
                f"Local LLM server unreachable at {self.srv.url}: {exc.reason}"
            ) from exc
        except TimeoutError as exc:
            raise LlmUnavailableError(f"Local LLM server timed out after {self.srv.timeout_seconds}s") from exc

        elapsed_ms = round((time.perf_counter() - t0) * 1000.0, 2)
        try:
            data = json.loads(raw)
            content = str(data["choices"][0]["message"]["content"])
        except (KeyError, IndexError, TypeError, json.JSONDecodeError) as exc:
            raise LlmUnavailableError(f"Malformed response from local LLM server: {exc}") from exc

        usage = data.get("usage") if isinstance(data, dict) else {}
        return LlmResponse(
            content=content,
            latency_ms=elapsed_ms,
            prompt_tokens=usage.get("prompt_tokens") if isinstance(usage, dict) else None,
            completion_tokens=usage.get("completion_tokens") if isinstance(usage, dict) else None,
        )
