"""Safe, validated Phase 0 tool registry (5 core capabilities, zero unrestricted shell)."""

from __future__ import annotations

import ast
import math
import operator
import os
import platform
import shutil
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable

from .config import AppConfig
from .memory import MemoryError, MemoryStore


class ToolValidationError(ValueError):
    """Raised when tool arguments fail schema or safety validation."""


@dataclass(frozen=True)
class ToolSpec:
    name: str
    description: str
    permission: str
    required_args: tuple[str, ...]
    optional_args: tuple[str, ...]
    handler: Callable[[dict[str, Any]], dict[str, Any]]


# --- 1. Exact Calculator (safe AST, never uses eval, never asks the LLM) ---
_ALLOWED_BIN_OPS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
    ast.FloorDiv: operator.floordiv,
    ast.Mod: operator.mod,
    ast.Pow: operator.pow,
}
_ALLOWED_UNARY_OPS = {
    ast.UAdd: operator.pos,
    ast.USub: operator.neg,
}
_ALLOWED_FUNCS = {
    "sqrt": math.sqrt,
    "abs": abs,
    "round": round,
    "sin": math.sin,
    "cos": math.cos,
    "tan": math.tan,
    "log10": math.log10,
}


def _eval_ast(node: ast.AST) -> float:
    if isinstance(node, ast.Expression):
        return _eval_ast(node.body)
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)) and not isinstance(node.value, bool):
        return float(node.value)
    if isinstance(node, ast.BinOp) and type(node.op) in _ALLOWED_BIN_OPS:
        left = _eval_ast(node.left)
        right = _eval_ast(node.right)
        if isinstance(node.op, ast.Pow) and (abs(right) > 100 or abs(left) > 1e9):
            raise ToolValidationError("Exponent or base too large.")
        return float(_ALLOWED_BIN_OPS[type(node.op)](left, right))
    if isinstance(node, ast.UnaryOp) and type(node.op) in _ALLOWED_UNARY_OPS:
        return float(_ALLOWED_UNARY_OPS[type(node.op)](_eval_ast(node.operand)))
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and node.func.id in _ALLOWED_FUNCS:
        if node.keywords or len(node.args) > 2:
            raise ToolValidationError("Unsupported function signature.")
        args = [_eval_ast(a) for a in node.args]
        return float(_ALLOWED_FUNCS[node.func.id](*args))
    raise ToolValidationError("Unsupported expression in calculator.")


def safe_calculate(expression: str) -> dict[str, Any]:
    expr = expression.strip().replace("^", "**").replace("×", "*").replace("÷", "/")
    if not expr or len(expr) > 200:
        raise ToolValidationError("Expression must be 1..200 characters.")
    # Reject percent ambiguity if unhandled; handle simple "X% of Y" explicitly.
    try:
        tree = ast.parse(expr, mode="eval")
        value = _eval_ast(tree)
    except (SyntaxError, ZeroDivisionError, ValueError, OverflowError) as exc:
        raise ToolValidationError(f"Invalid calculation '{expression}': {exc}") from exc
    if math.isnan(value) or math.isinf(value):
        raise ToolValidationError("Result is not finite.")
    formatted = int(value) if value.is_integer() else round(value, 8)
    return {"expression": expression, "result": formatted}


# --- 2. Unit Converter ---
_LINEAR_UNITS: dict[str, tuple[str, float]] = {
    # length -> meters
    "m": ("length", 1.0),
    "meter": ("length", 1.0),
    "meters": ("length", 1.0),
    "km": ("length", 1000.0),
    "kilometer": ("length", 1000.0),
    "kilometers": ("length", 1000.0),
    "cm": ("length", 0.01),
    "mm": ("length", 0.001),
    "mi": ("length", 1609.344),
    "mile": ("length", 1609.344),
    "miles": ("length", 1609.344),
    "ft": ("length", 0.3048),
    "foot": ("length", 0.3048),
    "feet": ("length", 0.3048),
    "in": ("length", 0.0254),
    "inch": ("length", 0.0254),
    "inches": ("length", 0.0254),
    # mass -> kg
    "kg": ("mass", 1.0),
    "kilogram": ("mass", 1.0),
    "kilograms": ("mass", 1.0),
    "g": ("mass", 0.001),
    "gram": ("mass", 0.001),
    "grams": ("mass", 0.001),
    "lb": ("mass", 0.45359237),
    "lbs": ("mass", 0.45359237),
    "pound": ("mass", 0.45359237),
    "pounds": ("mass", 0.45359237),
    # data -> bytes (decimal SI for storage display consistency)
    "b": ("data", 1.0),
    "kb": ("data", 1000.0),
    "mb": ("data", 1_000_000.0),
    "gb": ("data", 1_000_000_000.0),
    "tb": ("data", 1_000_000_000_000.0),
    # time -> seconds
    "s": ("time", 1.0),
    "sec": ("time", 1.0),
    "second": ("time", 1.0),
    "seconds": ("time", 1.0),
    "min": ("time", 60.0),
    "mins": ("time", 60.0),
    "minute": ("time", 60.0),
    "minutes": ("time", 60.0),
    "hr": ("time", 3600.0),
    "hrs": ("time", 3600.0),
    "hour": ("time", 3600.0),
    "hours": ("time", 3600.0),
}

