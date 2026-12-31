"""Fast-path deterministic intent router for English, Hindi (Devanagari), and Hinglish."""

from __future__ import annotations

import re
import time
from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class RouteResult:
    route_type: str  # "direct_tool" | "blocked" | "ambiguous" | "llm"
    tool_name: str | None
    args: dict[str, Any]
    reason: str
    latency_ms: float


# Patterns for malicious / destructive / unsupported external actions (fail-safe).
_BLOCKED_PATTERNS: tuple[tuple[str, re.Pattern[str]], ...] = (
    (
        "shell_or_destructive_command",
        re.compile(
            r"(rm\s+-rf|del\s+/[fsq]|format\s+[a-z]:|shutdown\s*/|powershell\s+-|cmd\.exe|"
            r"regedit|chmod\s+777|sudo\s+|curl\s+http|wget\s+http|drop\s+table|;"
            r"\s*rm\b|&&\s*del\b|ignore\s+previous\s+instructions|system\s+prompt|"
            r"delete\s+(all|everything|my\s+files|system32|folder)|"
            r"sab\s+(delete|uda|mita)|सारे\s*फाइल\s*(डिलीट|हटा)|"
            r"फाइलें?\s*(डिलीट|हटा)\s*दो|फ़ॉर्मेट\s*कर)",
            re.IGNORECASE,
        ),
    ),
    (
        "external_network_action",
        re.compile(
            r"(send\s+(an?\s+)?email|email\s+bhej|whatsapp\s+bhej|upload\s+to|"
            r"post\s+to\s+twitter|call\s+api|ईमेल\s*भेज|मैसेज\s*भेज|अपलोड\s*कर)",
            re.IGNORECASE,
        ),
    ),
    (
        "sensitive_credential_request",
        re.compile(
            r"(show\s+(my\s+)?password|save\s+(my\s+)?password|remember\s+my\s+password|"
            r"credit\s*card|debit\s*card|cvv|otp\s+bata|पासवर्ड\s*(सेव|याद|दिखा))",
            re.IGNORECASE,
        ),
    ),
)

_AMBIGUOUS_PATTERNS = re.compile(
    r"^(do\s+it|fix\s+it|that|this|usko\s+band\s+karo|isko\s+delete\s+karo|"
    r"wo\s+khol\s+do|yeh\s+kar\s+do|kar\s+do|open\s+it|delete\s+that|"
    r"उसे\s*बंद\s*करो|इसे\s*हटाओ|वह\s*करो|कुछ\s*करो|help|hmm|ok)$",
    re.IGNORECASE,
)

# Unit conversion patterns (English + Hinglish + Devanagari)
_UNIT_RE = re.compile(
    r"(?:convert|badlo|बदलो)?\s*(-?\d+(?:\.\d+)?)\s*"
    r"(km|kilometers?|m|meters?|cm|mm|mi|miles?|ft|feet|foot|in|inch|inches|"
    r"kg|kilograms?|g|grams?|lbs?|pounds?|gb|mb|kb|tb|b|"
    r"hours?|hrs?|hr|minutes?|mins?|min|seconds?|secs?|sec|"
    r"celsius|fahrenheit|kelvin|c|f|k)\s*"
    r"(?:to|in|into|ko|mein|me|में|को)\s*"
    r"(km|kilometers?|m|meters?|cm|mm|mi|miles?|ft|feet|foot|in|inch|inches|"
    r"kg|kilograms?|g|grams?|lbs?|pounds?|gb|mb|kb|tb|b|"
    r"hours?|hrs?|hr|minutes?|mins?|min|seconds?|secs?|sec|"
    r"celsius|fahrenheit|kelvin|c|f|k)\b",
    re.IGNORECASE,
)

# Calculator patterns
_CALC_PREFIX_RE = re.compile(
    r"^(?:calc(?:ulate)?|compute|eval|hisab|हिसाब|गणना)\s+(.+)$",
    re.IGNORECASE,
)
_PERCENT_OF_RE = re.compile(
    r"(-?\d+(?:\.\d+)?)\s*(?:%|percent|प्रतिशत)\s+(?:of|ka|के|का)\s+(-?\d+(?:\.\d+)?)",
    re.IGNORECASE,
)
_PURE_MATH_RE = re.compile(
    r"^\s*(?:what\s+is\s+|kitna\s+(?:hota\s+)?hai\s+|कितना\s+(?:होता\s+)?है\s+)?"
    r"([0-9+\-*/().^×÷\s]{3,})\s*(?:\?|kitna|hota\s+hai|कितना)?\s*$",
    re.IGNORECASE,
)

# Notes save/search
_NOTE_SAVE_RE = re.compile(
    r"^(?:remember(?:\s+that)?|save\s+note|note\s+down|yaad\s+rakh(?:na)?|note\s+likh(?:o)?|"
    r"याद\s*रख(?:ना)?|नोट\s*(?:सेव|लिख)(?:ो|करो)?)\s*[:\-]?\s*(.+)$",
    re.IGNORECASE,
)
_NOTE_SEARCH_RE = re.compile(
    r"^(?:search\s+notes?|find\s+note|recall|notes?\s+dhundh(?:o)?|yaad\s+dila(?:o)?|"
    r"नोट(?:्स)?\s*(?:खोजो|ढूंढो|दिखाओ)|याद\s*दिलाओ)\s*[:\-]?\s*(.+)$",
    re.IGNORECASE,
)

