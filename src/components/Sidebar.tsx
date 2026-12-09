import { Icon, type IconName } from "./Icon";
import type { TabId } from "../types";

const items: { id: TabId; label: string; icon: IconName }[] = [
  { id: "dashboard", label: "Дашборд", icon: "dashboard" },
  { id: "games", label: "Игры и FPS", icon: "gamepad" },
  { id: "network", label: "Сеть и пинг", icon: "network" },
  { id: "privacy", label: "Приватность", icon: "shield" },
  { id: "debloat", label: "Debloat", icon: "sweep" },
  { id: "nvidia", label: "NVIDIA", icon: "nvidia" },
  { id: "amd", label: "AMD", icon: "amd" },
  { id: "cleanup", label: "Очистка", icon: "trash" },
];

const linuxHidden: TabId[] = ["nvidia", "amd"];

export function Sidebar({
  active,
  onSelect,
  enabledCount,
  totalCount,
  platformLabel,
  adminLabel,
  platform,
}: {
  active: TabId;
  onSelect: (tab: TabId) => void;
  enabledCount: number;
  totalCount: number;
  platformLabel?: string;
  adminLabel?: string;
  platform?: string;
}) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">
          <span>V</span>
        </div>
        <div>
          <div className="brand-name">VoidTweaker</div>
          <div className="brand-sub">{platformLabel || "Windows 10 / 11"}</div>
        </div>
      </div>

      <nav className="nav" aria-label="Разделы">
        {items.filter((item) => !(platform === "linux" && linuxHidden.includes(item.id))).map((item) => (
          <button
            key={item.id}
            type="button"
            className={`nav-item ${active === item.id ? "nav-item-active" : ""}`}
            aria-current={active === item.id ? "page" : undefined}
            onClick={() => onSelect(item.id)}
          >
            <Icon name={item.icon} />
            <span className="nav-title">{item.label}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar-footer">
        <div className="optimization">
          <div className="optimization-top">
            <span>Применено</span>
            <strong>
              {enabledCount}/{totalCount}
            </strong>
          </div>
          <div
            className="meter"
            role="progressbar"
            aria-valuenow={enabledCount}
            aria-valuemin={0}
            aria-valuemax={totalCount}
          >
            <span
              style={{
                transform: `scaleX(${totalCount ? enabledCount / totalCount : 0})`,
              }}
            />
          </div>
          <div className="optimization-note">Исходные значения в backup.json</div>
        </div>
        <div className="admin-line">
          <Icon name="lock" />
          {adminLabel || "Права администратора"}
        </div>
      </div>
    </aside>
  );
}