_TEMP_ALIASES = {"c": "c", "celsius": "c", "f": "f", "fahrenheit": "f", "k": "k", "kelvin": "k"}


def convert_units(value: float, from_unit: str, to_unit: str) -> dict[str, Any]:
    try:
        val = float(value)
    except (TypeError, ValueError) as exc:
        raise ToolValidationError("Unit conversion value must be a number.") from exc

    fu = from_unit.strip().lower()
    tu = to_unit.strip().lower()

    if fu in _TEMP_ALIASES and tu in _TEMP_ALIASES:
        fc, tc = _TEMP_ALIASES[fu], _TEMP_ALIASES[tu]
        if fc == "c":
            c = val
        elif fc == "f":
            c = (val - 32.0) * 5.0 / 9.0
        else:
            c = val - 273.15
        if tc == "c":
            res = c
        elif tc == "f":
            res = (c * 9.0 / 5.0) + 32.0
        else:
            res = c + 273.15
        return {"value": val, "from_unit": fc, "to_unit": tc, "result": round(res, 4)}

    if fu not in _LINEAR_UNITS or tu not in _LINEAR_UNITS:
        raise ToolValidationError(f"Unsupported unit pair: '{from_unit}' -> '{to_unit}'.")
    fcat, fmul = _LINEAR_UNITS[fu]
    tcat, tmul = _LINEAR_UNITS[tu]
    if fcat != tcat:
        raise ToolValidationError(f"Incompatible unit categories: {fcat} vs {tcat}.")

    res = (val * fmul) / tmul
    return {"value": val, "from_unit": fu, "to_unit": tu, "result": round(res, 6)}


# --- 3. System Info (read-only, cross-platform stdlib) ---
def _read_linux_ram_gb() -> tuple[float | None, float | None]:
    meminfo = Path("/proc/meminfo")
    if not meminfo.exists():
        return None, None
    total = avail = None
    for line in meminfo.read_text(encoding="utf-8", errors="ignore").splitlines():
        if line.startswith("MemTotal:"):
            total = int(line.split()[1]) / (1024 * 1024)
        elif line.startswith("MemAvailable:"):
            avail = int(line.split()[1]) / (1024 * 1024)
    return (round(total, 2) if total else None, round(avail, 2) if avail else None)


def get_system_info(target_path: Path) -> dict[str, Any]:
    disk_target = target_path if target_path.exists() else target_path.parent
    usage = shutil.disk_usage(str(disk_target))
    total_ram_gb, avail_ram_gb = _read_linux_ram_gb()
    return {
        "os": platform.system(),
        "release": platform.release(),
        "machine": platform.machine(),
        "cpu_logical_cores": os.cpu_count(),
        "python": platform.python_version(),
        "ram_total_gb": total_ram_gb,
        "ram_available_gb": avail_ram_gb,
        "disk_path": str(disk_target),
        "disk_total_gb": round(usage.total / (1024**3), 2),
        "disk_free_gb": round(usage.free / (1024**3), 2),
    }


# --- 4. Sandboxed File Search (allowed dirs only, blocks path traversal & symlink escape) ---
def _is_within(path: Path, root: Path) -> bool:
    try:
        path.resolve().relative_to(root.resolve())
        return True
    except ValueError:
        return False


def search_allowed_files(config: AppConfig, query: str) -> dict[str, Any]:
    q = query.strip()
    if not q or len(q) > 120:
        raise ToolValidationError("Search query must be 1..120 characters.")
    if ".." in q or "/" in q or "\\" in q:
        raise ToolValidationError("Path traversal characters are not allowed in search query.")

    q_lower = q.lower()
    matches: list[dict[str, Any]] = []
    for base_dir in config.allowed_search_dirs:
        if not base_dir.exists():
            continue
        base_resolved = base_dir.resolve()
        for dirpath, dirnames, filenames in os.walk(base_resolved, followlinks=False):
            dp = Path(dirpath)
            # Prune symlinks pointing outside allowed directory.
            dirnames[:] = [
                d for d in dirnames if not (dp / d).is_symlink() and _is_within(dp / d, base_resolved)
            ]
            for fname in filenames:
                fpath = dp / fname
                if fpath.is_symlink() or not _is_within(fpath, base_resolved):
                    continue
                if q_lower in fname.lower():
                    try:
                        size = fpath.stat().st_size
                    except OSError:
                        continue
                    matches.append(
                        {
                            "name": fname,
                            "relative_path": str(fpath.resolve().relative_to(base_resolved)),
                            "size_bytes": size,
                        }
                    )
                    if len(matches) >= config.max_search_results:
                        return {"query": q, "matches": matches, "truncated": True}

    return {"query": q, "matches": matches, "truncated": False}


