import { useEffect, useState } from "react";
import { AlertTriangle, FolderSync, Search, Trash2 } from "lucide-react";
import {
  askDocuments,
  deleteIndexedDoc,
  indexAllDocuments,
  indexDocument,
  isTauriRuntime,
  listIndexedDocs,
  listWorkspaceDocs,
} from "../api";
import type { DocQaResponse, IndexedDocRecord, WorkspaceDocEntry } from "../types";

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

function fmtBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function DocumentsTab() {
  const [workspaceDocs, setWorkspaceDocs] = useState<WorkspaceDocEntry[]>([]);
  const [indexedDocs, setIndexedDocs] = useState<IndexedDocRecord[]>([]);
  const [question, setQuestion] = useState("");
  const [qa, setQa] = useState<DocQaResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const refresh = async () => {
    if (!isTauriRuntime()) return;
    try {
      const [ws, idx] = await Promise.all([listWorkspaceDocs(), listIndexedDocs()]);
      setWorkspaceDocs(ws);
      setIndexedDocs(idx);
    } catch (err) {
      setStatusMsg(`Failed loading documents: ${String(err)}`);
    }
  };

  useEffect(() => {
    void refresh();
  }, []);

  const handleIndexOne = async (relPath: string) => {
    if (!isTauriRuntime() || busy) return;
    setBusy(true);
    try {
      const rec = await indexDocument(relPath);
      setStatusMsg(
        `Indexed ${rec.relative_path} (${rec.chunk_count} chunk(s))${
          rec.injection_warning ? " — WARNING: untrusted instruction-like text flagged!" : "."
        }`
      );
      await refresh();
    } catch (err) {
      setStatusMsg(`Index failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleIndexAll = async () => {
    if (!isTauriRuntime() || busy) return;
    setBusy(true);
    try {
      const recs = await indexAllDocuments();
      setStatusMsg(`Indexed ${recs.length} workspace document(s) locally into SQLite FTS5.`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Bulk index failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (docId: string) => {
    if (!isTauriRuntime() || busy) return;
    setBusy(true);
    try {
      await deleteIndexedDoc(docId);
      setStatusMsg("Removed document from local FTS5 index.");
      await refresh();
    } catch (err) {
      setStatusMsg(`Delete failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleAsk = async () => {
    const q = question.trim();
    if (!isTauriRuntime() || !q || busy) return;
    setBusy(true);
    setStatusMsg(null);
    try {
      const res = await askDocuments(q, 5);
      setQa(res);
    } catch (err) {
      setStatusMsg(`Document Q&A failed: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      {statusMsg && (
        <div className="card" role="status">
          <span className="small" style={{ color: "var(--accent)" }}>
            {statusMsg}
          </span>
        </div>
      )}

      <div className="card">
        <h2>Document Q&A & Cited Search (Local FTS5)</h2>
        <p className="small muted" style={{ marginBottom: 10 }}>
          Supports `.txt`, `.md`, `.csv`, `.tsv`, `.json`, `.log`, and text-based `.pdf` inside your sandboxed workspace folder. All excerpts are treated strictly as untrusted data (`&lt;untrusted_document&gt;` envelope).
        </p>
        <div style={{ display: "flex", gap: 8 }}>
          <input
            type="text"
            value={question}
            onChange={(e) => setQuestion(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") void handleAsk();
            }}
            placeholder="Ask a question about your indexed documents (English / हिंदी)…"
            aria-label="Ask indexed documents"
            style={inputStyle}
          />
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !question.trim()}
            onClick={() => void handleAsk()}
          >
            <Search size={14} aria-hidden="true" style={{ marginRight: 5 }} />
            Ask
          </button>
        </div>

        {qa && (
          <div style={{ marginTop: 12 }}>
            <div style={{ display: "flex", gap: 8, alignItems: "center", marginBottom: 6 }}>
              <span className={`pill ${qa.source === "llm_grounded" ? "ok" : "warn"}`}>
                {qa.source === "llm_grounded" ? "Grounded Local LLM" : "Offline Extractive"}
              </span>
              {qa.injection_warning && (
                <span className="pill danger">
                  <AlertTriangle size={12} aria-hidden="true" style={{ marginRight: 4 }} />
                  Prompt-injection pattern flagged in excerpt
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
              {qa.answer}
            </pre>
            {qa.hits.length > 0 && (
              <div style={{ marginTop: 8 }}>
                <div className="small muted" style={{ marginBottom: 4 }}>
                  Citations ({qa.hits.length})
                </div>
                {qa.hits.map((h) => (
                  <div key={h.chunk_id} className="kv" style={{ alignItems: "flex-start", gap: 8 }}>
                    <span className="small">
                      <strong>
                        [{h.relative_path} · {h.citation_ref}]
                      </strong>{" "}
                      {h.untrusted_flags.length > 0 && (
                        <span className="pill danger" style={{ marginRight: 6 }}>
                          flagged: {h.untrusted_flags.join(", ")}
                        </span>
                      )}
                      {h.content.slice(0, 180)}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </div>

      <div className="grid-2">
        <div className="card">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
            <h2>Workspace Files</h2>
            <div style={{ display: "flex", gap: 6 }}>
              <button type="button" className="btn btn-ghost" disabled={busy} onClick={() => void refresh()}>
                Refresh
              </button>
              <button type="button" className="btn btn-primary" disabled={busy} onClick={() => void handleIndexAll()}>
                <FolderSync size={13} aria-hidden="true" style={{ marginRight: 4 }} />
                Index All
              </button>
            </div>
          </div>
          {workspaceDocs.length === 0 ? (
            <p className="small muted">
              No supported files found in workspace yet. Place `.txt`, `.md`, `.csv`, `.json`, or `.pdf` files in your app data `workspace/` folder.
            </p>
          ) : (
            workspaceDocs.map((f) => (
              <div key={f.relative_path} className="kv">
                <span className="small">
                  {f.relative_path} <span className="muted">({f.file_type} · {fmtBytes(f.size_bytes)})</span>
                </span>
                <button
                  type="button"
                  className="btn btn-ghost"
                  disabled={busy}
                  onClick={() => void handleIndexOne(f.relative_path)}
                >
                  Index
                </button>
              </div>
            ))
          )}
        </div>

        <div className="card">
          <h2>Indexed Documents ({indexedDocs.length})</h2>
          {indexedDocs.length === 0 ? (
            <p className="small muted">Nothing indexed yet.</p>
          ) : (
            indexedDocs.map((d) => (
              <div key={d.id} className="kv">
                <span className="small">
                  {d.relative_path}{" "}
                  <span className="pill">{d.chunk_count} chunks</span>{" "}
                  {d.injection_warning && <span className="pill danger">untrusted flag</span>}
                  <span className="muted"> · {d.sha256.slice(0, 8)}…</span>
                </span>
                <button
                  type="button"
                  className="btn btn-danger"
                  disabled={busy}
                  aria-label={`Remove ${d.relative_path} from index`}
                  onClick={() => void handleDelete(d.id)}
                >
                  <Trash2 size={13} aria-hidden="true" />
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </>
  );
}
