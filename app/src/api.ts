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
