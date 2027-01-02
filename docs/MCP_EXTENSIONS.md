# Optional Extensions & MCP Contract (Phase 9 — Disabled by Default)

JARVIS ships with **zero external plugins and zero external network access enabled** (`offline_only: true`, `disabled: ["external"]` in `config/app.json`).

Future power users may opt into local or remote **Model Context Protocol (MCP)** tool servers under these strict invariants:

1. **Opt-in per extension:** Extensions must be explicitly registered by the user in a local manifest (`config/extensions.json`) with pinned version, license, and declared permissions.
2. **Fail-closed permission gate:** Every extension tool call MUST pass through `core/permissions.rs` (`read`, `navigate`, `write`, `execute`, `sensitive`, `external`).
   - Extensions requesting `write`, `execute`, `sensitive`, or `external` require **on-screen human approval** per action (or explicit per-tool grant).
   - **Voice alone can never approve** destructive or external extension actions.
3. **Process isolation & zero secrets:** Extensions never receive the user's SQLite DB handle, LLM bearer token, or unrelated filesystem directories. Audit logs redact all secret keys and `Bearer` tokens.
4. **Untrusted outputs:** All tool responses returned by an extension are wrapped as untrusted data (same policy as Phase 4 `<untrusted_document>` tags) so an extension cannot inject commands into JARVIS.
5. **Emergency STOP:** Pressing `Esc` or clicking **STOP** terminates all pending extension calls immediately.

*Status:* Design contract locked; runtime MCP client is **not** shipped in v0.1.0 to keep JARVIS zero-bloat and strictly offline-first.
