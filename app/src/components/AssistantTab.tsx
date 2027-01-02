import { useEffect, useState } from "react";
import { AlertTriangle, Eye, RefreshCw, ShieldCheck, X } from "lucide-react";
import {
  dismissSuggestion,
  getOcrStatus,
  getProactiveSuggestions,
  isTauriRuntime,
  resetSuggestionDismissals,
  runOcrOnImage,
  setProactiveEnabled,
} from "../api";
import type { OcrResult, OcrStatus, ProactiveReport } from "../types";

const inputStyle: React.CSSProperties = {
  flex: 1,
  minWidth: 0,
  padding: "7px 10px",
  borderRadius: 8,
  border: "1px solid var(--border)",
  background: "var(--bg)",
  color: "var(--text)",
  fontSize: 12,
};

export function AssistantTab() {
  const [report, setReport] = useState<ProactiveReport | null>(null);
  const [ocrStatus, setOcrStatus] = useState<OcrStatus | null>(null);
  const [imagePath, setImagePath] = useState("");
  const [ocrLang, setOcrLang] = useState("eng");
  const [ocrResult, setOcrResult] = useState<OcrResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<string | null>(null);

  const refresh = async (ignoreQuiet = false) => {
    if (!isTauriRuntime()) return;
    try {
      const [rep, ocr] = await Promise.all([
        getProactiveSuggestions(ignoreQuiet),
        getOcrStatus(),
      ]);
      setReport(rep);
      setOcrStatus(ocr);
    } catch (err) {
      setMsg(`Failed loading status: ${String(err)}`);
    }
  };

  useEffect(() => {
    void refresh(false);
  }, []);

  const handleToggleProactive = async () => {
    if (!isTauriRuntime() || !report) return;
    try {
      await setProactiveEnabled(!report.enabled);
      await refresh(false);
    } catch (err) {
      setMsg(String(err));
    }
  };

  const handleDismiss = async (id: string) => {
    if (!isTauriRuntime()) return;
    try {
      await dismissSuggestion(id);
      await refresh(false);
    } catch (err) {
      setMsg(String(err));
    }
  };

  const handleReset = async () => {
    if (!isTauriRuntime()) return;
    try {
      await resetSuggestionDismissals();
      setMsg("Cleared dismissed suggestion cooldowns.");
      await refresh(false);
    } catch (err) {
      setMsg(String(err));
    }
  };

  const handleRunOcr = async () => {
    const p = imagePath.trim();
    if (!isTauriRuntime() || !p || busy) return;
    setBusy(true);
    setMsg(null);
    setOcrResult(null);
    try {
      const res = await runOcrOnImage(p, ocrLang);
      setOcrResult(res);
    } catch (err) {
      setMsg(`OCR failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      {msg && (
        <div className="card" role="status">
          <span className="small" style={{ color: "var(--accent)" }}>
            {msg}
          </span>
        </div>
      )}

      <div className="card">
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
          <h2>Proactive Suggestions (Local · Anti-Spam)</h2>
          <div style={{ display: "flex", gap: 6 }}>
            <button type="button" className="btn btn-ghost" onClick={() => void refresh(false)}>
              <RefreshCw size={13} aria-hidden="true" style={{ marginRight: 4 }} />
              Check
            </button>
            <button type="button" className="btn btn-ghost" onClick={() => void handleReset()}>
              Reset Dismissals
            </button>
            <button type="button" className="btn btn-primary" onClick={() => void handleToggleProactive()}>
              {report?.enabled === false ? "Enable" : "Disable"}
            </button>
          </div>
        </div>
        <div className="kv">
          <span className="muted">Quiet Hours</span>
          <span className={`pill ${report?.quiet_hours_active ? "warn" : "ok"}`}>
            {report
              ? `${report.quiet_hours_window} (${report.quiet_hours_active ? "active — paused" : "inactive"})`
              : "23:00–07:00"}
          </span>
        </div>
        <div className="kv">
          <span className="muted">Dismissed (cooldown active)</span>
          <span>{report?.dismissed_count ?? 0}</span>
        </div>
        {!report || report.suggestions.length === 0 ? (
          <p className="small muted" style={{ marginTop: 8 }}>
            {report?.quiet_hours_active
              ? "Quiet hours active — proactive suggestions paused."
              : "No active suggestions right now (max 3 per check, 60 min cooldown after dismiss)."}
          </p>
        ) : (
          <div style={{ marginTop: 8 }}>
            {report.suggestions.map((s) => (
              <div key={s.id} className="kv" style={{ gap: 8, alignItems: "flex-start" }}>
                <span className="small">
                  <span className={`pill ${s.severity === "warn" ? "warn" : "ok"}`} style={{ marginRight: 6 }}>
                    {s.category}
                  </span>
                  <strong>{s.title}</strong> — <span className="muted">{s.detail}</span>
                </span>
                <button
                  type="button"
                  className="btn btn-ghost"
                  aria-label={`Dismiss ${s.title}`}
                  onClick={() => void handleDismiss(s.id)}
                >
                  <X size={13} aria-hidden="true" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="card">
        <h2>Opt-In OCR Reader (Explicit User Action Only)</h2>
        <div className="kv">
          <span className="muted">Background Screen Capture</span>
          <span className="pill ok">OFF (zero silent screenshots)</span>
        </div>
        <div className="kv">
          <span className="muted">Tesseract Engine</span>
          <span className="small">
            {ocrStatus
              ? `${ocrStatus.tesseract_found ? "found" : "not installed"} · langs: ${
                  ocrStatus.languages.length > 0 ? ocrStatus.languages.join(", ") : "none detected"
                }`
              : "Desktop only"}
          </span>
        </div>
        <div className="kv">
          <span className="muted">License</span>
          <span className="small">{ocrStatus?.license ?? "Apache-2.0 (tesseract-ocr/tesseract + tessdata_fast)"}</span>
        </div>
        <div style={{ display: "flex", gap: 6, marginTop: 10 }}>
          <input
            type="text"
            value={imagePath}
            onChange={(e) => setImagePath(e.target.value)}
            placeholder="Local image path (.png, .jpg, .webp, .tiff)…"
            aria-label="Image path for OCR"
            style={inputStyle}
          />
          <select
            value={ocrLang}
            onChange={(e) => setOcrLang(e.target.value)}
            aria-label="OCR language"
            style={{ ...inputStyle, flex: "0 0 110px" }}
          >
            <option value="eng">eng</option>
            <option value="hin">hin</option>
            <option value="eng+hin">eng+hin</option>
          </select>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !imagePath.trim()}
            onClick={() => void handleRunOcr()}
          >
            <Eye size={14} aria-hidden="true" style={{ marginRight: 4 }} />
            Extract Text
          </button>
        </div>
        {ocrResult && (
          <div style={{ marginTop: 10 }}>
            <div style={{ display: "flex", gap: 8, alignItems: "center", marginBottom: 6 }}>
              <span className="pill ok">
                {ocrResult.source_label} ({ocrResult.lang})
              </span>
              {ocrResult.untrusted_flags.length > 0 && (
                <span className="pill danger">
                  <AlertTriangle size={12} aria-hidden="true" style={{ marginRight: 4 }} />
                  flagged: {ocrResult.untrusted_flags.join(", ")}
                </span>
              )}
            </div>
            <pre
              className="small"
              style={{
                padding: 10,
                borderRadius: 8,
                background: "var(--bg)",
                border: "1px solid var(--border)",
                whiteSpace: "pre-wrap",
              }}
            >
              {ocrResult.text}
            </pre>
          </div>
        )}
      </div>

      <div className="card">
        <h2>
          <ShieldCheck size={16} aria-hidden="true" style={{ marginRight: 6, verticalAlign: "middle" }} />
          Wake-Word & TTS License Audit (Live Verified)
        </h2>
        <div className="kv">
          <span className="muted">dscripka/openWakeWord</span>
          <span className="pill danger">Code: Apache-2.0 · hey_jarvis weights: CC-BY-NC-SA-4.0 (blocked)</span>
        </div>
        <div className="kv">
          <span className="muted">k2-fsa/sherpa-onnx</span>
          <span className="pill warn">Code: Apache-2.0 · KWS weights need per-pack audit (OFF)</span>
        </div>
        <div className="kv">
          <span className="muted">tesseract-ocr/tesseract + tessdata_fast</span>
          <span className="pill ok">Apache-2.0 (approved)</span>
        </div>
        <div className="kv">
          <span className="muted">hexgrad/Kokoro-82M (optional Tier 2/3 TTS)</span>
          <span className="pill ok">Apache-2.0 (re-verify voice packs before bundling)</span>
        </div>
        <p className="small muted" style={{ marginTop: 8 }}>
          Wake word stays OFF by default until a permissively licensed, audited keyword-spotting weight pack is verified.
        </p>
      </div>
    </>
  );
}