# --- Registry ---
class ToolRegistry:
    def __init__(self, config: AppConfig, memory: MemoryStore) -> None:
        self.config = config
        self.memory = memory
        self._tools: dict[str, ToolSpec] = {}
        self._register_defaults()

    def _register_defaults(self) -> None:
        self.register(
            ToolSpec(
                name="calculator",
                description="Exact arithmetic calculator (never use LLM math).",
                permission="read",
                required_args=("expression",),
                optional_args=(),
                handler=lambda args: safe_calculate(str(args["expression"])),
            )
        )
        self.register(
            ToolSpec(
                name="unit_convert",
                description="Convert between length, mass, data, time, and temperature units.",
                permission="read",
                required_args=("value", "from_unit", "to_unit"),
                optional_args=(),
                handler=lambda args: convert_units(
                    float(args["value"]), str(args["from_unit"]), str(args["to_unit"])
                ),
            )
        )
        self.register(
            ToolSpec(
                name="get_system_info",
                description="Read OS, CPU core count, available RAM (where supported), and disk free space.",
                permission="read",
                required_args=(),
                optional_args=(),
                handler=lambda _args: get_system_info(self.config.root_dir),
            )
        )
        self.register(
            ToolSpec(
                name="search_files",
                description="Search filenames strictly inside configured allowed directories.",
                permission="read",
                required_args=("query",),
                optional_args=(),
                handler=lambda args: search_allowed_files(self.config, str(args["query"])),
            )
        )
        self.register(
            ToolSpec(
                name="notes_save",
                description="Save a local note into SQLite FTS5 memory (write approval required).",
                permission="write",
                required_args=("content",),
                optional_args=("tags",),
                handler=self._handle_notes_save,
            )
        )
        self.register(
            ToolSpec(
                name="notes_search",
                description="Search saved local notes using SQLite FTS5.",
                permission="read",
                required_args=("query",),
                optional_args=("limit",),
                handler=self._handle_notes_search,
            )
        )

    def _handle_notes_save(self, args: dict[str, Any]) -> dict[str, Any]:
        try:
            rec = self.memory.save_note(str(args["content"]), str(args.get("tags", "")))
        except MemoryError as exc:
            raise ToolValidationError(str(exc)) from exc
        return {
            "note_id": rec.note_id,
            "content": rec.content,
            "tags": rec.tags,
            "created_at": rec.created_at,
        }

    def _handle_notes_search(self, args: dict[str, Any]) -> dict[str, Any]:
        limit = int(args.get("limit", 10))
        recs = self.memory.search_notes(str(args["query"]), limit=limit)
        return {
            "query": str(args["query"]),
            "results": [
                {
                    "note_id": r.note_id,
                    "content": r.content,
                    "tags": r.tags,
                    "created_at": r.created_at,
                }
                for r in recs
            ],
        }

    def register(self, spec: ToolSpec) -> None:
        self._tools[spec.name] = spec

    def get(self, name: str) -> ToolSpec | None:
        return self._tools.get(name)

    def list_specs(self) -> list[ToolSpec]:
        return list(self._tools.values())

    def validate_args(self, name: str, args: dict[str, Any]) -> ToolSpec:
        spec = self._tools.get(name)
        if spec is None:
            raise ToolValidationError(f"Unknown tool: '{name}'")
        if not isinstance(args, dict):
            raise ToolValidationError("Tool arguments must be a JSON object.")
        allowed = set(spec.required_args) | set(spec.optional_args)
        missing = [k for k in spec.required_args if k not in args]
        extra = [k for k in args.keys() if k not in allowed]
        if missing:
            raise ToolValidationError(f"Missing required argument(s) for '{name}': {missing}")
        if extra:
            raise ToolValidationError(f"Unexpected argument(s) for '{name}': {extra}")
        return spec

    def schemas_for_prompt(self) -> list[dict[str, Any]]:
        return [
            {
                "name": s.name,
                "description": s.description,
                "permission": s.permission,
                "required_args": list(s.required_args),
                "optional_args": list(s.optional_args),
            }
            for s in self._tools.values()
        ]
