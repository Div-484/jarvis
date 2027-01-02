import { invoke } from "@tauri-apps/api/core";
import type {
  AgentResponse,
  AuditEntry,
  BootstrapInfo,
  ModelStatus,
  SidecarStatus,
  VoiceStatus,
} from "./types";

export const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function getBootstrap(): Promise<BootstrapInfo> {
  return invoke<BootstrapInfo>("get_bootstrap");
}

export async function sendMessage(text: string, channel = "text"): Promise<AgentResponse> {
  return invoke<AgentResponse>("send_message", { text, channel });
}

export async function resolveApproval(approvalId: string, approved: boolean): Promise<AgentResponse> {
  return invoke<AgentResponse>("resolve_approval", { approvalId, approved });
}

export async function emergencyStop(): Promise<string> {
  return invoke<string>("emergency_stop");
}

export async function setActiveTier(tier: string): Promise<string> {
  return invoke<string>("set_active_tier", { tier });
}

export async function listLocalModels(verifyHash = false): Promise<ModelStatus[]> {
  return invoke<ModelStatus[]>("list_local_models", { verifyHash });
}

export async function importLocalModel(sourcePath: string, tierId: string): Promise<ModelStatus> {
  return invoke<ModelStatus>("import_local_model", { sourcePath, tierId });
}

export async function deleteLocalModel(tierId: string): Promise<boolean> {
  return invoke<boolean>("delete_local_model", { tierId });
}

export async function getSidecarStatus(): Promise<SidecarStatus> {
  return invoke<SidecarStatus>("get_sidecar_status");
}

export async function startSidecar(): Promise<SidecarStatus> {
  return invoke<SidecarStatus>("start_sidecar");
}

export async function stopSidecar(): Promise<boolean> {
  return invoke<boolean>("stop_sidecar");
}

export async function getVoiceStatus(): Promise<VoiceStatus> {
  return invoke<VoiceStatus>("get_voice_status");
}

export async function setVoiceSettings(opts: {
  muted?: boolean;
  ttsEnabled?: boolean;
  vadEnabled?: boolean;
  language?: string;
  echoSuppression?: boolean;
  pushToTalkShortcut?: string;
  selectedMic?: string;
}): Promise<VoiceStatus> {
  return invoke<VoiceStatus>("set_voice_settings", opts);
}

export async function beginVoiceListen(): Promise<VoiceStatus> {
  return invoke<VoiceStatus>("begin_voice_listen");
}

export async function endVoiceListen(): Promise<VoiceStatus> {
  return invoke<VoiceStatus>("end_voice_listen");
}

export async function speakText(text: string): Promise<string> {
  return invoke<string>("speak_text", { text });
}

export async function interruptVoice(): Promise<boolean> {
  return invoke<boolean>("interrupt_voice");
}

export async function transcribeAudioFile(wavPath: string): Promise<string> {
  return invoke<string>("transcribe_audio_file", { wavPath });
}

export async function transcribeAudioBytes(wavBytes: Uint8Array): Promise<string> {
  return invoke<string>("transcribe_audio_bytes", { wavBytes: Array.from(wavBytes) });
}

export async function getAuditLog(limit = 60): Promise<AuditEntry[]> {
  return invoke<AuditEntry[]>("get_audit_log", { limit });
}

export async function wipeAllData(): Promise<string> {
  return invoke<string>("wipe_all_data");
}

// --- Phase 3: Productivity, Calendar (.ics), Routines & Memory Export ---
export async function listNotes(query = "", limit = 50) {
  return invoke<import("./types").NoteRecord[]>("list_notes", { query, limit });
}

export async function saveNoteDirect(content: string, tags = "") {
  return invoke<import("./types").NoteRecord>("save_note_direct", { content, tags });
}

export async function updateNote(noteId: string, content: string, tags = "") {
  return invoke<boolean>("update_note", { noteId, content, tags });
}

export async function deleteNote(noteId: string) {
  return invoke<boolean>("delete_note", { noteId });
}

export async function listTodos(includeDone = true) {
  return invoke<import("./types").TodoRecord[]>("list_todos", { includeDone });
}

export async function addTodo(title: string, priority = "medium", dueAt?: string) {
  return invoke<import("./types").TodoRecord>("add_todo", { title, priority, dueAt });
}

