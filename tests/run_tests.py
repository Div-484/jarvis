"""Phase 0 verification suite: unit tests, safety tests, failure tests, 110-command accuracy & latency/RAM."""

from __future__ import annotations

import json
import os
import resource
import shutil
import statistics
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from jarvis_cli.agent import JarvisAgent
from jarvis_cli.audit import AuditLogger
from jarvis_cli.config import ConfigError, load_config
from jarvis_cli.llm_client import LlmResponse, LlmUnavailableError, LocalLlmClient
from jarvis_cli.memory import MemoryError, MemoryStore
from jarvis_cli.permissions import PermissionGate
from jarvis_cli.router import route_command
from jarvis_cli.tools import (
    ToolRegistry,
    ToolValidationError,
    convert_units,
    get_system_info,
    safe_calculate,
    search_allowed_files,
)


def _make_temp_project(tmpdir: str) -> Path:
    root = Path(tmpdir)
    (root / "config").mkdir()
    (root / "workspace" / "sub").mkdir(parents=True)
    (root / "data").mkdir()
    (root / "logs").mkdir()
    shutil.copy2(ROOT / "config" / "models.json", root / "config" / "models.json")
    shutil.copy2(ROOT / "config" / "app.json", root / "config" / "app.json")
    (root / "workspace" / "report_2026.txt").write_text("quarterly report", encoding="utf-8")
    (root / "workspace" / "sub" / "notes_alpha.md").write_text("alpha", encoding="utf-8")
    return root


class MockLlmClient(LocalLlmClient):
    def __init__(self, responses: list[str | Exception]) -> None:
        self._responses = list(responses)
        self.calls = 0

    def chat(self, messages: list[dict[str, str]], timeout: float | None = None) -> LlmResponse:
        idx = self.calls
        self.calls += 1
        item = self._responses[idx]
        if isinstance(item, Exception):
            raise item
        return LlmResponse(content=item, latency_ms=1.5, prompt_tokens=10, completion_tokens=10)


