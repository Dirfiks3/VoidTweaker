export type TabId =
  | "dashboard"
  | "games"
  | "network"
  | "privacy"
  | "debloat"
  | "nvidia"
  | "amd"
  | "cleanup";
export type TweakTab = "games" | "network" | "privacy" | "debloat" | "nvidia" | "amd";

export interface TweakMeta {
  id: string;
  tab: TweakTab;
  title: string;
  description: string;
  kind: "registry" | "service" | "netsh" | "task" | "power" | "dns" | string;
  control: "toggle" | "select";
  requiresReboot?: boolean;
}

export interface TweakStatus {
  id: string;
  enabled: boolean;
  detail: string | null;
}

export interface DnsProvider {
  id: string;
  label: string;
  servers: string;
}

export interface DnsInterfaceView {
  guid: string;
  name: string;
  nameServer: string;
  dhcpNameServer: string;
}

export interface DnsState {
  provider: string;
  servers: string;
  interfaces: DnsInterfaceView[];
}

export interface PingResult {
  host: string;
  averageMs: number;
  minMs: number;
  maxMs: number;
  lossPercent: number;
}

export interface CleanupTarget {
  id: string;
  name: string;
  description: string;
  paths: string[];
  sizeBytes: number;
  fileCount: number;
}

export interface CleanupRunResult {
  freedBytes: number;
  perTarget: CleanupTarget[];
}

export interface SystemInfo {
  cpu: string;
  gpu: string;
  gpuVendor: "nvidia" | "amd" | "intel" | "unknown" | string;
  cores: number;
  ramTotalGb: number;
  ramUsedGb: number;
  ramPercent: number;
  os: string;
  admin: boolean;
  platform: "windows" | "linux" | string;
  distro: string;
  distroName: string;
}

export interface AppConfig {
  onboarded: boolean;
  windowsVersion: "10" | "11" | "";
  nickname: string;
}
