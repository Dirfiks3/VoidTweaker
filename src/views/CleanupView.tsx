import { useEffect, useState } from "react";
import { Icon } from "../components/Icon";
import { KindBadge, Panel, PrimaryButton, SectionHeader } from "../components/ui";
import type { CleanupRunResult, CleanupTarget } from "../types";
import { formatBytes } from "../utils/format";

const SAFE_DEFAULTS = new Set(["windows_temp", "user_temp", "dx_shader_cache"]);

export function CleanupView({
  targets,
  lastRun,
  running,
  onClean,
}: {
  targets: CleanupTarget[];
  lastRun: CleanupRunResult | null;
  running: boolean;
  onClean: (ids: string[]) => void;
}) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [initialized, setInitialized] = useState(false);

  useEffect(() => {
    if (!initialized && targets.length > 0) {
      setSelected(
        new Set(targets.filter((target) => SAFE_DEFAULTS.has(target.id)).map((target) => target.id)),
      );
      setInitialized(true);
    }
  }, [initialized, targets]);

  const toggle = (id: string) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const totalSelected = targets
    .filter((target) => selected.has(target.id))
    .reduce((sum, target) => sum + target.sizeBytes, 0);

  return (
    <div className="view">
      <SectionHeader
        eyebrow="Обслуживание"
        title="Очистка"
        subtitle="Temp, кэш DirectX и остатки нежелательных программ."
      />

      <Panel className="cleanup-summary">
        <div>
          <span>Выбрано к удалению</span>
          <strong>{formatBytes(totalSelected)}</strong>
        </div>
        <PrimaryButton
          icon="trash"
          disabled={running || selected.size === 0}
          onClick={() => onClean([...selected])}
        >
          {running ? "Удаление" : "Удалить выбранное"}
        </PrimaryButton>
      </Panel>

      <div className="cleanup-list">
        {targets.map((target) => {
          const checked = selected.has(target.id);
          return (
            <Panel
              key={target.id}
              className={`cleanup-card ${checked ? "cleanup-card-selected" : ""}`}
            >
              <button
                type="button"
                className={`checkbox ${checked ? "checkbox-on" : ""}`}
                aria-label={`Выбрать ${target.name}`}
                aria-pressed={checked}
                onClick={() => toggle(target.id)}
              >
                {checked && <Icon name="check" size={12} />}
              </button>
              <div className="cleanup-copy">
                <div className="tweak-title-row">
                  <h3>{target.name}</h3>
                  <KindBadge kind="files" />
                </div>
                <p>{target.description}</p>
                <div className="cleanup-paths">
                  {target.paths.map((path) => (
                    <code key={path}>{path}</code>
                  ))}
                </div>
              </div>
              <div className="cleanup-size">
                <strong>{formatBytes(target.sizeBytes)}</strong>
                <span>{target.fileCount} файлов</span>
              </div>
            </Panel>
          );
        })}
      </div>

      {lastRun && (
        <Panel className="cleanup-result">
          <Icon name="check" />
          <div>
            <strong>Освобождено {formatBytes(lastRun.freedBytes)}</strong>
            <p>
              {lastRun.perTarget.map((target) => target.name).join(", ") || "Категорий нет"}
            </p>
          </div>
        </Panel>
      )}
    </div>
  );
}
