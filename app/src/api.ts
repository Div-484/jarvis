import { invoke } from "@tauri-apps/api/core";
import type { AgentResponse, AuditEntry, BootstrapInfo } from "./types";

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

export async function getAuditLog(limit = 60): Promise<AuditEntry[]> {
  return invoke<AuditEntry[]>("get_audit_log", { limit });
}

export async function wipeAllData(): Promise<string> {
  return invoke<string>("wipe_all_data");
}
