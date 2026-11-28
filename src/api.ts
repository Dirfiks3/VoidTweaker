import { invoke } from "@tauri-apps/api/core";
import type {
  AppConfig,
  CleanupRunResult,
  CleanupTarget,
  DnsProvider,
  DnsState,
  PingResult,
  SystemInfo,
  TweakMeta,
  TweakStatus,
} from "./types";

export const api = {
  catalog: () => invoke<TweakMeta[]>("get_tweak_catalog"),
  statuses: () => invoke<TweakStatus[]>("get_tweaks_status"),
  apply: (id: string) => invoke<void>("apply_tweak", { id }),
  revert: (id: string) => invoke<void>("revert_tweak", { id }),
  revertAll: () => invoke<void>("revert_all"),

  dnsProviders: () => invoke<DnsProvider[]>("get_dns_providers"),
  dnsState: () => invoke<DnsState>("get_dns_state"),
  setDns: (id: string) => invoke<void>("set_dns_provider", { id }),
  ping: (host: string) => invoke<PingResult>("measure_ping", { host }),

  cleanupReport: () => invoke<CleanupTarget[]>("get_cleanup_report"),
  cleanup: (ids: string[]) => invoke<CleanupRunResult>("run_cleanup", { ids }),

  systemInfo: () => invoke<SystemInfo>("get_system_info"),
  backupPath: () => invoke<string>("get_backup_path"),

  appConfig: () => invoke<AppConfig>("get_app_config"),
  saveAppConfig: (config: AppConfig) => invoke<void>("save_app_config", { config }),
};

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Неизвестная ошибка.";
}