export async function toggleTodo(id: string, completed: boolean) {
  return invoke<boolean>("toggle_todo", { id, completed });
}

export async function deleteTodo(id: string) {
  return invoke<boolean>("delete_todo", { id });
}

export async function listReminders(includeDone = false) {
  return invoke<import("./types").ReminderRecord[]>("list_reminders", { includeDone });
}

export async function addReminder(opts: {
  title: string;
  kind: "timer" | "alarm" | "reminder";
  dueAt?: string;
  durationSeconds?: number;
}) {
  return invoke<import("./types").ReminderRecord>("add_reminder", opts);
}

export async function setReminderStatus(id: string, status: "active" | "done" | "cancelled") {
  return invoke<boolean>("set_reminder_status", { id, status });
}

export async function deleteReminder(id: string) {
  return invoke<boolean>("delete_reminder", { id });
}

export async function listCalendarEvents(limit = 50) {
  return invoke<import("./types").CalendarEventRecord[]>("list_calendar_events", { limit });
}

export async function addCalendarEvent(opts: {
  title: string;
  startAt: string;
  endAt?: string;
  location?: string;
  description?: string;
}) {
  return invoke<import("./types").CalendarEventRecord>("add_calendar_event", opts);
}

export async function deleteCalendarEvent(id: string) {
  return invoke<boolean>("delete_calendar_event", { id });
}

export async function exportCalendarIcs() {
  return invoke<string>("export_calendar_ics");
}

export async function importCalendarIcs(icsText: string) {
  return invoke<number>("import_calendar_ics", { icsText });
}

export async function listRoutines() {
  return invoke<import("./types").RoutineRecord[]>("list_routines");
}

export async function saveRoutine(name: string, triggerPhrase: string, steps: string[]) {
  return invoke<import("./types").RoutineRecord>("save_routine", { name, triggerPhrase, steps });
}

export async function deleteRoutine(id: string) {
  return invoke<boolean>("delete_routine", { id });
}

export async function runRoutine(id: string) {
  return invoke<string>("run_routine", { id });
}

export async function exportMemoryJson() {
  return invoke<string>("export_memory_json");
}

export async function importMemoryJson(jsonText: string) {
  return invoke<import("./types").ImportSummary>("import_memory_json", { jsonText });
}

// --- Phase 4: Sandboxed Documents & Data QA ---
export async function listWorkspaceDocs() {
  return invoke<import("./types").WorkspaceDocEntry[]>("list_workspace_docs");
}

export async function listIndexedDocs() {
  return invoke<import("./types").IndexedDocRecord[]>("list_indexed_docs");
}

export async function indexDocument(relativePath: string) {
  return invoke<import("./types").IndexedDocRecord>("index_document", { relativePath });
}

export async function indexAllDocuments() {
  return invoke<import("./types").IndexedDocRecord[]>("index_all_documents");
}

export async function deleteIndexedDoc(docId: string) {
  return invoke<boolean>("delete_indexed_doc", { docId });
}

export async function searchDocuments(query: string, limit = 6) {
  return invoke<import("./types").DocChunkHit[]>("search_documents", { query, limit });
}

export async function askDocuments(query: string, limit = 5) {
  return invoke<import("./types").DocQaResponse>("ask_documents", { query, limit });
}

// --- Phase 5: Privacy-Safe Proactive Help & Opt-In OCR ---
export async function getProactiveSuggestions(ignoreQuietHours = false) {
  return invoke<import("./types").ProactiveReport>("get_proactive_suggestions", { ignoreQuietHours });
}

export async function setProactiveEnabled(enabled: boolean) {
  return invoke<boolean>("set_proactive_enabled", { enabled });
}

export async function dismissSuggestion(id: string) {
  return invoke<boolean>("dismiss_suggestion", { id });
}

export async function resetSuggestionDismissals() {
  return invoke<boolean>("reset_suggestion_dismissals");
}

export async function getOcrStatus() {
  return invoke<import("./types").OcrStatus>("get_ocr_status");
}

export async function runOcrOnImage(imagePath: string, lang?: string) {
  return invoke<import("./types").OcrResult>("run_ocr_on_image", { imagePath, lang });
}
