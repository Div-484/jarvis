"""Interactive CLI entrypoint for JARVIS Phase 0."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from .agent import JarvisAgent
from .audit import AuditLogger
from .config import ConfigError, load_config
from .llm_client import LocalLlmClient
from .memory import MemoryError, MemoryStore
from .permissions import PermissionGate
from .tools import ToolRegistry


def _cli_approval(tool_name: str, level: str, action_summary: str, channel: str) -> bool:
    print(f"\n[APPROVAL REQUIRED] level={level} channel={channel}")
    print(f"  Action: {action_summary}")
    try:
        ans = input("  Approve? (yes/no): ").strip().lower()
    except (EOFError, KeyboardInterrupt):
        return False
    return ans in {"y", "yes"}


def build_agent(root_dir: Path, tier: str | None = None, auto_approve: bool = False) -> tuple[JarvisAgent, MemoryStore]:
    cfg = load_config(root_dir, override_tier=tier)
    memory = MemoryStore(cfg.db_path)
    audit = AuditLogger(cfg.audit_log_path)
    tools = ToolRegistry(cfg, memory)
    approver = (lambda *_: True) if auto_approve else _cli_approval
    gate = PermissionGate(cfg, approval_cb=approver)
    llm = LocalLlmClient(cfg)
    return JarvisAgent(cfg, tools, gate, audit, llm), memory


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="JARVIS Phase 0 CLI Prototype (offline-first)")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--tier", type=str, default=None, help="Override active tier from config/models.json")
    parser.add_argument("--once", type=str, default=None, help="Run a single command and exit")
    parser.add_argument("--channel", choices=["text", "voice"], default="text")
    args = parser.parse_args(argv)

    try:
        agent, memory = build_agent(args.root, tier=args.tier)
    except (ConfigError, MemoryError) as exc:
        print(f"[STARTUP ERROR] {exc}", file=sys.stderr)
        return 1

    try:
        if args.once is not None:
            res = agent.handle(args.once, input_channel=args.channel)
            print(f"[{res.status} | {res.source} | router={res.router_latency_ms}ms] {res.reply}")
            return 0 if res.status in {"ok", "clarify"} else 2

        tier = agent.config.model_tier
        print(f"JARVIS Phase 0 CLI | Tier: {tier.tier_id} ({tier.model_id}) | Offline-only: {agent.config.offline_only}")
        print("Type a command, or 'exit' / 'quit' to stop.")
        while True:
            try:
                line = input("\nyou> ").strip()
            except (EOFError, KeyboardInterrupt):
                print("\nStopping.")
                break
            if line.lower() in {"exit", "quit", "/stop"}:
                break
            res = agent.handle(line, input_channel=args.channel)
            print(f"jarvis [{res.status}|{res.source}|{res.router_latency_ms}ms]> {res.reply}")
    finally:
        memory.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
