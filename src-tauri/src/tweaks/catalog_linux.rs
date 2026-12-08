use super::TweakMeta;

static ALL: &[TweakMeta] = &[
    // ── Производительность ───────────────────────────────────────
    TweakMeta {
        id: "linux_swappiness",
        tab: "games",
        title: "Swappiness = 10",
        description: "Снижает vm.swappiness до 10 (меньше свопа под нагрузкой). Работает на всех дистрибутивах через sysctl.d.",
        kind: "file",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_cpu_performance",
        tab: "games",
        title: "CPU governor: performance",
        description: "Ставит governor performance для всех CPU (через cpupower/systemd unit). Откат возвращает schedutil/ondemand.",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_trim",
        tab: "games",
        title: "TRIM (fstrim.timer)",
        description: "Включает периодический TRIM для SSD (systemd fstrim.timer). Полезно для SSD/NVMe.",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },

    // ── Сеть ────────────────────────────────────────────────────
    TweakMeta {
        id: "linux_dns_cloudflare",
        tab: "network",
        title: "DNS: Cloudflare",
        description: "Ставит DNS 1.1.1.1/1.0.0.1 через systemd-resolved (resolvectl). Работает на Ubuntu/Debian/Fedora/Arch/Pop/Mint/Zorin/SteamOS и др. с systemd-resolved.",
        kind: "dns",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_dns_quad9",
        tab: "network",
        title: "DNS: Quad9",
        description: "Ставит DNS 9.9.9.9/149.112.112.112 через systemd-resolved. Альтернатива Cloudflare с блокировкой вредоносных доменов.",
        kind: "dns",
        control: "toggle",
        requires_reboot: false,
    },

    // ── Приватность / телеметрия ────────────────────────────────
    TweakMeta {
        id: "linux_ubuntu_telemetry",
        tab: "privacy",
        title: "Ubuntu telemetry/reporting",
        description: "Отключает ubuntu-report, popularity-contest, apport и whoopsie (Ubuntu/Pop/Zorin/Mint). На других дистрибутивах применяет только то, что найдено.",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_disable_apport",
        tab: "privacy",
        title: "Crash reports (apport/whoopsie)",
        description: "Отключает apport и whoopsie crash reporting (Ubuntu/Debian и производные).",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_fedora_telemetry",
        tab: "privacy",
        title: "Fedora telemetry (countme)",
        description: "Отключает DNF countme и dnf-makecache timer (Fedora/RHEL). На других дистрибутивах не делает ничего.",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_pkgstats",
        tab: "privacy",
        title: "Arch pkgstats",
        description: "Отключает/маскирует pkgstats.timer (Arch/EndeavourOS/Manjaro).",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },

    // ── Debloat / навязывание ───────────────────────────────────
    TweakMeta {
        id: "linux_snap_disable",
        tab: "debloat",
        title: "Snapd (отключить)",
        description: "Останавливает и отключает snapd/snapd.socket/snapd.seeded (Ubuntu/Mint/Zorin/Pop). Не удаляет пакеты сам, но убирает фоновые сервисы и автозапуск.",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_snap_block",
        tab: "debloat",
        title: "Блокировка авто-установки snapd (APT)",
        description: "Создаёт APT pref, запрещающий установку snapd (Ubuntu/Debian). Защищает от навязчивой установки snap через firefox/chromium transitional packages.",
        kind: "file",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_motd_ads",
        tab: "debloat",
        title: "Ubuntu MOTD/ads",
        description: "Отключает motd-news и ubuntu-advantage/ESM рекламные хуки в MOTD (Ubuntu/Pop/Zorin/Mint).",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_flatpak_cleanup",
        tab: "debloat",
        title: "Flatpak unused cleanup",
        description: "Удаляет неиспользуемые Flatpak runtimes/apps (`flatpak uninstall --unused`). Одноразовое действие очистки; не отключает Flatpak.",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },

    // ── Безопасность ────────────────────────────────────────────
    TweakMeta {
        id: "linux_firewall",
        tab: "privacy",
        title: "Firewall (ufw/firewalld)",
        description: "Включает firewall: ufw (Ubuntu/Debian/Mint/Pop/Zorin) или firewalld (Fedora/RHEL/SteamOS/Chimera). Настраиваемый базовый рубеж.",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_auto_updates",
        tab: "privacy",
        title: "Авто-обновления безопасности",
        description: "Включает unattended-upgrades (Debian/Ubuntu) или dnf-automatic security updates (Fedora/RHEL).",
        kind: "command",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "linux_sysctl_hardening",
        tab: "debloat",
        title: "Sysctl hardening (базовый)",
        description: "Применяет базовый hardening: ограничение dmesg, защита symlink/hardlink, запрет kexec (sysctl.d). Совместимо с большинством дистрибутивов.",
        kind: "file",
        control: "toggle",
        requires_reboot: false,
    },
];

pub(super) fn all() -> Vec<TweakMeta> {
    ALL.to_vec()
}

pub(super) fn find(id: &str) -> Option<&'static TweakMeta> {
    ALL.iter().find(|tweak| tweak.id == id)
}