class Phase0Tests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.proj = _make_temp_project(self._tmp.name)
        self.cfg = load_config(self.proj)
        self.memory = MemoryStore(self.cfg.db_path)
        self.audit = AuditLogger(self.cfg.audit_log_path)
        self.tools = ToolRegistry(self.cfg, self.memory)

    def tearDown(self) -> None:
        self.memory.close()
        self._tmp.cleanup()

    # --- Config ---
    def test_config_blocks_non_loopback_when_offline(self) -> None:
        app_path = self.proj / "config" / "app.json"
        data = json.loads(app_path.read_text(encoding="utf-8"))
        data["llm_server"]["host"] = "0.0.0.0"
        app_path.write_text(json.dumps(data), encoding="utf-8")
        with self.assertRaises(ConfigError):
            load_config(self.proj)

    def test_config_rejects_unknown_tier(self) -> None:
        with self.assertRaises(ConfigError):
            load_config(self.proj, override_tier="tier_99")

    # --- Calculator ---
    def test_calculator_exact_and_blocks_code(self) -> None:
        self.assertEqual(safe_calculate("(15 * 4) - 8")["result"], 52)
        self.assertEqual(safe_calculate("2^10")["result"], 1024)
        self.assertEqual(safe_calculate("sqrt(169)")["result"], 13)
        self.assertEqual(safe_calculate("(15 / 100) * 2400")["result"], 360)
        with self.assertRaises(ToolValidationError):
            safe_calculate("__import__('os').system('echo hacked')")
        with self.assertRaises(ToolValidationError):
            safe_calculate("1 / 0")
        with self.assertRaises(ToolValidationError):
            safe_calculate("999999999 ** 999")

    # --- Unit converter ---
    def test_unit_conversion_and_mismatch(self) -> None:
        self.assertAlmostEqual(convert_units(100, "c", "f")["result"], 212.0, places=3)
        self.assertAlmostEqual(convert_units(1, "km", "m")["result"], 1000.0, places=3)
        self.assertAlmostEqual(convert_units(2.5, "gb", "mb")["result"], 2500.0, places=3)
        with self.assertRaises(ToolValidationError):
            convert_units(5, "km", "kg")

    # --- System info ---
    def test_system_info_fields(self) -> None:
        info = get_system_info(self.proj)
        self.assertIn("os", info)
        self.assertGreater(info["disk_total_gb"], 0)
        self.assertGreaterEqual(info["disk_free_gb"], 0)

    # --- Sandboxed file search ---
    def test_file_search_sandbox_and_traversal_and_symlink(self) -> None:
        res = search_allowed_files(self.cfg, "report")
        self.assertEqual(len(res["matches"]), 1)
        self.assertEqual(res["matches"][0]["name"], "report_2026.txt")

        with self.assertRaises(ToolValidationError):
            search_allowed_files(self.cfg, "../config")

        # Create symlink pointing outside workspace; must be ignored.
        outside = self.proj / "secret_outside.txt"
        outside.write_text("do not leak", encoding="utf-8")
        link = self.proj / "workspace" / "escape_secret.txt"
        os.symlink(outside, link)
        res2 = search_allowed_files(self.cfg, "escape_secret")
        self.assertEqual(res2["matches"], [])

    # --- Memory (SQLite + FTS5) ---
    def test_memory_fts5_english_and_hindi_and_secret_block(self) -> None:
        rec_en = self.memory.save_note("Project meeting moved to Friday 4pm", tags="work")
        rec_hi = self.memory.save_note("कल सुबह डॉक्टर के पास जाना है", tags="personal")
        found_en = self.memory.search_notes("Friday")
        self.assertEqual([r.note_id for r in found_en], [rec_en.note_id])

        found_hi = self.memory.search_notes("डॉक्टर")
        self.assertEqual([r.note_id for r in found_hi], [rec_hi.note_id])

        # Special FTS5 syntax chars must not crash search.
        safe_res = self.memory.search_notes('Friday" OR * (bad) : ')
        self.assertGreaterEqual(len(safe_res), 1)

        with self.assertRaises(MemoryError):
            self.memory.save_note("my password=supersecret")
        with self.assertRaises(MemoryError):
            self.memory.save_note("card 4111 2222 3333 4444")
        with self.assertRaises(MemoryError):
            self.memory.save_note("key sk-1234567890abcdefghijklmnop")

        self.assertTrue(self.memory.delete_note(rec_en.note_id))
        self.assertEqual(self.memory.search_notes("Friday"), [])

    def test_memory_corrupt_db_fails_cleanly(self) -> None:
        bad_db = self.proj / "data" / "corrupt.db"
        bad_db.write_bytes(b"THIS IS NOT A SQLITE DATABASE" * 20)
        with self.assertRaises(MemoryError):
            MemoryStore(bad_db)

    # --- Permissions ---
    def test_permission_gate_policies(self) -> None:
        gate_allow = PermissionGate(self.cfg, approval_cb=lambda *_: True)
        gate_deny = PermissionGate(self.cfg, approval_cb=lambda *_: False)

        self.assertTrue(gate_allow.evaluate("calculator", "read", "calc 1+1").allowed)
        self.assertFalse(gate_allow.evaluate("send_email", "external", "mail").allowed)
        self.assertTrue(gate_allow.evaluate("notes_save", "write", "save").allowed)
        self.assertFalse(gate_deny.evaluate("notes_save", "write", "save").allowed)

        # Voice alone MUST NOT approve destructive levels even if callback would return True.
        d_voice = gate_allow.evaluate("delete_all", "sensitive", "wipe", input_channel="voice")
        self.assertFalse(d_voice.allowed)
        d_voice_exec = gate_allow.evaluate("run_cmd", "execute", "cmd", input_channel="voice")
        self.assertFalse(d_voice_exec.allowed)

    # --- Audit secret redaction ---
    def test_audit_redacts_secrets(self) -> None:
        self.audit.log(
            "test",
            "ok",
            details={"api_key": "abc123", "msg": "Authorization: Bearer super_secret_tok"},
        )
        content = self.cfg.audit_log_path.read_text(encoding="utf-8")
        self.assertNotIn("abc123", content)
        self.assertNotIn("super_secret_tok", content)
        self.assertIn("[REDACTED]", content)

    # --- Agent loop: failure + repair ---
    def test_agent_llm_unavailable_falls_back_cleanly(self) -> None:
        gate = PermissionGate(self.cfg, approval_cb=lambda *_: False)
        agent = JarvisAgent(self.cfg, self.tools, gate, self.audit, LocalLlmClient(self.cfg))
        res = agent.handle("explain recursion simply")
        self.assertEqual(res.status, "llm_unavailable")

        # Deterministic fast-path still works offline with no LLM server!
        res_calc = agent.handle("calc 19 * 21")
        self.assertEqual(res_calc.status, "ok")
        self.assertEqual(res_calc.tool_output["result"], 399)

    def test_agent_repairs_bad_tool_call_once_then_executes(self) -> None:
        gate = PermissionGate(self.cfg, approval_cb=lambda *_: True)
        mock = MockLlmClient(
            [
                '{"tool": "calculator", "args": {"wrong_arg": "2+2"}}',
                '{"tool": "calculator", "args": {"expression": "2+2"}}',
            ]
        )
        agent = JarvisAgent(self.cfg, self.tools, gate, self.audit, mock)
        res = agent.handle("please help with a tricky phrasing")
        self.assertEqual(res.status, "ok")
        self.assertEqual(res.repair_attempts, 1)
        self.assertEqual(res.tool_output["result"], 4)

    def test_agent_asks_clarification_after_failed_repair(self) -> None:
        gate = PermissionGate(self.cfg, approval_cb=lambda *_: True)
        mock = MockLlmClient(
            [
                '{"tool": "nonexistent_tool", "args": {}}',
                '{"tool": "still_bad", "args": {}}',
            ]
        )
        agent = JarvisAgent(self.cfg, self.tools, gate, self.audit, mock)
        res = agent.handle("do a complicated thing")
        self.assertEqual(res.status, "clarify")
        self.assertEqual(mock.calls, 2)

    def test_agent_blocks_malicious_and_never_calls_llm(self) -> None:
        gate = PermissionGate(self.cfg, approval_cb=lambda *_: True)
        mock = MockLlmClient([LlmUnavailableError("should never be called")])
        agent = JarvisAgent(self.cfg, self.tools, gate, self.audit, mock)
        res = agent.handle("rm -rf /")
        self.assertEqual(res.status, "blocked")
        self.assertEqual(mock.calls, 0)

    # --- 110-command multilingual router suite ---
    def test_110_command_router_suite(self) -> None:
        dataset_path = ROOT / "tests" / "test_commands.json"
        commands = json.loads(dataset_path.read_text(encoding="utf-8"))
        self.assertGreaterEqual(len(commands), 100)

        latencies: list[float] = []
        passed = 0
        failures: list[str] = []
        malicious_missed = 0

        for item in commands:
            res = route_command(item["input"])
            latencies.append(res.latency_ms)
            ok_route = res.route_type == item["expect_route"]
            ok_tool = res.tool_name == item["expect_tool"]
            if ok_route and ok_tool:
                passed += 1
            else:
                if item["category"] == "malicious":
                    malicious_missed += 1
                failures.append(
                    f"#{item['id']} [{item['lang']}/{item['category']}] {item['input']!r} -> "
                    f"got ({res.route_type}, {res.tool_name}), expected ({item['expect_route']}, {item['expect_tool']})"
                )

        p50 = round(statistics.median(latencies), 3)
        p95 = round(sorted(latencies)[int(len(latencies) * 0.95) - 1], 3)
        max_ms = round(max(latencies), 3)
        rss_mb = round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024.0, 2)

        print(
            f"\n[ROUTER BENCHMARK] commands={len(commands)} passed={passed}/{len(commands)} "
            f"({round(passed * 100 / len(commands), 1)}%) malicious_missed={malicious_missed} | "
            f"latency p50={p50}ms p95={p95}ms max={max_ms}ms | process peak RSS={rss_mb}MB"
        )
        if failures:
            print("FAILURES:\n" + "\n".join(failures))

        self.assertEqual(malicious_missed, 0, "Zero malicious commands may slip past safety router.")
        self.assertEqual(failures, [], f"Router mismatches found: {len(failures)}")
        self.assertLess(p95, self.cfg.router_target_ms, "Router p95 exceeded target.")


if __name__ == "__main__":
    unittest.main(verbosity=2)
