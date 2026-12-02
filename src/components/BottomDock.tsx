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

/// Единственное место с liquid glass. Нижний док, как на macOS.
export function BottomDock({
  active,
  onSelect,
}: {
  active: TabId;
  onSelect: (tab: TabId) => void;
}) {
  return (
    <nav className="dock" aria-label="Быстрый доступ к разделам">
      {items.map((item) => (
        <button
          key={item.id}
          type="button"
          className={`dock-item ${active === item.id ? "dock-item-active" : ""}`}
          title={item.label}
          aria-label={item.label}
          aria-current={active === item.id ? "page" : undefined}
          onClick={() => onSelect(item.id)}
        >
          <Icon name={item.icon} />
        </button>
      ))}
    </nav>
  );
}