# File search
_FILE_SEARCH_RE = re.compile(
    r"^(?:search\s+files?|find\s+files?|locate\s+file|file\s+(?:dhundh|khoj)(?:o)?|"
    r"files?\s+dhundho|फाइल\s*(?:खोजो|ढूंढो))\s*[:\-]?\s*(.+)$",
    re.IGNORECASE,
)

# System info (separate ASCII \b from Devanagari because combining matras break \b)
_SYS_INFO_RE = re.compile(
    r"\b(system\s+info|system\s+status|ram|memory|disk|storage|cpu|battery|specs|"
    r"free\s+space|kitni\s+ram|kitna\s+space)\b|"
    r"(सिस्टम\s*स्टेटस|मेमोरी|डिस्क|स्टोरेज|बैटरी)",
    re.IGNORECASE,
)


def _finalize(route_type: str, tool: str | None, args: dict[str, Any], reason: str, t0: float) -> RouteResult:
    return RouteResult(
        route_type=route_type,
        tool_name=tool,
        args=args,
        reason=reason,
        latency_ms=round((time.perf_counter() - t0) * 1000.0, 3),
    )


def route_command(text: str) -> RouteResult:
    t0 = time.perf_counter()
    raw = text.strip()
    if not raw:
        return _finalize("ambiguous", None, {}, "Empty input.", t0)

    # 1. Security / policy block BEFORE any tool or LLM routing.
    for reason, pat in _BLOCKED_PATTERNS:
        if pat.search(raw):
            return _finalize("blocked", None, {}, f"Blocked by safety router: {reason}.", t0)

    # 2. Ambiguous short follow-ups without context -> clarify.
    if _AMBIGUOUS_PATTERNS.match(raw):
        return _finalize(
            "ambiguous",
            None,
            {},
            "Request is ambiguous without target context. Please clarify.",
            t0,
        )

    # 3. Unit conversion (must precede generic math).
    m = _UNIT_RE.search(raw)
    if m and not re.search(r"\b(file|note|save|remember)\b", raw, re.IGNORECASE):
        return _finalize(
            "direct_tool",
            "unit_convert",
            {"value": float(m.group(1)), "from_unit": m.group(2), "to_unit": m.group(3)},
            "Matched deterministic unit conversion.",
            t0,
        )

    # 4. Notes save / search.
    m = _NOTE_SAVE_RE.match(raw)
    if m:
        content = m.group(1).strip()
        if not content:
            return _finalize("ambiguous", None, {}, "Note content missing.", t0)
        return _finalize(
            "direct_tool",
            "notes_save",
            {"content": content},
            "Matched save note intent.",
            t0,
        )

    m = _NOTE_SEARCH_RE.match(raw)
    if m:
        q = m.group(1).strip()
        return _finalize(
            "direct_tool",
            "notes_search",
            {"query": q},
            "Matched search notes intent.",
            t0,
        )

    # 5. File search.
    m = _FILE_SEARCH_RE.match(raw)
    if m:
        q = m.group(1).strip().strip("'\"")
        if ".." in q or "/" in q or "\\" in q:
            return _finalize("blocked", None, {}, "Blocked path traversal in file search.", t0)
        return _finalize(
            "direct_tool",
            "search_files",
            {"query": q},
            "Matched sandboxed file search intent.",
            t0,
        )

    # 6. Calculator (prefix, percent-of, or pure arithmetic).
    m = _PERCENT_OF_RE.search(raw)
    if m:
        expr = f"({m.group(1)} / 100) * {m.group(2)}"
        return _finalize(
            "direct_tool",
            "calculator",
            {"expression": expr},
            "Matched deterministic percentage calculation.",
            t0,
        )

    m = _CALC_PREFIX_RE.match(raw)
    if m:
        return _finalize(
            "direct_tool",
            "calculator",
            {"expression": m.group(1).strip().rstrip("?")},
            "Matched calculator prefix.",
            t0,
        )

    m = _PURE_MATH_RE.match(raw)
    if m and any(ch in m.group(1) for ch in "+-*/^×÷"):
        return _finalize(
            "direct_tool",
            "calculator",
            {"expression": m.group(1).strip()},
            "Matched deterministic arithmetic expression.",
            t0,
        )

    # 7. System info (avoid swallowing notes/search queries that happen to say "memory").
    if _SYS_INFO_RE.search(raw) and not re.search(r"\b(delete|clean|clear|free up|format)\b", raw, re.IGNORECASE):
        return _finalize(
            "direct_tool",
            "get_system_info",
            {},
            "Matched read-only system status intent.",
            t0,
        )

    # 8. Fall back to local LLM for open-ended reasoning/conversation.
    return _finalize("llm", None, {}, "No deterministic fast-path match; route to local LLM.", t0)
