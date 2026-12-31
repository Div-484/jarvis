"""Permission gate enforcing read/navigate/write/execute/sensitive/external tiers."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Callable

from .config import AppConfig

VALID_LEVELS = frozenset({"read", "navigate", "write", "execute", "sensitive", "external"})
DESTRUCTIVE_LEVELS = frozenset({"execute", "sensitive"})

ApprovalCallback = Callable[[str, str, str, str], bool]


@dataclass(frozen=True)
class GateDecision:
    allowed: bool
    reason: str
    requires_approval: bool


class PermissionGate:
    def __init__(
        self,
        config: AppConfig,
        approval_cb: ApprovalCallback | None = None,
    ) -> None:
        self.config = config
        self.approval_cb = approval_cb

    def evaluate(
        self,
        tool_name: str,
        level: str,
        action_summary: str,
        input_channel: str = "text",
    ) -> GateDecision:
        if level not in VALID_LEVELS:
            return GateDecision(
                allowed=False,
                reason=f"Unknown permission level '{level}' blocked.",
                requires_approval=False,
            )

        if level in self.config.disabled:
            return GateDecision(
                allowed=False,
                reason=f"Permission level '{level}' is disabled by policy (offline-first).",
                requires_approval=False,
            )

        if level in self.config.auto_allow:
            return GateDecision(
                allowed=True,
                reason=f"Auto-allowed level '{level}'.",
                requires_approval=False,
            )

        if level in self.config.require_approval:
            if (
                input_channel == "voice"
                and level in DESTRUCTIVE_LEVELS
                and not self.config.allow_voice_approval_for_destructive
            ):
                return GateDecision(
                    allowed=False,
                    reason=(
                        f"Voice alone cannot approve '{level}' action ({tool_name}). "
                        "Confirm explicitly via screen/text."
                    ),
                    requires_approval=True,
                )

            if self.approval_cb is None:
                return GateDecision(
                    allowed=False,
                    reason=f"Approval required for '{level}' action ({tool_name}), but no approver attached.",
                    requires_approval=True,
                )

            approved = bool(self.approval_cb(tool_name, level, action_summary, input_channel))
            if approved:
                return GateDecision(
                    allowed=True,
                    reason=f"Explicitly approved '{level}' action.",
                    requires_approval=True,
                )
            return GateDecision(
                allowed=False,
                reason=f"User denied '{level}' action ({tool_name}).",
                requires_approval=True,
            )

        # Fail closed for any unclassified level.
        return GateDecision(
            allowed=False,
            reason=f"Fail-closed: level '{level}' not listed in permission policy.",
            requires_approval=False,
        )
