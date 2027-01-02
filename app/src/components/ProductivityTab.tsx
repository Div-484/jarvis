import { useEffect, useState } from "react";
import { Check, Download, Play, Plus, Trash2, Upload } from "lucide-react";
import {
  addCalendarEvent,
  addReminder,
  addTodo,
  deleteCalendarEvent,
  deleteNote,
  deleteReminder,
  deleteRoutine,
  deleteTodo,
  exportCalendarIcs,
  exportMemoryJson,
  importCalendarIcs,
  importMemoryJson,
  isTauriRuntime,
  listCalendarEvents,
  listNotes,
  listReminders,
  listRoutines,
  listTodos,
  runRoutine,
  saveNoteDirect,
  saveRoutine,
  setReminderStatus,
  toggleTodo,
  updateNote,
} from "../api";
import type {
  CalendarEventRecord,
  NoteRecord,
  ReminderRecord,
  RoutineRecord,
  TodoRecord,
} from "../types";

const ROUTINE_STEP_OPTIONS = [
  { id: "system_info", label: "System info" },
  { id: "list_todos", label: "Open to-dos" },
  { id: "list_reminders", label: "Active reminders" },
  { id: "list_calendar", label: "Upcoming calendar" },
];

function downloadTextFile(filename: string, content: string, mime: string) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

function formatCountdown(dueIso: string, nowMs: number): string {
  const diffSec = Math.round((new Date(dueIso).getTime() - nowMs) / 1000);
  if (Number.isNaN(diffSec)) return dueIso.slice(0, 16);
  if (diffSec <= 0) return "Due now!";
  const h = Math.floor(diffSec / 3600);
  const m = Math.floor((diffSec % 3600) / 60);
  const s = diffSec % 60;
  if (h > 0) return `${h}h ${m}m ${s}s`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
}

const inputStyle: React.CSSProperties = {
  flex: 1,
  minWidth: 0,
  padding: "6px 9px",
  borderRadius: 7,
  border: "1px solid var(--border)",
  background: "var(--bg)",
  color: "var(--text)",
  fontSize: 12,
};

