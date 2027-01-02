import { useEffect, useRef, useState } from "react";
import {
  Activity,
  CalendarCheck,
  Cpu,
  FileText,
  MessageSquare,
  Mic,
  MicOff,
  OctagonX,
  Send,
  Settings,
  Shield,
  Sparkles,
  Trash2,
  Volume2,
  VolumeX,
} from "lucide-react";
import {
  beginVoiceListen,
  deleteLocalModel,
  emergencyStop,
  endVoiceListen,
  getAuditLog,
  getBootstrap,
  getSidecarStatus,
  getVoiceStatus,
  importLocalModel,
  interruptVoice,
  isTauriRuntime,
  listLocalModels,
  resolveApproval,
  sendMessage,
  setActiveTier,
  setVoiceSettings,
  speakText,
  startSidecar,
  stopSidecar,
  transcribeAudioBytes,
  transcribeAudioFile,
  wipeAllData,
} from "./api";
import { MicRecorder } from "./audio/micRecorder";
import { ApprovalModal } from "./components/ApprovalModal";
import { AssistantTab } from "./components/AssistantTab";
import { DocumentsTab } from "./components/DocumentsTab";
import { Orb } from "./components/Orb";
import { ProductivityTab } from "./components/ProductivityTab";
import type {
  AuditEntry,
  BootstrapInfo,
  ChatBubble,
  ModelStatus,
  OrbState,
  PendingApproval,
  SidecarStatus,
  VoiceStatus,
} from "./types";

type TabId =
  | "chat"
  | "productivity"
  | "documents"
  | "assistant"
  | "models"
  | "audit"
  | "privacy"
  | "settings";

const QUICK_PROMPTS = [
  "calc 15% of 2400",
  "10 km ko miles me badlo",
  "system info",
  "note likho buy laptop stand tomorrow",
  "notes dhundho laptop",
];

function matchesShortcut(e: KeyboardEvent, shortcut: string): boolean {
  const parts = shortcut.split("+").map((p) => p.trim().toLowerCase());
  if (parts.length < 2) return false;
  const key = parts[parts.length - 1];
  const mods = parts.slice(0, -1);
  const needCtrl = mods.includes("ctrl") || mods.includes("control");
  const needAlt = mods.includes("alt") || mods.includes("option");
  const needShift = mods.includes("shift");
  const needMeta = mods.includes("meta") || mods.includes("super") || mods.includes("cmd");
  if (e.ctrlKey !== needCtrl || e.altKey !== needAlt || e.shiftKey !== needShift || e.metaKey !== needMeta) {
    return false;
  }
  const pressed = e.key === " " ? "space" : e.key.toLowerCase();
  return pressed === key;
}

