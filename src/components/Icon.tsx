import type { JSX } from "react";

export type IconName =
  | "dashboard"
  | "gamepad"
  | "network"
  | "shield"
  | "trash"
  | "refresh"
  | "check"
  | "bolt"
  | "cpu"
  | "gpu"
  | "ram"
  | "lock"
  | "nvidia"
  | "amd"
  | "sweep"
  | "user";

const paths: Record<IconName, JSX.Element> = {
  dashboard: (
    <>
      <rect x="3" y="3" width="7" height="7" rx="1.5" />
      <rect x="14" y="3" width="7" height="7" rx="1.5" />
      <rect x="3" y="14" width="7" height="7" rx="1.5" />
      <rect x="14" y="14" width="7" height="7" rx="1.5" />
    </>
  ),
  gamepad: (
    <>
      <path d="M6.5 8h11a4 4 0 0 1 3.9 4.9l-1.1 5A3 3 0 0 1 17.4 20c-1 0-1.8-.6-2.4-1.4L14 17h-4l-1 1.6c-.6.8-1.4 1.4-2.4 1.4a3 3 0 0 1-2.9-2.1l-1.1-5A4 4 0 0 1 6.5 8Z" />
      <path d="M7.5 11.5v3M6 13h3M16 12.5h.01M18 15h.01" />
    </>
  ),
  network: (
    <>
      <path d="M5 12a7 7 0 0 1 14 0M8 15a4 4 0 0 1 8 0" />
      <circle cx="12" cy="18" r="1.5" />
      <path d="M2 9a14 14 0 0 1 20 0" />
    </>
  ),
  shield: (
    <>
      <path d="M12 3 5 6v5c0 4.6 2.9 8.3 7 10 4.1-1.7 7-5.4 7-10V6l-7-3Z" />
      <path d="m9 12 2 2 4-4" />
    </>
  ),
  trash: <path d="M4 7h16M9 7V5h6v2M6 7l1 13h10l1-13M10 11v6M14 11v6" />,
  refresh: (
    <>
      <path d="M20 12a8 8 0 1 1-2.6-5.9" />
      <path d="M20 4v5h-5" />
    </>
  ),
  check: <path d="m5 12 4.5 4.5L19 7" />,
  bolt: <path d="M13 3 5 14h6l-1 7 8-11h-6l1-7Z" />,
  cpu: (
    <>
      <rect x="7" y="7" width="10" height="10" rx="1.5" />
      <path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3" />
    </>
  ),
  gpu: (
    <>
      <rect x="3" y="6" width="18" height="12" rx="2" />
      <circle cx="12" cy="12" r="3" />
      <path d="M6 18v2M18 18v2M7 6V4M17 6V4" />
    </>
  ),
  ram: (
    <>
      <rect x="3" y="7" width="18" height="10" rx="1.5" />
      <path d="M7 17v2M12 17v2M17 17v2M6 10h2M11 10h2M16 10h2" />
    </>
  ),
  lock: (
    <>
      <rect x="5" y="10" width="14" height="10" rx="2" />
      <path d="M8 10V7a4 4 0 0 1 8 0v3" />
    </>
  ),
  nvidia: (
    <>
      <rect x="4" y="7" width="16" height="10" rx="2" />
      <path d="M8 10v4M12 10l3 4M15 10l-3 4M7 17v2M17 17v2" />
    </>
  ),
  amd: (
    <>
      <rect x="4" y="7" width="16" height="10" rx="2" />
      <path d="m8 15 3-6 3 6M13 9h3" />
      <path d="M7 17v2M17 17v2" />
    </>
  ),
  sweep: (
    <>
      <path d="M4 20h16M6 17l9-9 3 3-9 9H6v-3Z" />
      <path d="M14 6l3-3 4 4-3 3M8 6l1-2M12 4l1-2" />
    </>
  ),
  user: (
    <>
      <circle cx="12" cy="8" r="3.5" />
      <path d="M5 20c.8-3.3 3.5-5 7-5s6.2 1.7 7 5" />
    </>
  ),
};

interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
}

export function Icon({ name, size = 18, className }: IconProps) {
  return (
    <svg
      className={className}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {paths[name]}
    </svg>
  );
}
