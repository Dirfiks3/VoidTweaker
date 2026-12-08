import { useCallback, useEffect, useRef, useState } from "react";
import { api, errorMessage } from "./api";
import { Icon } from "./components/Icon";
import { Sidebar } from "./components/Sidebar";
import { BottomDock } from "./components/BottomDock";
import { Onboarding } from "./components/Onboarding";
import { WelcomeScreen } from "./components/WelcomeScreen";
import { Dashboard } from "./views/Dashboard";
import { NetworkView } from "./views/NetworkView";
import { TweaksView } from "./views/TweaksView";
import { CleanupView } from "./views/CleanupView";
import type {
  AppConfig,
  CleanupRunResult,
  CleanupTarget,
  DnsProvider,
  DnsState,
  PingResult,
  SystemInfo,
  TabId,
  TweakMeta,
  TweakStatus,
} from "./types";

interface Toast {
  kind: "ok" | "error";
  text: string;
}

const GREETINGS = ["Hello", "Holla", "Hey", "Hi", "Welcome back", "Good to see you"];

function pickGreeting(): string {
  return GREETINGS[Math.floor(Math.random() * GREETINGS.length)];
}

function addId(set: Set<string>, id: string): Set<string> {
  const next = new Set(set);
  next.add(id);
  return next;
}

function removeId(set: Set<string>, id: string): Set<string> {
  const next = new Set(set);
  next.delete(id);
  return next;
}