export default function App() {
  const [tab, setTab] = useState<TabId>("chat");
  const [info, setInfo] = useState<BootstrapInfo | null>(null);
  const [models, setModels] = useState<Record<string, ModelStatus>>({});
  const [sidecar, setSidecar] = useState<SidecarStatus | null>(null);
  const [voice, setVoice] = useState<VoiceStatus | null>(null);
  const [micLevel, setMicLevel] = useState(0);
  const recorderRef = useRef<MicRecorder | null>(null);
  const [shortcutDraft, setShortcutDraft] = useState("Ctrl+Alt+J");
  const [wavPath, setWavPath] = useState("");
  const [voiceMsg, setVoiceMsg] = useState<string | null>(null);
  const [inputChannel, setInputChannel] = useState<"text" | "voice">("text");
  const [importPaths, setImportPaths] = useState<Record<string, string>>({});
  const [modelMsg, setModelMsg] = useState<string | null>(null);
  const [modelBusy, setModelBusy] = useState(false);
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

  const refreshModelsAndSidecar = async (verifyHash = false) => {
    if (!isTauriRuntime()) return;
    try {
      const [mList, sStat] = await Promise.all([
        listLocalModels(verifyHash),
        getSidecarStatus(),
      ]);
      const map: Record<string, ModelStatus> = {};
      for (const m of mList) map[m.tier_id] = m;
      setModels(map);
      setSidecar(sStat);
    } catch (err) {
      setModelMsg(`Status check failed: ${String(err)}`);
    }
  };

  const refreshVoice = async () => {
    if (!isTauriRuntime()) return;
    try {
      const v = await getVoiceStatus();
      setVoice(v);
      setShortcutDraft(v.push_to_talk_shortcut);
      if (v.speaking) setOrbState("speaking");
      else if (v.listening) setOrbState("listening");
    } catch (err) {
      setVoiceMsg(`Voice status failed: ${String(err)}`);
    }
  };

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
      void refreshModelsAndSidecar(false);
      void refreshVoice();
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
    return () => {
      recorderRef.current?.cancel();
    };
  }, []);

  useEffect(() => {
    if (tab === "audit") void refreshAudit();
    if (tab === "models") void refreshModelsAndSidecar(false);
    if (tab === "settings") void refreshVoice();
  }, [tab]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void handleStop();
        return;
      }
      const sc = voice?.push_to_talk_shortcut ?? "Ctrl+Alt+J";
      if (matchesShortcut(e, sc)) {
        e.preventDefault();
        void handleTogglePtt();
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
    const channel = rawText ? "text" : inputChannel;
    setInput("");
    setInputChannel("text");
    pushBubble({ role: "user", text, meta: channel === "voice" ? "voice transcript" : undefined });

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
      const res = await sendMessage(text, channel);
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
      if (voice?.tts_enabled && voice.tts_available && res.status === "ok") {
        setOrbState("speaking");
        try {
          await speakText(res.reply);
          void refreshVoice();
        } catch {
          setOrbState("idle");
        }
        window.setTimeout(() => void refreshVoice(), 800);
        window.setTimeout(() => setOrbState("idle"), 2400);
      } else {
        setOrbState("idle");
      }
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

  const finishRecordedClip = async (wavBytes: Uint8Array, durationMs: number) => {
    setMicLevel(0);
    setOrbState("thinking");
    setVoiceMsg(`Captured ${(durationMs / 1000).toFixed(1)}s clip — transcribing locally via whisper.cpp…`);
    try {
      const st = await endVoiceListen();
      setVoice(st);
      const transcript = await transcribeAudioBytes(wavBytes);
      setInput(transcript);
      setInputChannel("voice");
      setTab("chat");
      setVoiceMsg("Voice transcript ready in chat input — review before sending.");
      setOrbState("idle");
    } catch (err) {
      setVoiceMsg(`Voice STT failed: ${String(err)}`);
      setOrbState("idle");
      void refreshVoice();
    }
  };

  const handleTogglePtt = async () => {
    if (!isTauriRuntime()) {
      setVoiceMsg("Push-to-talk backend runs inside the packaged desktop app.");
      return;
    }
    if (recorderRef.current?.isRecording || voice?.listening) {
      const clip = recorderRef.current?.stop() ?? null;
      if (clip) {
        await finishRecordedClip(clip.wavBytes, clip.durationMs);
      } else {
        setMicLevel(0);
        const st = await endVoiceListen();
        setVoice(st);
        setOrbState("idle");
        setVoiceMsg("No audio captured.");
      }
      return;
    }
    try {
      const st = await beginVoiceListen();
      setVoice(st);
      setOrbState("listening");
      if (!recorderRef.current) {
        recorderRef.current = new MicRecorder();
      }
      await recorderRef.current.start({
        vadEnabled: st.vad_enabled,
        onLevel: (lvl) => setMicLevel(lvl),
        onAutoStop: (wavBytes, durationMs) => {
          void finishRecordedClip(wavBytes, durationMs);
        },
      });
      setVoiceMsg(
        `Listening (${st.push_to_talk_shortcut})… ${
          st.vad_enabled ? "Auto-stop on silence is ON." : "Press Stop Mic when done."
        }`
      );
    } catch (err) {
      recorderRef.current?.cancel();
      setMicLevel(0);
      try {
        setVoice(await endVoiceListen());
      } catch {
        /* ignore cleanup error */
      }
      setVoiceMsg(String(err));
      setOrbState("idle");
    }
  };

  const handleToggleMute = async () => {
    if (!isTauriRuntime()) return;
    try {
      if (!voice?.muted) {
        recorderRef.current?.cancel();
        setMicLevel(0);
      }
      const st = await setVoiceSettings({ muted: !voice?.muted });
      setVoice(st);
      if (st.muted) setOrbState("idle");
      setVoiceMsg(st.muted ? "Microphone muted." : "Microphone unmuted.");
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleToggleVad = async () => {
    if (!isTauriRuntime()) return;
    try {
      const st = await setVoiceSettings({ vadEnabled: !voice?.vad_enabled });
      setVoice(st);
      setVoiceMsg(st.vad_enabled ? "Silence auto-stop (VAD) enabled." : "Silence auto-stop (VAD) disabled.");
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleSelectLanguage = async (lang: string) => {
    if (!isTauriRuntime()) return;
    try {
      const st = await setVoiceSettings({ language: lang });
      setVoice(st);
      setVoiceMsg(`STT language set to ${st.language}.`);
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleToggleTts = async () => {
    if (!isTauriRuntime()) return;
    try {
      const st = await setVoiceSettings({ ttsEnabled: !voice?.tts_enabled });
      setVoice(st);
      setVoiceMsg(st.tts_enabled ? "OS-native TTS enabled." : "TTS disabled.");
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleInterruptVoice = async () => {
    setOrbState("idle");
    if (!isTauriRuntime()) return;
    try {
      await interruptVoice();
      await refreshVoice();
      setVoiceMsg("Speech interrupted.");
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleSaveShortcut = async () => {
    if (!isTauriRuntime()) return;
    try {
      const st = await setVoiceSettings({ pushToTalkShortcut: shortcutDraft });
      setVoice(st);
      setVoiceMsg(`Shortcut updated to ${st.push_to_talk_shortcut}.`);
    } catch (err) {
      setVoiceMsg(`Invalid shortcut: ${String(err)}`);
    }
  };

  const handleSelectMic = async (micName: string) => {
    if (!isTauriRuntime()) return;
    try {
      const st = await setVoiceSettings({ selectedMic: micName });
      setVoice(st);
    } catch (err) {
      setVoiceMsg(String(err));
    }
  };

  const handleTranscribeWav = async () => {
    if (!isTauriRuntime() || !wavPath.trim()) return;
    setOrbState("thinking");
    setVoiceMsg("Transcribing local .wav via whisper.cpp…");
    try {
      const transcript = await transcribeAudioFile(wavPath.trim());
      setInput(transcript);
      setInputChannel("voice");
      setTab("chat");
      setVoiceMsg("Transcript ready in chat input — review before sending.");
      setOrbState("idle");
    } catch (err) {
      setVoiceMsg(`STT failed: ${String(err)}`);
      setOrbState("idle");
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
    recorderRef.current?.cancel();
    setMicLevel(0);
    setPending(null);
    setBusy(false);
    setOrbState("idle");
    if (!isTauriRuntime()) return;
    try {
      const msg = await emergencyStop();
      await refreshVoice();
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

  const handleStartSidecar = async () => {
    if (!isTauriRuntime() || modelBusy) return;
    setModelBusy(true);
    setModelMsg(null);
    try {
      const st = await startSidecar();
      setSidecar(st);
      setModelMsg(`Started llama-server (PID ${st.pid ?? "?"}, threads=${st.threads}).`);
      await refreshBootstrap();
    } catch (err) {
      setModelMsg(`Start failed: ${String(err)}`);
    } finally {
      setModelBusy(false);
    }
  };

  const handleStopSidecar = async () => {
    if (!isTauriRuntime() || modelBusy) return;
    setModelBusy(true);
    try {
      await stopSidecar();
      setModelMsg("Local AI engine stopped.");
      await refreshModelsAndSidecar(false);
      await refreshBootstrap();
    } catch (err) {
      setModelMsg(`Stop failed: ${String(err)}`);
    } finally {
      setModelBusy(false);
    }
  };

  const handleImportModel = async (tierKey: string) => {
    const src = (importPaths[tierKey] ?? "").trim();
    if (!isTauriRuntime() || !src || modelBusy) return;
    setModelBusy(true);
    setModelMsg(`Verifying SHA-256 & importing ${tierKey}…`);
    try {
      const res = await importLocalModel(src, tierKey);
      setModelMsg(`Imported ${res.file_name} (${res.integrity}).`);
      setImportPaths((prev) => ({ ...prev, [tierKey]: "" }));
      await refreshModelsAndSidecar(false);
    } catch (err) {
      setModelMsg(`Import rejected: ${String(err)}`);
    } finally {
      setModelBusy(false);
    }
  };

  const handleDeleteModel = async (tierKey: string) => {
    if (!isTauriRuntime() || modelBusy) return;
    const ok = window.confirm(`Delete installed model file for ${tierKey} from this device?`);
    if (!ok) return;
    setModelBusy(true);
    try {
      await deleteLocalModel(tierKey);
      setModelMsg(`Deleted model for ${tierKey}.`);
      await refreshModelsAndSidecar(false);
    } catch (err) {
      setModelMsg(`Delete failed: ${String(err)}`);
    } finally {
      setModelBusy(false);
    }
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
            className={`nav-btn ${tab === "productivity" ? "active" : ""}`}
            onClick={() => setTab("productivity")}
          >
            <CalendarCheck size={16} aria-hidden="true" /> Productivity
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "documents" ? "active" : ""}`}
            onClick={() => setTab("documents")}
          >
            <FileText size={16} aria-hidden="true" /> Documents
          </button>
          <button
            type="button"
            className={`nav-btn ${tab === "assistant" ? "active" : ""}`}
            onClick={() => setTab("assistant")}
          >
            <Sparkles size={16} aria-hidden="true" /> Proactive & OCR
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

          {tab === "productivity" && <ProductivityTab />}

          {tab === "documents" && <DocumentsTab />}

          {tab === "assistant" && <AssistantTab />}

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

              <div className="card">
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <h2>Local AI Engine (llama-server)</h2>
                  <div style={{ display: "flex", gap: 8 }}>
                    <button
                      type="button"
                      className="btn btn-primary"
                      disabled={modelBusy || Boolean(sidecar?.running)}
                      onClick={() => void handleStartSidecar()}
                    >
                      Start Engine
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger"
                      disabled={modelBusy || !sidecar?.running}
                      onClick={() => void handleStopSidecar()}
                    >
                      Stop
                    </button>
                    <button
                      type="button"
                      className="btn btn-ghost"
                      disabled={modelBusy}
                      onClick={() => void refreshModelsAndSidecar(true)}
                    >
                      Verify SHA-256
                    </button>
                  </div>
                </div>
                {sidecar ? (
                  <>
                    <div className="kv">
                      <span className="muted">Status</span>
                      <span className={`pill ${sidecar.running ? "ok" : "warn"}`}>
                        {sidecar.running ? `Running (PID ${sidecar.pid ?? "?"})` : "Stopped"}
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">Binary</span>
                      <span className="small">
                        {sidecar.binary_found ? sidecar.binary_path : "Not found in app data bin/"}
                      </span>
                    </div>
                    <div className="kv">
                      <span className="muted">CPU Threads (safe cap)</span>
                      <span>{sidecar.threads}</span>
                    </div>
                    <div className="kv">
                      <span className="muted">Endpoint</span>
                      <span className="small">{sidecar.endpoint}</span>
                    </div>
                  </>
                ) : (
                  <p className="muted small">Sidecar engine controls are active inside the desktop app.</p>
                )}
                {modelMsg && (
                  <p className="small" style={{ marginTop: 10, color: "var(--accent)" }}>
                    {modelMsg}
                  </p>
                )}
              </div>

              <div className="grid-2">
                {info &&
                  Object.entries(info.model_tiers).map(([key, t]) => {
                    const active = info.active_tier === key;
                    const ms = models[key];
                    const badgeClass =
                      ms?.integrity === "verified"
                        ? "ok"
                        : ms?.integrity === "mismatch"
                        ? "danger"
                        : "warn";
                    return (
                      <div key={key} className="card">
                        <h3>
                          {key} {active && <span className="pill ok">Active</span>}{" "}
                          {ms && <span className={`pill ${badgeClass}`}>{ms.integrity}</span>}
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
                        <div style={{ display: "flex", gap: 6, marginTop: 10 }}>
                          <input
                            type="text"
                            value={importPaths[key] ?? ""}
                            onChange={(e) =>
                              setImportPaths((prev) => ({ ...prev, [key]: e.target.value }))
                            }
                            placeholder="Local GGUF path (disk/USB)…"
                            aria-label={`Local GGUF path for ${key}`}
                            style={{
                              flex: 1,
                              minWidth: 0,
                              padding: "7px 9px",
                              borderRadius: 8,
                              border: "1px solid var(--border)",
                              background: "var(--bg)",
                              color: "var(--text)",
                              fontSize: 12,
                            }}
                          />
                          <button
                            type="button"
                            className="btn btn-ghost"
                            disabled={modelBusy || !(importPaths[key] ?? "").trim()}
                            onClick={() => void handleImportModel(key)}
                          >
                            Import
                          </button>
                        </div>
                        <div style={{ display: "flex", gap: 8, marginTop: 8 }}>
                          <button
                            type="button"
                            className={`btn ${active ? "btn-ghost" : "btn-primary"}`}
                            disabled={active}
                            style={{ flex: 1 }}
                            onClick={() => void handleTierSwitch(key)}
                          >
                            {active ? "Selected" : `Use ${key}`}
                          </button>
                          {ms?.installed && (
                            <button
                              type="button"
                              className="btn btn-danger"
                              disabled={modelBusy}
                              onClick={() => void handleDeleteModel(key)}
                              aria-label={`Delete model for ${key}`}
                            >
                              <Trash2 size={14} aria-hidden="true" />
                            </button>
                          )}
                        </div>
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
            <>
              <div className="card">
                <h2>Voice Engine (Phase 2.1)</h2>
                <div className="kv">
                  <span className="muted">Push-to-Talk Shortcut</span>
                  <div style={{ display: "flex", gap: 6 }}>
                    <input
                      type="text"
                      value={shortcutDraft}
                      onChange={(e) => setShortcutDraft(e.target.value)}
                      aria-label="Push-to-talk shortcut"
                      style={{
                        width: 130,
                        padding: "4px 8px",
                        borderRadius: 6,
                        border: "1px solid var(--border)",
                        background: "var(--bg)",
                        color: "var(--text)",
                        fontSize: 12,
                      }}
                    />
                    <button type="button" className="btn btn-ghost" onClick={() => void handleSaveShortcut()}>
                      Save
                    </button>
                  </div>
                </div>
                <div className="kv">
                  <span className="muted">STT Language</span>
                  <select
                    value={voice?.language ?? "auto"}
                    onChange={(e) => void handleSelectLanguage(e.target.value)}
                    aria-label="STT language"
                    style={{
                      padding: "4px 8px",
                      borderRadius: 6,
                      border: "1px solid var(--border)",
                      background: "var(--bg)",
                      color: "var(--text)",
                      fontSize: 12,
                    }}
                  >
                    <option value="auto">Auto (English / Hindi / Hinglish)</option>
                    <option value="en">English (en)</option>
                    <option value="hi">Hindi (hi)</option>
                  </select>
                </div>
                <div className="kv">
                  <span className="muted">Silence Auto-Stop (VAD)</span>
                  <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                    <span className={`pill ${voice?.vad_enabled !== false ? "ok" : "warn"}`}>
                      {voice?.vad_enabled !== false ? "ON (1.2s silence)" : "OFF (manual stop)"}
                    </span>
                    <button type="button" className="btn btn-ghost" onClick={() => void handleToggleVad()}>
                      {voice?.vad_enabled !== false ? "Disable" : "Enable"}
                    </button>
                  </div>
                </div>
                <div className="kv">
                  <span className="muted">Wake word ("Hey Jarvis")</span>
                  <span className="pill warn">OFF by default (Phase 5)</span>
                </div>
                <div className="kv">
                  <span className="muted">Echo Suppression</span>
                  <span className="pill ok">
                    {voice?.echo_suppression !== false ? "ON (mic blocked during TTS)" : "OFF"}
                  </span>
                </div>
                <div className="kv">
                  <span className="muted">OS-Native TTS</span>
                  <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
                    <span className="small">
                      {voice ? `${voice.tts_backend} (${voice.tts_available ? "ready" : "missing"})` : "Desktop only"}
                    </span>
                    <button type="button" className="btn btn-ghost" onClick={() => void handleToggleTts()}>
                      {voice?.tts_enabled ? "Disable" : "Enable"}
                    </button>
                  </div>
                </div>
                <div className="kv">
                  <span className="muted">STT (whisper.cpp)</span>
                  <span className="small">
                    {voice
                      ? `bin: ${voice.whisper_binary_found ? "found" : "missing"} · model (${voice.stt_model_name}): ${voice.stt_model_found ? "found" : "missing"}`
                      : "Desktop only"}
                  </span>
                </div>
                <div className="kv">
                  <span className="muted">Microphone Device</span>
                  <select
                    value={voice?.selected_mic ?? ""}
                    onChange={(e) => void handleSelectMic(e.target.value)}
                    aria-label="Select microphone"
                    style={{
                      padding: "4px 8px",
                      borderRadius: 6,
                      border: "1px solid var(--border)",
                      background: "var(--bg)",
                      color: "var(--text)",
                      fontSize: 12,
                      maxWidth: 240,
                    }}
                  >
                    <option value="">System Default</option>
                    {voice?.input_devices.map((d) => (
                      <option key={d.id} value={d.name}>
                        {d.name}
                      </option>
                    ))}
                  </select>
                </div>
                <div style={{ display: "flex", gap: 8, marginTop: 10 }}>
                  <input
                    type="text"
                    value={wavPath}
                    onChange={(e) => setWavPath(e.target.value)}
                    placeholder="Transcribe local .wav file (preview before sending)…"
                    aria-label="Local WAV file path for STT"
                    style={{
                      flex: 1,
                      minWidth: 0,
                      padding: "7px 10px",
                      borderRadius: 8,
                      border: "1px solid var(--border)",
                      background: "var(--bg)",
                      color: "var(--text)",
                      fontSize: 12,
                    }}
                  />
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={!wavPath.trim()}
                    onClick={() => void handleTranscribeWav()}
                  >
                    Transcribe
                  </button>
                </div>
                <p className="small muted" style={{ marginTop: 8 }}>
                  Recorded clips stay in memory, use ephemeral 16 kHz mono WAV files deleted immediately after whisper.cpp finishes, and never auto-execute destructive actions. Shortcut works while the window is focused.
                </p>
                {voiceMsg && (
                  <p className="small" style={{ marginTop: 6, color: "var(--accent)" }}>
                    {voiceMsg}
                  </p>
                )}
              </div>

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
            </>
          )}
        </div>

        {tab === "chat" && (
          <>
            {voice?.listening && (
              <div style={{ padding: "6px 20px 0" }} aria-label="Microphone input level">
                <div
                  style={{
                    height: 4,
                    borderRadius: 4,
                    background: "var(--border)",
                    overflow: "hidden",
                  }}
                >
                  <div
                    style={{
                      height: "100%",
                      width: `${Math.max(4, Math.round(micLevel * 100))}%`,
                      background: "var(--accent)",
                      transition: "width 80ms linear",
                    }}
                  />
                </div>
              </div>
            )}
            {voiceMsg && (
              <div style={{ padding: "4px 20px 0", fontSize: 12, color: "var(--accent)" }}>
                {voiceMsg}
              </div>
            )}
            <form
              className="composer"
              onSubmit={(e) => {
                e.preventDefault();
                void handleSend();
              }}
            >
              <button
                type="button"
                className={`btn ${voice?.muted ? "btn-danger" : "btn-ghost"}`}
                onClick={() => void handleToggleMute()}
                aria-label={voice?.muted ? "Unmute microphone" : "Mute microphone"}
                title={voice?.muted ? "Unmute mic" : "Mute mic"}
              >
                {voice?.muted ? <MicOff size={16} aria-hidden="true" /> : <Mic size={16} aria-hidden="true" />}
              </button>
              <button
                type="button"
                className={`btn ${voice?.listening ? "btn-danger" : "btn-ghost"}`}
                onClick={() => void handleTogglePtt()}
                aria-label={`Push to talk (${voice?.push_to_talk_shortcut ?? "Ctrl+Alt+J"})`}
                title={`Push to talk (${voice?.push_to_talk_shortcut ?? "Ctrl+Alt+J"})`}
              >
                {voice?.listening ? "Stop Mic" : "PTT"}
              </button>
              {voice?.speaking && (
                <button
                  type="button"
                  className="btn btn-danger"
                  onClick={() => void handleInterruptVoice()}
                  aria-label="Interrupt speech"
                  title="Interrupt speech"
                >
                  <VolumeX size={16} aria-hidden="true" />
                </button>
              )}
              {!voice?.speaking && (
                <button
                  type="button"
                  className="btn btn-ghost"
                  onClick={() => void handleToggleTts()}
                  aria-label={voice?.tts_enabled ? "Mute TTS replies" : "Enable TTS replies"}
                  title={voice?.tts_enabled ? "TTS ON" : "TTS OFF"}
                >
                  {voice?.tts_enabled ? <Volume2 size={16} aria-hidden="true" /> : <VolumeX size={16} aria-hidden="true" />}
                </button>
              )}
              <input
                type="text"
                value={input}
                onChange={(e) => {
                  setInput(e.target.value);
                  setInputChannel("text");
                }}
                placeholder="Ask in English, Hinglish, or Hindi (e.g. calc 25*16, system info)…"
                aria-label="Message input"
                disabled={busy}
              />
              <button type="submit" className="btn btn-primary" disabled={busy || !input.trim()}>
                <Send size={15} aria-hidden="true" style={{ marginRight: 6 }} />
                Send
              </button>
            </form>
          </>
        )}
      </main>

      {pending && <ApprovalModal approval={pending} onDecision={(ok) => void handleApproval(ok)} />}
    </div>
  );
}
