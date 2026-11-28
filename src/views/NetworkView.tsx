import { useState } from "react";
import { GhostButton, KindBadge, Panel, PrimaryButton, SectionHeader, TweakCard } from "../components/ui";
import type { DnsProvider, DnsState, PingResult, TweakMeta, TweakStatus } from "../types";

function pingPosition(result: PingResult): number {
  const span = result.maxMs - result.minMs;
  if (span <= 0) return 50;
  return Math.min(100, Math.max(0, ((result.averageMs - result.minMs) / span) * 100));
}

export function NetworkView({
  catalog,
  statuses,
  busyIds,
  dns,
  providers,
  ping,
  dnsBusy,
  pingBusy,
  onToggle,
  onDnsChange,
  onPing,
}: {
  catalog: TweakMeta[];
  statuses: TweakStatus[];
  busyIds: Set<string>;
  dns: DnsState | null;
  providers: DnsProvider[];
  ping: PingResult | null;
  dnsBusy: boolean;
  pingBusy: boolean;
  onToggle: (meta: TweakMeta, next: boolean) => void;
  onDnsChange: (id: string) => void;
  onPing: (host: string) => void;
}) {
  const [selected, setSelected] = useState<string | null>(null);
  const tweaks = catalog.filter(
    (meta) => meta.tab === "network" && meta.control === "toggle",
  );

  const activeProvider = selected ?? dns?.provider ?? "system";
  const provider = providers.find((item) => item.id === activeProvider) ?? providers[0];
  const systemDns = dns?.interfaces.find((item) => item.nameServer.trim())?.nameServer.split(",")[0];
  const pingHost = provider?.servers.split(",")[0] || systemDns || "1.1.1.1";

  return (
    <div className="view">
      <SectionHeader
        eyebrow="Сеть"
        title="Сеть и пинг"
        subtitle="TCP, DNS и замер задержки."
      />

      <div className="tweak-list">
        {tweaks.map((meta) => (
          <TweakCard
            key={meta.id}
            meta={meta}
            status={statuses.find((status) => status.id === meta.id)}
            busy={busyIds.has(meta.id)}
            onToggle={(next) => onToggle(meta, next)}
          />
        ))}
      </div>

      <Panel className="dns-card">
        <div className="dns-head">
          <div>
            <div className="tweak-title-row">
              <h3>DNS</h3>
              <KindBadge kind="dns" />
            </div>
            <p>Меняет NameServer на активных интерфейсах.</p>
          </div>
          <div className="dns-current">
            <span>Сейчас</span>
            <strong>{providers.find((item) => item.id === dns?.provider)?.label ?? "Системный"}</strong>
          </div>
        </div>

        <div className="dns-controls">
          <label className="select-wrap">
            <span>Провайдер</span>
            <select
              value={activeProvider}
              disabled={dnsBusy}
              onChange={(event) => setSelected(event.target.value)}
            >
              {providers.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.label}
                </option>
              ))}
            </select>
          </label>
          <PrimaryButton
            icon="bolt"
            disabled={dnsBusy || selected === null || selected === dns?.provider}
            onClick={() => selected && onDnsChange(selected)}
          >
            Применить
          </PrimaryButton>
        </div>

        <div className="dns-footer">
          <div className="dns-servers">
            <span>Серверы</span>
            <code>{provider?.servers || "Системные настройки"}</code>
          </div>
          <GhostButton icon="network" disabled={pingBusy} onClick={() => onPing(pingHost)}>
            {pingBusy ? "Замер" : `Пинг ${pingHost}`}
          </GhostButton>
        </div>

        {ping && (
          <div className="ping-readout">
            <div>
              <div className="ping-average">
                {ping.averageMs}
                <span>мс</span>
              </div>
              <div className="ping-caption">Средний · {ping.host}</div>
            </div>
            <div className="ping-scale">
              <div className="ping-track">
                <div className="ping-range" />
                <div
                  className="ping-marker"
                  style={{ left: `calc(${pingPosition(ping)}% - 1px)` }}
                />
              </div>
              <div className="ping-bounds">
                <span>min {ping.minMs}</span>
                <span>max {ping.maxMs}</span>
              </div>
              <div className="ping-meta">Потери {ping.lossPercent}%</div>
            </div>
          </div>
        )}
      </Panel>
    </div>
  );
}