export function ProductivityTab() {
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [nowMs, setNowMs] = useState(Date.now());

  const [reminders, setReminders] = useState<ReminderRecord[]>([]);
  const [timerTitle, setTimerTitle] = useState("");
  const [timerMinutes, setTimerMinutes] = useState("5");

  const [todos, setTodos] = useState<TodoRecord[]>([]);
  const [todoTitle, setTodoTitle] = useState("");
  const [todoPriority, setTodoPriority] = useState("medium");

  const [notes, setNotes] = useState<NoteRecord[]>([]);
  const [noteQuery, setNoteQuery] = useState("");
  const [noteDraft, setNoteDraft] = useState("");
  const [noteTags, setNoteTags] = useState("");
  const [editingNoteId, setEditingNoteId] = useState<string | null>(null);
  const [editingNoteText, setEditingNoteText] = useState("");

  const [events, setEvents] = useState<CalendarEventRecord[]>([]);
  const [eventTitle, setEventTitle] = useState("");
  const [eventDate, setEventDate] = useState("2027-01-03T10:00");
  const [icsImport, setIcsImport] = useState("");

  const [routines, setRoutines] = useState<RoutineRecord[]>([]);
  const [routineName, setRoutineName] = useState("");
  const [routineTrigger, setRoutineTrigger] = useState("");
  const [routineSteps, setRoutineSteps] = useState<string[]>(["system_info", "list_todos"]);
  const [routineOutput, setRoutineOutput] = useState<string | null>(null);

  const [jsonImport, setJsonImport] = useState("");

  const refreshAll = async (q = noteQuery) => {
    if (!isTauriRuntime()) return;
    try {
      const [rm, td, nt, ev, rt] = await Promise.all([
        listReminders(false),
        listTodos(true),
        listNotes(q, 50),
        listCalendarEvents(50),
        listRoutines(),
      ]);
      setReminders(rm);
      setTodos(td);
      setNotes(nt);
      setEvents(ev);
      setRoutines(rt);
    } catch (err) {
      setStatusMsg(`Failed loading productivity data: ${String(err)}`);
    }
  };

  useEffect(() => {
    void refreshAll("");
    const tick = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => window.clearInterval(tick);
  }, []);

  const runAction = async (fn: () => Promise<void>, okText?: string) => {
    if (!isTauriRuntime()) {
      setStatusMsg("Productivity storage runs inside the packaged desktop app.");
      return;
    }
    try {
      await fn();
      if (okText) setStatusMsg(okText);
      await refreshAll();
    } catch (err) {
      setStatusMsg(`Error: ${String(err)}`);
    }
  };

  const handleToggleStep = (stepId: string) => {
    setRoutineSteps((prev) =>
      prev.includes(stepId) ? prev.filter((s) => s !== stepId) : [...prev, stepId]
    );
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

      <div className="grid-2">
        <div className="card">
          <h2>Timers & Reminders</h2>
          <div style={{ display: "flex", gap: 6, marginBottom: 10 }}>
            <input
              type="text"
              value={timerTitle}
              onChange={(e) => setTimerTitle(e.target.value)}
              placeholder="Timer / reminder label…"
              aria-label="Timer label"
              style={inputStyle}
            />
            <input
              type="number"
              min="1"
              max="1440"
              value={timerMinutes}
              onChange={(e) => setTimerMinutes(e.target.value)}
              aria-label="Timer minutes"
              style={{ ...inputStyle, flex: "0 0 68px" }}
            />
            <button
              type="button"
              className="btn btn-primary"
              onClick={() =>
                void runAction(async () => {
                  const mins = Math.max(1, Math.min(1440, Number(timerMinutes) || 5));
                  const label = timerTitle.trim() || `${mins} min timer`;
                  await addReminder({ title: label, kind: "timer", durationSeconds: mins * 60 });
                  setTimerTitle("");
                }, "Timer started locally.")
              }
            >
              <Plus size={14} aria-hidden="true" />
            </button>
          </div>
          {reminders.length === 0 ? (
            <p className="small muted">No active timers or reminders.</p>
          ) : (
            reminders.map((r) => (
              <div key={r.id} className="kv">
                <span>
                  {r.title} <span className="pill">{formatCountdown(r.due_at, nowMs)}</span>
                </span>
                <div style={{ display: "flex", gap: 4 }}>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    aria-label={`Mark ${r.title} done`}
                    onClick={() => void runAction(async () => { await setReminderStatus(r.id, "done"); })}
                  >
                    <Check size={13} aria-hidden="true" />
                  </button>
                  <button
                    type="button"
                    className="btn btn-danger"
                    aria-label={`Delete ${r.title}`}
                    onClick={() => void runAction(async () => { await deleteReminder(r.id); })}
                  >
                    <Trash2 size={13} aria-hidden="true" />
                  </button>
                </div>
              </div>
            ))
          )}
        </div>

        <div className="card">
          <h2>To-Dos</h2>
          <div style={{ display: "flex", gap: 6, marginBottom: 10 }}>
            <input
              type="text"
              value={todoTitle}
              onChange={(e) => setTodoTitle(e.target.value)}
              placeholder="New task…"
              aria-label="New to-do title"
              style={inputStyle}
            />
            <select
              value={todoPriority}
              onChange={(e) => setTodoPriority(e.target.value)}
              aria-label="Task priority"
              style={{ ...inputStyle, flex: "0 0 90px" }}
            >
              <option value="low">Low</option>
              <option value="medium">Medium</option>
              <option value="high">High</option>
            </select>
            <button
              type="button"
              className="btn btn-primary"
              disabled={!todoTitle.trim()}
              onClick={() =>
                void runAction(async () => {
                  await addTodo(todoTitle.trim(), todoPriority);
                  setTodoTitle("");
                }, "To-do added.")
              }
            >
              <Plus size={14} aria-hidden="true" />
            </button>
          </div>
          {todos.length === 0 ? (
            <p className="small muted">No to-dos saved yet.</p>
          ) : (
            todos.map((t) => (
              <div key={t.id} className="kv">
                <label style={{ display: "flex", gap: 8, alignItems: "center", cursor: "pointer" }}>
                  <input
                    type="checkbox"
                    checked={t.completed}
                    onChange={(e) =>
                      void runAction(async () => { await toggleTodo(t.id, e.target.checked); })
                    }
                  />
                  <span style={{ textDecoration: t.completed ? "line-through" : "none" }}>
                    {t.title}
                  </span>
                  <span className={`pill ${t.priority === "high" ? "danger" : ""}`}>{t.priority}</span>
                </label>
                <button
                  type="button"
                  className="btn btn-danger"
                  aria-label={`Delete ${t.title}`}
                  onClick={() => void runAction(async () => { await deleteTodo(t.id); })}
                >
                  <Trash2 size={13} aria-hidden="true" />
                </button>
              </div>
            ))
          )}
        </div>
      </div>

      <div className="card">
        <h2>Notes (SQLite FTS5 · Secret-Blocked)</h2>
        <div style={{ display: "flex", gap: 6, marginBottom: 8, flexWrap: "wrap" }}>
          <input
            type="text"
            value={noteQuery}
            onChange={(e) => {
              setNoteQuery(e.target.value);
              void refreshAll(e.target.value);
            }}
            placeholder="Search notes (English / हिंदी)…"
            aria-label="Search notes"
            style={inputStyle}
          />
          <input
            type="text"
            value={noteDraft}
            onChange={(e) => setNoteDraft(e.target.value)}
            placeholder="New note…"
            aria-label="New note content"
            style={{ ...inputStyle, flex: 2 }}
          />
          <input
            type="text"
            value={noteTags}
            onChange={(e) => setNoteTags(e.target.value)}
            placeholder="Tags"
            aria-label="Note tags"
            style={{ ...inputStyle, flex: "0 0 90px" }}
          />
          <button
            type="button"
            className="btn btn-primary"
            disabled={!noteDraft.trim()}
            onClick={() =>
              void runAction(async () => {
                await saveNoteDirect(noteDraft.trim(), noteTags.trim());
                setNoteDraft("");
                setNoteTags("");
              }, "Note saved locally.")
            }
          >
            Save
          </button>
        </div>
        {notes.length === 0 ? (
          <p className="small muted">No matching notes.</p>
        ) : (
          notes.map((n) => (
            <div key={n.note_id} className="kv" style={{ gap: 8 }}>
              {editingNoteId === n.note_id ? (
                <div style={{ display: "flex", gap: 6, flex: 1 }}>
                  <input
                    type="text"
                    value={editingNoteText}
                    onChange={(e) => setEditingNoteText(e.target.value)}
                    style={inputStyle}
                  />
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() =>
                      void runAction(async () => {
                        await updateNote(n.note_id, editingNoteText, n.tags);
                        setEditingNoteId(null);
                      }, "Note updated.")
                    }
                  >
                    Save
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    onClick={() => setEditingNoteId(null)}
                  >
                    Cancel
                  </button>
                </div>
              ) : (
                <>
                  <span>
                    {n.content} {n.tags && <span className="pill">{n.tags}</span>}
                  </span>
                  <div style={{ display: "flex", gap: 4 }}>
                    <button
                      type="button"
                      className="btn btn-ghost"
                      onClick={() => {
                        setEditingNoteId(n.note_id);
                        setEditingNoteText(n.content);
                      }}
                    >
                      Edit
                    </button>
                    <button
                      type="button"
                      className="btn btn-danger"
                      aria-label={`Delete note ${n.note_id}`}
                      onClick={() => void runAction(async () => { await deleteNote(n.note_id); })}
                    >
                      <Trash2 size={13} aria-hidden="true" />
                    </button>
                  </div>
                </>
              )}
            </div>
          ))
        )}
      </div>

      <div className="grid-2">
        <div className="card">
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
            <h2>Local Calendar (.ics)</h2>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() =>
                void runAction(async () => {
                  const ics = await exportCalendarIcs();
                  downloadTextFile("jarvis-calendar.ics", ics, "text/calendar;charset=utf-8");
                }, "Exported jarvis-calendar.ics.")
              }
            >
              <Download size={13} aria-hidden="true" style={{ marginRight: 4 }} />
              Export .ics
            </button>
          </div>
          <div style={{ display: "flex", gap: 6, margin: "8px 0" }}>
            <input
              type="text"
              value={eventTitle}
              onChange={(e) => setEventTitle(e.target.value)}
              placeholder="Event title…"
              aria-label="Calendar event title"
              style={inputStyle}
            />
            <input
              type="datetime-local"
              value={eventDate}
              onChange={(e) => setEventDate(e.target.value)}
              aria-label="Event start date"
              style={{ ...inputStyle, flex: "0 0 175px" }}
            />
            <button
              type="button"
              className="btn btn-primary"
              disabled={!eventTitle.trim()}
              onClick={() =>
                void runAction(async () => {
                  const iso = new Date(eventDate).toISOString();
                  await addCalendarEvent({ title: eventTitle.trim(), startAt: iso });
                  setEventTitle("");
                }, "Event added.")
              }
            >
              <Plus size={14} aria-hidden="true" />
            </button>
          </div>
          {events.map((ev) => (
            <div key={ev.id} className="kv">
              <span>
                {ev.title}{" "}
                <span className="small muted">({ev.start_at.slice(0, 16).replace("T", " ")})</span>
              </span>
              <button
                type="button"
                className="btn btn-danger"
                aria-label={`Delete event ${ev.title}`}
                onClick={() => void runAction(async () => { await deleteCalendarEvent(ev.id); })}
              >
                <Trash2 size={13} aria-hidden="true" />
              </button>
            </div>
          ))}
          <div style={{ display: "flex", gap: 6, marginTop: 10 }}>
            <textarea
              value={icsImport}
              onChange={(e) => setIcsImport(e.target.value)}
              placeholder="Paste .ics content to import locally…"
              rows={2}
              style={{ ...inputStyle, fontFamily: "monospace" }}
            />
            <button
              type="button"
              className="btn btn-ghost"
              disabled={!icsImport.trim()}
              onClick={() =>
                void runAction(async () => {
                  const n = await importCalendarIcs(icsImport);
                  setIcsImport("");
                  setStatusMsg(`Imported ${n} calendar event(s).`);
                })
              }
            >
              <Upload size={13} aria-hidden="true" />
            </button>
          </div>
        </div>

        <div className="card">
          <h2>Routines (Allowlisted Safe Steps)</h2>
          <div style={{ display: "flex", gap: 6, marginBottom: 6 }}>
            <input
              type="text"
              value={routineName}
              onChange={(e) => setRoutineName(e.target.value)}
              placeholder="Name (e.g. Morning Brief)"
              aria-label="Routine name"
              style={inputStyle}
            />
            <input
              type="text"
              value={routineTrigger}
              onChange={(e) => setRoutineTrigger(e.target.value)}
              placeholder="Trigger phrase"
              aria-label="Routine trigger phrase"
              style={inputStyle}
            />
          </div>
          <div style={{ display: "flex", gap: 8, flexWrap: "wrap", marginBottom: 8 }}>
            {ROUTINE_STEP_OPTIONS.map((opt) => (
              <label key={opt.id} className="small" style={{ display: "flex", gap: 4, alignItems: "center" }}>
                <input
                  type="checkbox"
                  checked={routineSteps.includes(opt.id)}
                  onChange={() => handleToggleStep(opt.id)}
                />
                {opt.label}
              </label>
            ))}
            <button
              type="button"
              className="btn btn-primary"
              disabled={!routineName.trim() || !routineTrigger.trim() || routineSteps.length === 0}
              onClick={() =>
                void runAction(async () => {
                  await saveRoutine(routineName.trim(), routineTrigger.trim(), routineSteps);
                  setRoutineName("");
                  setRoutineTrigger("");
                }, "Routine saved.")
              }
            >
              Save
            </button>
          </div>
          {routines.map((rt) => (
            <div key={rt.id} className="kv">
              <span>
                {rt.name} <span className="small muted">({rt.steps.join(", ")})</span>
              </span>
              <div style={{ display: "flex", gap: 4 }}>
                <button
                  type="button"
                  className="btn btn-ghost"
                  aria-label={`Run routine ${rt.name}`}
                  onClick={() =>
                    void runAction(async () => {
                      const out = await runRoutine(rt.id);
                      setRoutineOutput(out);
                    })
                  }
                >
                  <Play size={13} aria-hidden="true" />
                </button>
                <button
                  type="button"
                  className="btn btn-danger"
                  aria-label={`Delete routine ${rt.name}`}
                  onClick={() => void runAction(async () => { await deleteRoutine(rt.id); })}
                >
                  <Trash2 size={13} aria-hidden="true" />
                </button>
              </div>
            </div>
          ))}
          {routineOutput && (
            <pre
              className="small"
              style={{
                marginTop: 8,
                padding: 8,
                borderRadius: 6,
                background: "var(--bg)",
                border: "1px solid var(--border)",
                whiteSpace: "pre-wrap",
              }}
            >
              {routineOutput}
            </pre>
          )}
        </div>
      </div>

      <div className="card">
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
          <h2>Memory Backup & Portability (JSON)</h2>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() =>
              void runAction(async () => {
                const raw = await exportMemoryJson();
                downloadTextFile("jarvis-memory-backup.json", raw, "application/json;charset=utf-8");
              }, "Exported jarvis-memory-backup.json.")
            }
          >
            <Download size={13} aria-hidden="true" style={{ marginRight: 4 }} />
            Export All JSON
          </button>
        </div>
        <p className="small muted" style={{ margin: "6px 0 8px" }}>
          Option A storage: Standard SQLite + FTS5 (`unicode61`) + strict secret-blocking + OS disk encryption (BitLocker / FileVault / Android FBE). Zero cloud copies.
        </p>
        <div style={{ display: "flex", gap: 6 }}>
          <textarea
            value={jsonImport}
            onChange={(e) => setJsonImport(e.target.value)}
            placeholder="Paste jarvis-memory-backup.json to import idempotently…"
            rows={2}
            style={{ ...inputStyle, fontFamily: "monospace" }}
          />
          <button
            type="button"
            className="btn btn-ghost"
            disabled={!jsonImport.trim()}
            onClick={() =>
              void runAction(async () => {
                const sum = await importMemoryJson(jsonImport);
                setJsonImport("");
                setStatusMsg(
                  `Imported ${sum.notes} notes, ${sum.todos} todos, ${sum.reminders} reminders, ${sum.calendar_events} events, ${sum.routines} routines.`
                );
              })
            }
          >
            Import JSON
          </button>
        </div>
      </div>
    </>
  );
}
