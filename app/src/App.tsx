import { useEffect, useState } from "react";
import {
  Activity,
  Cpu,
  MessageSquare,
  OctagonX,
  Send,
  Settings,
  Shield,
  Trash2,
} from "lucide-react";
import {
  emergencyStop,
  getAuditLog,
  getBootstrap,
  isTauriRuntime,
  resolveApproval,
  sendMessage,
  setActiveTier,
  wipeAllData,
} from "./api";
import { ApprovalModal } from "./components/ApprovalModal";
import { Orb } from "./components/Orb";
import type {
  AuditEntry,
  BootstrapInfo,
  ChatBubble,
  OrbState,
  PendingApproval,
} from "./types";

type TabId = "chat" | "models" | "audit" | "privacy" | "settings";

const QUICK_PROMPTS = [
  "calc 15% of 2400",
  "10 km ko miles me badlo",
  "system info",
  "note likho buy laptop stand tomorrow",
  "notes dhundho laptop",
];

export default function App() {
  const [tab, setTab] = useState<TabId>("chat");
  const [info, setInfo] = useState<BootstrapInfo | null>(null);
  const [orbState, setOrbState] = useState<OrbState>("idle");
  const [input, setInput] = useState("");
  const [busy, setBusy] = useState(false);
  const [pending, setPending] = useState<PendingApproval | null>(null);
  const [audit, setAudit] = useState<AuditEntry[]>([]);
  const [runtimeNote, setRuntimeNote] = useState<string | null>(null);
  const [messages, setMessages] = useState<ChatBubble[]>([
    {
      id: "welcome",
      role: "system",
      text: "JARVIS ready (offline-first, zero telemetry). Try a fast-path command in English, Hinglish, or Hindi.",
    },
  ]);

  const refreshBootstrap = async () => {
    if (!isTauriRuntime()) {
      setRuntimeNote(
        "Previewing UI outside Tauri desktop shell. Launch the packaged desktop app for live Rust backend, SQLite FTS5, and hardware probe."
      );
      return;
    }
    try {
      const data = await getBootstrap();
      setInfo(data);
      setRuntimeNote(null);
    } catch (err) {
      setRuntimeNote(`Failed loading backend status: ${String(err)}`);
    }
  };

  const refreshAudit = async () => {
    if (!isTauriRuntime()) return;
    try {
      setAudit(await getAuditLog(60));
    } catch {
      /* ignore transient error */
    }
  };

  useEffect(() => {
    void refreshBootstrap();
  }, []);

  useEffect(() => {
    if (tab === "audit") void refreshAudit();
  }, [tab]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void handleStop();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  const pushBubble = (b: Omit<ChatBubble, "id">) => {
    setMessages((prev) => [...prev, { ...b, id: `${Date.now()}-${Math.random()}` }]);
  };

  const handleSend = async (rawText?: string) => {
    const text = (rawText ?? input).trim();
    if (!text || busy) return;
    setInput("");
    pushBubble({ role: "user", text });

    if (!isTauriRuntime()) {
      pushBubble({
        role: "assistant",
        status: "error",
        text: "Tauri desktop backend is not attached in this browser preview.",
      });
      return;
    }

    setBusy(true);
    setOrbState("thinking");
    try {
      const res = await sendMessage(text, "text");
      const meta = [
        res.source,
        `router ${res.router_latency_ms}ms`,
        res.llm_latency_ms != null ? `llm ${res.llm_latency_ms}ms` : null,
        res.repair_attempts > 0 ? `repairs ${res.repair_attempts}` : null,
      ]
        .filter(Boolean)
        .join(" · ");
      pushBubble({
        role: "assistant",
        text: res.reply,
        meta,
        status: res.status,
      });
      if (res.pending_approval) {
        setPending(res.pending_approval);
      }
      setOrbState("speaking");
      window.setTimeout(() => setOrbState("idle"), 550);
    } catch (err) {
      pushBubble({
        role: "assistant",
        status: "error",
        text: `Error: ${String(err)}`,
      });
      setOrbState("idle");
    } finally {
      setBusy(false);
    }
  };

  const handleApproval = async (approved: boolean) => {
    if (!pending) return;
    const target = pending;
    setPending(null);
    try {
      const res = await resolveApproval(target.id, approved);
      pushBubble({
        role: "assistant",
        text: res.reply,
        meta: `${res.source} · ${res.status}`,
        status: res.status,
      });
      void refreshAudit();
    } catch (err) {
      pushBubble({ role: "assistant", status: "error", text: String(err) });
    }
  };

  const handleStop = async () => {
    setPending(null);
    setBusy(false);
    setOrbState("idle");
    if (!isTauriRuntime()) return;
    try {
      const msg = await emergencyStop();
      pushBubble({ role: "system", text: `STOP: ${msg}` });
    } catch {
      /* ignore */
    }
  };

  const handleTierSwitch = async (tierKey: string) => {
    if (!isTauriRuntime()) return;
    await setActiveTier(tierKey);
    await refreshBootstrap();
  };

  const handleWipe = async () => {
    if (!isTauriRuntime()) return;
    const confirmed = window.confirm(
      "Delete ALL local notes, chat history, and audit logs from this device? This cannot be undone."
    );
    if (!confirmed) return;
    const msg = await wipeAllData();
    setMessages([{ id: "wiped", role: "system", text: msg }]);
    setAudit([]);
  };

  const currentTier = info?.model_tiers[info.active_tier];

  return (
    <div className="hud-shell">
      <aside className="sidebar" aria-label="Main navigation">
        <div className="brand">
          <Orb state={orbState} compact />
          <div>
            <h1>JARVIS</h1>
            <small>Local-First · v{info?.version ?? "0.1.0"}</small>
          </div>
        </div>

        <nav className="nav">
          <button
            type="button"
            className={`nav-btn ${tab === "chat" ? "active" : ""}`}
            onClick={() => setTab("chat")}
          >
            <MessageSquare size={16} aria-hidden="true" /> Chat
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "models" ? "active" : ""}`}
            onClick={() => setTab("models")}
          >
            <Cpu size={16} aria-hidden="true" /> Models & Hardware
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "audit" ? "active" : ""}`}
            onClick={() => setTab("audit")}
          >
            <Activity size={16} aria-hidden="true" /> Activity Log
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "privacy" ? "active" : ""}`}
            onClick={() => setTab("privacy")}
          >
            <Shield size={16} aria-hidden="true" /> Permissions
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
          >
            <Settings size={16} aria-hidden="true" /> Settings
          </button>
        </nav>

        <button
          type="button"
          className="stop-btn"
          onClick={() => void handleStop()}
          aria-label="Emergency stop (Escape)"
        >
          <OctagonX size={18} aria-hidden="true" /> STOP
        </button>
      </aside>

      <main className="main">
        <header className="topbar">
          <div className="badges">
            <span className={`pill ${info?.offline_only !== false ? "ok" : "warn"}`}>
              {info?.offline_only !== false ? "Offline-Only" : "Hybrid"}
            </span>
            <span className={`pill ${info?.llm_online ? "ok" : "warn"}`}>
              LLM: {info?.llm_online ? "Connected" : "Fast-Path Only"}
            </span>
            {currentTier && (
              <span className="pill">
                {info?.active_tier} · {currentTier.model_id}
              </span>
            )}
          </div>
          <span className="small muted">Esc = Stop · Zero Telemetry</span>
        </header>

        <div className="content">
          {runtimeNote && (
            <div className="card" role="alert">
              <span className="small accent-warn">{runtimeNote}</span>
            </div>
          )}

          {tab === "chat" && (
            <>
              <Orb state={orbState} />
              <div className="quick-chips" aria-label="Example commands">
                {QUICK_PROMPTS.map((q) => (
                  <button
                    key={q}
                    type="button"
                    className="chip"
                    onClick={() => void handleSend(q)}
                  >
                    {q}
                  </button>
                ))}
              </div>
              <section className="chat-list" aria-live="polite" aria-label="Conversation">
                {messages.map((m) => (
                  <article
                    key={m.id}
                    className={`bubble ${m.role} ${m.status === "blocked" ? "blocked" : ""} ${
                      m.status === "error" ? "error" : ""
                    }`}
                  >
                    {m.text}
                    {m.meta && <span className="bubble-meta">{m.meta}</span>}
                  </article>
                ))}
              </section>
            </>
          )}

          {tab === "models" && (
            <>
              <div className="card">
                <h2>Detected Hardware</h2>
                {info ? (
                  <>
                    <div className="kv">
                      <span className="muted">OS</span>
                      <span>
                        {info.hardware.os} {info.hardware.os_version} ({info.hardware.arch})
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">CPU</span>
                      <span>
                        {info.hardware.cpu_brand} ({info.hardware.cpu_cores} cores)
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">RAM (Available / Total)</span>
                      <span>
                        {info.hardware.ram_available_gb} / {info.hardware.ram_total_gb} GB
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">Disk Free / Total</span>
                      <span>
                        {info.hardware.disk_free_gb} / {info.hardware.disk_total_gb} GB
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">Auto-Recommended Tier</span>
                      <span className="pill ok">{info.hardware.recommended_tier}</span>
                    </div>
                  </>
                ) : (
                  <p className="muted small">Hardware probe available inside Tauri desktop app.</p>
                )}
              </div>

              <div className="grid-2">
                {info &&
                  Object.entries(info.model_tiers).map(([key, t]) => {
                    const active = info.active_tier === key;
                    return (
                      <div key={key} className="card">
                        <h3>
                          {key} {active && <span className="pill ok">Active</span>}
                        </h3>
                        <p className="small muted">{t.label}</p>
                        <div className="kv">
                          <span className="muted">Model</span>
                          <span>{t.model_id}</span>
                        </div>
                        <div className="kv">
                          <span className="muted">Download</span>
                          <span>~{t.approx_download_gb} GB</span>
                        </div>
                        <div className="kv">
                          <span className="muted">Context</span>
                          <span>{t.context_length}</span>
                        </div>
                        <div className="kv">
                          <span className="muted">License</span>
                          <span className="small">{t.license}</span>
                        </div>
                        <div className="kv">
                          <span className="muted">SHA-256</span>
                          <span className="small">
                            {t.sha256 ? `${t.sha256.slice(0, 12)}…` : "Pending"}
                          </span>
                        </div>
                        <button
                          type="button"
                          className={`btn ${active ? "btn-ghost" : "btn-primary"}`}
                          disabled={active}
                          style={{ marginTop: 10, width: "100%" }}
                          onClick={() => void handleTierSwitch(key)}
                        >
                          {active ? "Selected" : `Use ${key}`}
                        </button>
                      </div>
                    );
                  })}
              </div>
            </>
          )}

          {tab === "audit" && (
            <div className="card">
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                <h2>Activity Log (Secrets Redacted)</h2>
                <button type="button" className="btn btn-ghost" onClick={() => void refreshAudit()}>
                  Refresh
                </button>
              </div>
              {audit.length === 0 ? (
                <p className="muted small">No events recorded yet.</p>
              ) : (
                <table className="audit-table">
                  <thead>
                    <tr>
                      <th>Time</th>
                      <th>Event</th>
                      <th>Tool</th>
                      <th>Status</th>
                      <th>Source</th>
                    </tr>
                  </thead>
                  <tbody>
                    {audit.map((row, idx) => (
                      <tr key={`${row.ts}-${idx}`}>
                        <td className="muted">{row.ts.slice(11, 19)}</td>
                        <td>{row.event}</td>
                        <td>{row.tool_name ?? "—"}</td>
                        <td>{row.status}</td>
                        <td>{row.source ?? "—"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}

          {tab === "privacy" && (
            <>
              <div className="card">
                <h2>Permission Policy (Fail-Closed)</h2>
                <div className="kv">
                  <span className="muted">Auto-allow</span>
                  <span>{info?.auto_allow.join(", ") ?? "read, navigate"}</span>
                </div>
                <div className="kv">
                  <span className="muted">Require on-screen approval</span>
                  <span>{info?.require_approval.join(", ") ?? "write, execute, sensitive"}</span>
                </div>
                <div className="kv">
                  <span className="muted">Disabled (offline-first)</span>
                  <span className="pill danger">{info?.disabled.join(", ") ?? "external"}</span>
                </div>
                <p className="small muted" style={{ marginTop: 10 }}>
                  Voice alone can never approve destructive actions. Passwords, API keys, and card numbers are blocked from memory storage and redacted from audit logs.
                </p>
              </div>

              <div className="card">
                <h2>One-Click Data Wipe</h2>
                <p className="small muted">
                  Permanently deletes local SQLite notes, chat history, and audit logs on this device. No cloud copies exist.
                </p>
                <button type="button" className="btn btn-danger" onClick={() => void handleWipe()}>
                  <Trash2 size={14} aria-hidden="true" style={{ marginRight: 6 }} />
                  Wipe All Local Data
                </button>
              </div>
            </>
          )}

          {tab === "settings" && (
            <div className="card">
              <h2>Local Storage & Endpoint</h2>
              <div className="kv">
                <span className="muted">Local LLM endpoint</span>
                <span>{info?.llm_endpoint ?? "http://127.0.0.1:8080/v1/chat/completions"}</span>
              </div>
              <div className="kv">
                <span className="muted">Device data folder</span>
                <span className="small">{info?.data_dir ?? "OS app data directory"}</span>
              </div>
              <div className="kv">
                <span className="muted">Telemetry / cloud upload</span>
                <span className="pill ok">None (0 bytes sent)</span>
              </div>
              <div className="kv">
                <span className="muted">Motion</span>
                <span>Respects OS reduced-motion setting</span>
              </div>
            </div>
          )}
        </div>

        {tab === "chat" && (
          <form
            className="composer"
            onSubmit={(e) => {
              e.preventDefault();
              void handleSend();
            }}
          >
            <input
              type="text"
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="Ask in English, Hinglish, or Hindi (e.g. calc 25*16, system info)…"
              aria-label="Message input"
              disabled={busy}
            />
            <button type="submit" className="btn btn-primary" disabled={busy || !input.trim()}>
              <Send size={15} aria-hidden="true" style={{ marginRight: 6 }} />
              Send
            </button>
          </form>
        )}
      </main>

      {pending && <ApprovalModal approval={pending} onDecision={(ok) => void handleApproval(ok)} />}
    </div>
  );
}
