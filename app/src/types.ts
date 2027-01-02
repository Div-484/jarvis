export type OrbState = "idle" | "listening" | "thinking" | "speaking";

export interface ModelTier {
  label: string;
  min_total_ram_gb: number;
  model_id: string;
  family: string;
  file_name: string;
  approx_download_gb: number;
  context_length: number;
  thinking_enabled: boolean;
  stt_model: string;
  tts_backend: string;
  keep_alive_seconds: number;
  license: string;
  sha256: string | null;
  download_url: string | null;
}

export interface HardwareInfo {
  os: string;
  os_version: string;
  arch: string;
  cpu_brand: string;
  cpu_cores: number;
  ram_total_gb: number;
  ram_available_gb: number;
  disk_total_gb: number;
  disk_free_gb: number;
  recommended_tier: string;
}

export interface BootstrapInfo {
  version: string;
  offline_only: boolean;
  active_tier: string;
  llm_online: boolean;
  llm_endpoint: string;
  hardware: HardwareInfo;
  model_tiers: Record<string, ModelTier>;
  auto_allow: string[];
  require_approval: string[];
  disabled: string[];
  data_dir: string;
}

export interface PendingApproval {
  id: string;
  tool_name: string;
  permission: string;
  args: Record<string, unknown>;
  summary: string;
  source: string;
  channel: string;
}

export interface AgentResponse {
  status: string;
  reply: string;
  source: string;
  tool_name: string | null;
  tool_output: Record<string, unknown> | null;
  pending_approval: PendingApproval | null;
  router_latency_ms: number;
  llm_latency_ms: number | null;
  repair_attempts: number;
}

export interface AuditEntry {
  ts: string;
  event: string;
  status: string;
  tool_name: string | null;
  permission: string | null;
  source: string | null;
  details: Record<string, unknown>;
}

export interface ChatBubble {
  id: string;
  role: "user" | "assistant" | "system";
  text: string;
  meta?: string;
  status?: string;
}

export interface ModelStatus {
  tier_id: string;
  model_id: string;
  file_name: string;
  installed: boolean;
  path: string | null;
  size_bytes: number;
  expected_sha256: string | null;
  actual_sha256: string | null;
  integrity: "verified" | "mismatch" | "unverified" | "missing";
  license: string;
}

export interface SidecarStatus {
  running: boolean;
  pid: number | null;
  binary_found: boolean;
  binary_path: string | null;
  active_model: string | null;
  endpoint: string;
  uptime_seconds: number | null;
  threads: number;
}

export interface AudioDevice {
  id: string;
  name: string;
}

export interface VoiceStatus {
  enabled: boolean;
  muted: boolean;
  listening: boolean;
  speaking: boolean;
  vad_enabled: boolean;
  language: string;
  echo_suppression: boolean;
  echo_guard_active: boolean;
  push_to_talk_shortcut: string;
  wake_word_enabled: boolean;
  tts_enabled: boolean;
  tts_backend: string;
  tts_available: boolean;
  whisper_binary_found: boolean;
  whisper_binary_path: string | null;
  stt_model_name: string;
  stt_model_found: boolean;
  stt_model_path: string | null;
  selected_mic: string | null;
  input_devices: AudioDevice[];
  last_error: string | null;
}

export interface NoteRecord {
  note_id: string;
  content: string;
  tags: string;
  created_at: string;
}

export interface TodoRecord {
  id: string;
  title: string;
  priority: "low" | "medium" | "high" | string;
  due_at: string | null;
  completed: boolean;
  created_at: string;
}

export interface ReminderRecord {
  id: string;
  title: string;
  kind: "timer" | "alarm" | "reminder" | string;
  due_at: string;
  duration_seconds: number | null;
  status: "active" | "done" | "cancelled" | string;
  created_at: string;
}

export interface CalendarEventRecord {
  id: string;
  uid: string;
  title: string;
  start_at: string;
  end_at: string | null;
  location: string | null;
  description: string | null;
  created_at: string;
}

export interface RoutineRecord {
  id: string;
  name: string;
  trigger_phrase: string;
  steps: string[];
  created_at: string;
}

export interface ImportSummary {
  notes: number;
  todos: number;
  reminders: number;
  calendar_events: number;
  routines: number;
}

export interface WorkspaceDocEntry {
  relative_path: string;
  file_type: string;
  size_bytes: number;
}

export interface IndexedDocRecord {
  id: string;
  relative_path: string;
  file_type: string;
  size_bytes: number;
  sha256: string;
  chunk_count: number;
  injection_warning: boolean;
  indexed_at: string;
}

export interface DocChunkHit {
  chunk_id: string;
  doc_id: string;
  relative_path: string;
  citation_ref: string;
  content: string;
  untrusted_flags: string[];
}

export interface DocQaResponse {
  query: string;
  answer: string;
  source: string;
  injection_warning: boolean;
  hits: DocChunkHit[];
}

export interface Suggestion {
  id: string;
  category: string;
  severity: string;
  title: string;
  detail: string;
}

export interface ProactiveReport {
  enabled: boolean;
  quiet_hours_active: boolean;
  quiet_hours_window: string;
  suggestions: Suggestion[];
  dismissed_count: number;
}

export interface OcrStatus {
  enabled: boolean;
  allow_screen_capture: boolean;
  tesseract_found: boolean;
  tesseract_path: string | null;
  languages: string[];
  license: string;
}

export interface OcrResult {
  source_label: string;
  lang: string;
  text: string;
  untrusted_flags: string[];
}
