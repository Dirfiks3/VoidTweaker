import type { SystemInfo, TweakMeta, TweakStatus } from "../types";
import { Icon } from "../components/Icon";
import { GhostButton, Panel, SectionHeader, StatCard } from "../components/ui";

export function Dashboard({
  info,
  catalog,
  statuses,
  backupPath,
  greeting,
  nickname,
  windowsVersion,
  onRevertAll,
  onNavigate,
  onEditProfile,
}: {
  info: SystemInfo | null;
  catalog: TweakMeta[];
  statuses: TweakStatus[];
  backupPath: string;
  greeting: string;
  nickname: string;
  windowsVersion: string;
  onRevertAll: () => void;
  onNavigate: (tab: "games" | "network" | "privacy" | "debloat") => void;
  onEditProfile: () => void;
}) {
  const enabled = statuses.filter((status) => status.enabled);
  const activeTweaks = catalog.filter((meta) =>
    statuses.some((status) => status.id === meta.id && status.enabled),
  );
  const vendor = info?.gpuVendor?.toUpperCase() || "Н/Д";

  return (
    <div className="view">
      <SectionHeader
        eyebrow="Состояние"
        title="Дашборд"
        subtitle="CPU, GPU, память и применённые твики."
        action={
          <GhostButton icon="refresh" onClick={() => window.location.reload()}>
            Обновить
          </GhostButton>
        }
      />

      {greeting && nickname && (
        <div className="greeting">
          <div>
            <div className="greeting-line">
              {greeting}, {nickname}
            </div>
            <div className="greeting-sub">
              Windows {windowsVersion || "н/д"} · GPU {vendor}
            </div>
          </div>
          <GhostButton icon="user" onClick={onEditProfile}>
            Изменить
          </GhostButton>
        </div>
      )}

      <Panel className="readout">
        <div className="readout-copy">
          <div className="eyebrow">Бэкап</div>
          <h2>
            {enabled.length} из {statuses.length} твиков применено
          </h2>
          <p>
            Реестр, службы, питание и DNS пишутся в backup.json до первого изменения.
            Откат работает по каждому твику.
          </p>
        </div>
        <div className="readout-plate">
          <div className="readout-value">
            {enabled.length}/{statuses.length}
          </div>
          <div className="readout-label">Применено</div>
          <code className="mono">LOCALAPPDATA / backup.json</code>
        </div>
      </Panel>

      <div className="grid-stats">
        <StatCard
          label="Процессор"
          value={info?.cpu ?? "н/д"}
          hint={`${info?.cores ?? 0} логических ядер`}
        />
        <StatCard label="Видеокарта" value={info?.gpu ?? "н/д"} hint={`Вендор: ${vendor}`} />
        <StatCard
          label="Память"
          value={`${info?.ramUsedGb ?? 0} / ${info?.ramTotalGb ?? 0} ГБ`}
          hint={`Занято ${info?.ramPercent ?? 0}%`}
        />
      </div>

      <div className="env-line">
        <span>{info?.os ?? "Windows"}</span>
        <span>{info?.admin ? "Администратор" : "Без прав администратора"}</span>
      </div>

      <div className="dashboard-columns">
        <Panel>
          <div className="panel-heading">
            <span className="panel-icon">
              <Icon name="bolt" />
            </span>
            <div>
              <h3>Активные твики</h3>
              <p>Что применено к системе.</p>
            </div>
          </div>
          {activeTweaks.length === 0 ? (
            <div className="empty-state">
              Твиков нет. Первый можно включить в разделе «Игры и FPS».
            </div>
          ) : (
            <div className="active-list">
              {activeTweaks.map((meta) => (
                <div className="active-item" key={meta.id}>
                  <span>{meta.title}</span>
                  <span className="mono">вкл</span>
                </div>
              ))}
            </div>
          )}
          <div className="quick-links">
            <GhostButton icon="gamepad" onClick={() => onNavigate("games")}>
              Игры
            </GhostButton>
            <GhostButton icon="network" onClick={() => onNavigate("network")}>
              Сеть
            </GhostButton>
            <GhostButton icon="shield" onClick={() => onNavigate("privacy")}>
              Приватность
            </GhostButton>
            <GhostButton icon="sweep" onClick={() => onNavigate("debloat")}>
              Debloat
            </GhostButton>
          </div>
        </Panel>

        <Panel>
          <div className="panel-heading">
            <span className="panel-icon">
              <Icon name="lock" />
            </span>
            <div>
              <h3>Откат</h3>
              <p>Возврат исходных значений.</p>
            </div>
          </div>
          <p className="panel-text">
            Реестр, службы, схема питания и DNS возвращаются из backup.json.
          </p>
          <div className="backup-path mono">{backupPath || "н/д"}</div>
          <button type="button" className="danger-button" onClick={onRevertAll}>
            <Icon name="refresh" />
            Откатить все
          </button>
        </Panel>
      </div>
    </div>
  );
}
