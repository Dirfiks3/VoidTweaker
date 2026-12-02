import { Panel, SectionHeader, TweakCard } from "../components/ui";
import type { TweakMeta, TweakStatus, TweakTab } from "../types";

const headers: Record<TweakTab, { eyebrow: string; title: string; subtitle: string }> = {
  games: {
    eyebrow: "Производительность",
    title: "Игры и FPS",
    subtitle: "Приоритет игр, схема питания, мышь и службы Xbox.",
  },
  network: {
    eyebrow: "Сеть",
    title: "Сеть и пинг",
    subtitle: "TCP, DNS и замер задержки.",
  },
  privacy: {
    eyebrow: "Телеметрия",
    title: "Приватность",
    subtitle: "DiagTrack, рекламный ID и задачи планировщика.",
  },
  debloat: {
    eyebrow: "Очистка системы",
    title: "Debloat",
    subtitle: "Copilot, виджеты, подсказки и фоновые приложения.",
  },
  nvidia: {
    eyebrow: "GeForce",
    title: "NVIDIA",
    subtitle: "Параметры драйвера и задачи телеметрии.",
  },
  amd: {
    eyebrow: "Radeon",
    title: "AMD",
    subtitle: "ULPS и служба AMD.",
  },
};

export function TweaksView({
  tab,
  catalog,
  statuses,
  busyIds,
  gpuVendor,
  onToggle,
}: {
  tab: TweakTab;
  catalog: TweakMeta[];
  statuses: TweakStatus[];
  busyIds: Set<string>;
  gpuVendor?: string;
  onToggle: (meta: TweakMeta, next: boolean) => void;
}) {
  const header = headers[tab];
  const tweaks = catalog.filter((meta) => meta.tab === tab && meta.control === "toggle");
  const vendorMismatch = (tab === "nvidia" || tab === "amd") && gpuVendor !== undefined
    && gpuVendor !== "unknown" && gpuVendor !== tab;

  return (
    <div className="view">
      <SectionHeader {...header} />
      <p className="view-note">
        Исходные значения пишутся в backup.json перед первым применением. Откат доступен по каждому твику.
      </p>
      {vendorMismatch && (
        <Panel className="vendor-note">
          GPU {gpuVendor?.toUpperCase()}. Твики {tab.toUpperCase()} заблокированы. Чужие ветки драйвера не меняются.
        </Panel>
      )}
      <div className="tweak-list">
        {tweaks.map((meta) => (
          <TweakCard
            key={meta.id}
            meta={meta}
            status={statuses.find((status) => status.id === meta.id)}
            busy={busyIds.has(meta.id)}
            disabled={vendorMismatch}
            onToggle={(next) => onToggle(meta, next)}
          />
        ))}
      </div>
      {tweaks.length === 0 && <Panel className="empty-state">Каталог твиков пуст.</Panel>}
    </div>
  );
}
