import { invoke } from "@tauri-apps/api/core";
import type {
  AgentResponse,
  AuditEntry,
  BootstrapInfo,
  ModelStatus,
  SidecarStatus,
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

export async function getAuditLog(limit = 60): Promise<AuditEntry[]> {
  return invoke<AuditEntry[]>("get_audit_log", { limit });
}

export async function wipeAllData(): Promise<string> {
  return invoke<string>("wipe_all_data");
}
