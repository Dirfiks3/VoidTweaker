import type { ReactNode } from "react";
import { Icon } from "./Icon";
import type { TweakMeta, TweakStatus } from "../types";

export function Panel({
  children,
  className = "",
}: {
  children: ReactNode;
  className?: string;
}) {
  return <section className={`panel ${className}`}>{children}</section>;
}

export function SectionHeader({
  eyebrow,
  title,
  subtitle,
  action,
}: {
  eyebrow?: string;
  title: string;
  subtitle?: string;
  action?: ReactNode;
}) {
  return (
    <header className="section-header">
      <div>
        {eyebrow && <div className="eyebrow">{eyebrow}</div>}
        <h1>{title}</h1>
        {subtitle && <p className="section-subtitle">{subtitle}</p>}
      </div>
      {action}
    </header>
  );
}

const kindLabels: Record<string, string> = {
  registry: "Реестр",
  service: "Служба",
  netsh: "netsh",
  task: "Задача",
  power: "Питание",
  dns: "DNS",
  files: "Файлы",
};

export function KindBadge({ kind }: { kind: string }) {
  return <span className="kind-badge">{kindLabels[kind] ?? kind}</span>;
}

export function Toggle({
  checked,
  disabled,
  onChange,
  label,
}: {
  checked: boolean;
  disabled?: boolean;
  onChange: (next: boolean) => void;
  label: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      className={`switch ${checked ? "switch-on" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <span className="switch-knob">{checked && <Icon name="check" size={10} />}</span>
    </button>
  );
}

export function TweakCard({
  meta,
  status,
  busy,
  disabled,
  onToggle,
}: {
  meta: TweakMeta;
  status?: TweakStatus;
  busy: boolean;
  disabled?: boolean;
  onToggle: (next: boolean) => void;
}) {
  const enabled = status?.enabled ?? false;
  return (
    <Panel className={`tweak ${enabled ? "tweak-active" : ""}`}>
      <div className="tweak-copy">
        <div className="tweak-title-row">
          <h3>{meta.title}</h3>
          <KindBadge kind={meta.kind} />
          {meta.requiresReboot && <span className="reboot-note">нужен ребут</span>}
        </div>
        <p>{meta.description}</p>
        {status?.detail && <code className="tweak-detail">{status.detail}</code>}
      </div>
      <Toggle
        checked={enabled}
        disabled={busy || disabled}
        onChange={onToggle}
        label={`${meta.title}: ${enabled ? "вкл" : "откат"}`}
      />
    </Panel>
  );
}

export function StatCard({
  label,
  value,
  hint,
}: {
  label: string;
  value: string;
  hint?: string;
}) {
  return (
    <Panel className="stat-card">
      <div className="stat-label">{label}</div>
      <div className="stat-value">{value}</div>
      {hint && <div className="stat-hint">{hint}</div>}
    </Panel>
  );
}

export function GhostButton({
  children,
  onClick,
  disabled,
  icon,
}: {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
  icon?: "refresh" | "gamepad" | "network" | "shield" | "trash" | "bolt" | "user";
}) {
  return (
    <button type="button" className="ghost-button" onClick={onClick} disabled={disabled}>
      {icon && <Icon name={icon} />}
      {children}
    </button>
  );
}

export function PrimaryButton({
  children,
  onClick,
  disabled,
  icon,
}: {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
  icon?: "refresh" | "gamepad" | "network" | "shield" | "trash" | "bolt" | "user";
}) {
  return (
    <button type="button" className="primary-button" onClick={onClick} disabled={disabled}>
      {icon && <Icon name={icon} />}
      {children}
    </button>
  );
}