export default function App() {
  const [tab, setTab] = useState<TabId>("dashboard");
  const [catalog, setCatalog] = useState<TweakMeta[]>([]);
  const [statuses, setStatuses] = useState<TweakStatus[]>([]);
  const [info, setInfo] = useState<SystemInfo | null>(null);
  const [dns, setDns] = useState<DnsState | null>(null);
  const [providers, setProviders] = useState<DnsProvider[]>([]);
  const [cleanupReport, setCleanupReport] = useState<CleanupTarget[]>([]);
  const [cleanupRun, setCleanupRun] = useState<CleanupRunResult | null>(null);
  const [ping, setPing] = useState<PingResult | null>(null);
  const [backupPath, setBackupPath] = useState("");
  const [busyIds, setBusyIds] = useState<Set<string>>(new Set());
  const [dnsBusy, setDnsBusy] = useState(false);
  const [pingBusy, setPingBusy] = useState(false);
  const [cleaning, setCleaning] = useState(false);
  const [toast, setToast] = useState<Toast | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [onboardingOpen, setOnboardingOpen] = useState(false);
  const [greeting] = useState(pickGreeting);
  const [welcomeOpen, setWelcomeOpen] = useState(false);
  const welcomedRef = useRef(false);

  const notify = useCallback((kind: Toast["kind"], text: string) => {
    setToast({ kind, text });
    window.setTimeout(() => setToast(null), 4800);
  }, []);

  const dismissWelcome = useCallback(() => setWelcomeOpen(false), []);

  const refreshStatuses = useCallback(async () => {
    setStatuses(await api.statuses());
  }, []);

  const refreshDns = useCallback(async () => {
    setDns(await api.dnsState());
  }, []);

  const refreshCleanup = useCallback(async () => {
    setCleanupReport(await api.cleanupReport());
  }, []);

  const refreshAll = useCallback(async () => {
    const settled = await Promise.allSettled([
      api.catalog(),
      api.statuses(),
      api.systemInfo(),
      api.dnsProviders(),
      api.dnsState(),
      api.cleanupReport(),
      api.backupPath(),
      api.appConfig(),
    ]);

    const [catalogResult, statusResult, infoResult, providersResult, dnsResult, cleanupResult, pathResult, configResult] =
      settled;

    if (catalogResult.status === "fulfilled") setCatalog(catalogResult.value);
    if (statusResult.status === "fulfilled") setStatuses(statusResult.value);
    if (infoResult.status === "fulfilled") setInfo(infoResult.value);
    if (providersResult.status === "fulfilled") setProviders(providersResult.value);
    if (dnsResult.status === "fulfilled") setDns(dnsResult.value);
    if (cleanupResult.status === "fulfilled") setCleanupReport(cleanupResult.value);
    if (pathResult.status === "fulfilled") setBackupPath(pathResult.value);
    if (configResult.status === "fulfilled") {
      setConfig(configResult.value);
      if (!configResult.value.onboarded) setOnboardingOpen(true);
      else if (!welcomedRef.current) {
        welcomedRef.current = true;
        setWelcomeOpen(true);
      }
    }

    const firstError = settled.find((result) => result.status === "rejected");
    if (firstError?.status === "rejected") {
      notify("error", errorMessage(firstError.reason));
    }
  }, [notify]);

  useEffect(() => {
    void refreshAll();
  }, [refreshAll]);

  const handleToggle = useCallback(
    async (meta: TweakMeta, next: boolean) => {
      setBusyIds((current) => addId(current, meta.id));
      try {
        if (next) await api.apply(meta.id);
        else await api.revert(meta.id);
        await refreshStatuses();
        if (meta.id === "dns_provider") await refreshDns();
        notify("ok", `${meta.title}: ${next ? "вкл" : "откат"}.`);
      } catch (error) {
        notify("error", errorMessage(error));
      } finally {
        setBusyIds((current) => removeId(current, meta.id));
      }
    },
    [notify, refreshDns, refreshStatuses],
  );

  const handleDnsChange = useCallback(
    async (id: string) => {
      setDnsBusy(true);
      try {
        await api.setDns(id);
        await Promise.all([refreshDns(), refreshStatuses()]);
        setPing(null);
        notify("ok", "NameServer заменён.");
      } catch (error) {
        notify("error", errorMessage(error));
      } finally {
        setDnsBusy(false);
      }
    },
    [notify, refreshDns, refreshStatuses],
  );

  const handlePing = useCallback(
    async (host: string) => {
      setPingBusy(true);
      try {
        setPing(await api.ping(host));
      } catch (error) {
        notify("error", errorMessage(error));
      } finally {
        setPingBusy(false);
      }
    },
    [notify],
  );

  const handleRevertAll = useCallback(async () => {
    if (!window.confirm("Откатить все твики к исходным значениям?")) return;
    try {
      await api.revertAll();
      await refreshAll();
      notify("ok", "Все твики откачены.");
    } catch (error) {
      notify("error", errorMessage(error));
    }
  }, [notify, refreshAll]);

  const handleCleanup = useCallback(
    async (ids: string[]) => {
      if (!window.confirm("Удалить выбранные файлы?")) return;
      setCleaning(true);
      try {
        const result = await api.cleanup(ids);
        setCleanupRun(result);
        await refreshCleanup();
        notify("ok", `Освобождено ${(result.freedBytes / 1024 / 1024).toFixed(1)} МБ.`);
      } catch (error) {
        notify("error", errorMessage(error));
      } finally {
        setCleaning(false);
      }
    },
    [notify, refreshCleanup],
  );

  const handleSaveConfig = useCallback(
    async (next: AppConfig) => {
      try {
        await api.saveAppConfig(next);
        setConfig(next);
        setOnboardingOpen(false);
        welcomedRef.current = true;
        setWelcomeOpen(true);
        notify("ok", "Профиль сохранён.");
      } catch (error) {
        notify("error", errorMessage(error));
      }
    },
    [notify],
  );

  const enabledCount = statuses.filter((status) => status.enabled).length;
  const welcomeDetails = info?.platform === "linux"
    ? `${info.distroName || "Linux"} · GPU ${info?.gpuVendor?.toUpperCase() || "Н/Д"}`
    : `Windows ${config?.windowsVersion || "н/д"} · GPU ${info?.gpuVendor?.toUpperCase() || "Н/Д"}`;

  return (
    <div className="app-shell">
      <Sidebar
        active={tab}
        onSelect={setTab}
        enabledCount={enabledCount}
        totalCount={catalog.length}
        platformLabel={info ? (info.platform === "linux" ? (info.distroName || "Linux") : "Windows 10 / 11") : "Windows 10 / 11 / Linux"}
        adminLabel={info?.platform === "linux" ? (info.admin ? "Root доступ" : "Нужен root") : "Права администратора"}
        platform={info?.platform}
      />

      <main className="main-area">
        <div className="content">
          {tab === "dashboard" && (
            <Dashboard
              info={info}
              catalog={catalog}
              statuses={statuses}
              backupPath={backupPath}
              greeting={greeting}
              nickname={config?.nickname ?? ""}
              windowsVersion={config?.windowsVersion ?? ""}
              onRevertAll={() => void handleRevertAll()}
              onNavigate={(next) => setTab(next)}
              onEditProfile={() => setOnboardingOpen(true)}
            />
          )}
          {(tab === "games" || tab === "privacy" || tab === "debloat" || tab === "nvidia" || tab === "amd") && (
            <TweaksView
              tab={tab}
              catalog={catalog}
              statuses={statuses}
              busyIds={busyIds}
              gpuVendor={info?.gpuVendor}
              onToggle={(meta, next) => void handleToggle(meta, next)}
            />
          )}
          {tab === "network" && (
            <NetworkView
              catalog={catalog}
              statuses={statuses}
              busyIds={busyIds}
              dns={dns}
              providers={providers}
              ping={ping}
              dnsBusy={dnsBusy}
              pingBusy={pingBusy}
              onToggle={(meta, next) => void handleToggle(meta, next)}
              onDnsChange={(id) => void handleDnsChange(id)}
              onPing={(host) => void handlePing(host)}
            />
          )}
          {tab === "cleanup" && (
            <CleanupView
              targets={cleanupReport}
              lastRun={cleanupRun}
              running={cleaning}
              onClean={(ids) => void handleCleanup(ids)}
            />
          )}
        </div>
      </main>

      <BottomDock active={tab} onSelect={setTab} />

      {onboardingOpen && config && (
        <Onboarding config={config} onSave={(next) => void handleSaveConfig(next)} />
      )}

      {welcomeOpen && config?.onboarded && (
        <WelcomeScreen
          greeting={greeting}
          nickname={config.nickname}
          details={welcomeDetails}
          onDone={dismissWelcome}
        />
      )}

      {toast && (
        <div className={`toast toast-${toast.kind}`} role="status">
          {toast.kind === "ok" && <Icon name="check" />}
          <span>{toast.text}</span>
          <button type="button" onClick={() => setToast(null)} aria-label="Закрыть">
            ×
          </button>
        </div>
      )}
    </div>
  );
}
