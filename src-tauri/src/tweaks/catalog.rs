use serde::Serialize;

/// Что твик трогает. UI показывает это вместо оценочных бейджей.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakMeta {
    pub id: &'static str,
    pub tab: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// `registry` | `service` | `netsh` | `task` | `power` | `dns`
    pub kind: &'static str,
    /// `toggle` | `select`
    pub control: &'static str,
    pub requires_reboot: bool,
}

static ALL: &[TweakMeta] = &[
    // ── Игры и FPS ──────────────────────────────────────────────
    TweakMeta {
        id: "disable_gamedvr",
        tab: "games",
        title: "GameDVR и оверлей Xbox",
        description: "Вырубает фоновый захват экрана и оверлей Xbox. Освобождает немного видеопамяти.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "gpu_priority",
        tab: "games",
        title: "Приоритет игр",
        description: "Ставит GPU Priority = 8 и Priority = 6 для задач Games. Игры идут выше фоновых процессов в планировщике мультимедиа.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "ultimate_performance",
        tab: "games",
        title: "Ultimate Performance",
        description: "Активирует скрытую схему Ultimate Performance. Побочка: выше энергопотребление в простое.",
        kind: "power",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "mouse_1to1",
        tab: "games",
        title: "Мышка 1:1",
        description: "Обнуляет MouseSpeed и оба порога ускорения. Нужен релогин.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "hw_gpu_scheduling",
        tab: "games",
        title: "HAGS",
        description: "Ставит HwSchMode = 2. Нужен ребут. Без поддержки драйвером твик не сработает.",
        kind: "registry",
        control: "toggle",
        requires_reboot: true,
    },
    TweakMeta {
        id: "xbox_services",
        tab: "games",
        title: "Службы Xbox",
        description: "Вырубает XblAuthManager, XblGameSave, XboxGipSvc и XboxNetApiSvc. Побочка: Game Bar и достижения перестанут работать.",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },
    // ── Сеть и пинг ─────────────────────────────────────────────
    TweakMeta {
        id: "tcp_nodelay",
        tab: "network",
        title: "TCP NoDelay",
        description: "Ставит TCPNoDelay = 1 и TcpAckFrequency = 1. Пакеты уходят без ожидания ACK.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "network_throttling",
        tab: "network",
        title: "NetworkThrottlingIndex",
        description: "Пишет 0xFFFFFFFF в NetworkThrottlingIndex. Трафик не ограничивается планировщиком мультимедиа.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "dns_provider",
        tab: "network",
        title: "DNS",
        description: "Меняет NameServer на активных интерфейсах. Варианты: системный, Cloudflare, Quad9.",
        kind: "dns",
        control: "select",
        requires_reboot: false,
    },
    TweakMeta {
        id: "tcp_autotuning",
        tab: "network",
        title: "TCP Auto-Tuning",
        description: "Через netsh ставит autotuninglevel = normal. Окно приёма возвращается к значению по умолчанию.",
        kind: "netsh",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "tcp_ecn",
        tab: "network",
        title: "ECN",
        description: "Через netsh ставит ecncapability = disabled. Маркировка перегрузки уходит из TCP-заголовков.",
        kind: "netsh",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "dns_ttl",
        tab: "network",
        title: "TTL кэша DNS",
        description: "Обнуляет MaxCacheTtl и MaxNegativeCacheTtl. Ответы DNS не кэшируются, растёт число запросов.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    // ── Приватность ─────────────────────────────────────────────
    TweakMeta {
        id: "disable_telemetry",
        tab: "privacy",
        title: "Телеметрия",
        description: "Вырубает DiagTrack и ставит AllowTelemetry = 0. Побочка: часть диагностики Windows перестаёт работать.",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "disable_ad_id",
        tab: "privacy",
        title: "Рекламный ID",
        description: "Вырубает AdvertisingInfo, Start_TrackProgs и Start_TrackDocs. История запусков программ не пишется.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "diagnostic_tasks",
        tab: "privacy",
        title: "Диагностические задачи",
        description: "Вырубает Compatibility Appraiser, ProgramDataUpdater и задачи CEIP. Побочка: меньше отчётов о сбоях.",
        kind: "task",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "search_web",
        tab: "privacy",
        title: "Поиск Windows",
        description: "Ставит BingSearchEnabled = 0, CortanaConsent = 0 и DisableWebSearch = 1. Веб-результаты в поиске пропадают.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    // ── NVIDIA ──────────────────────────────────────────────────
    TweakMeta {
        id: "nv_telemetry",
        tab: "nvidia",
        title: "Телеметрия NVIDIA",
        description: "Ставит SendTelemetryData = 0 в ветке nvlddmkm\\Global\\Startup. Нужен ребут.",
        kind: "registry",
        control: "toggle",
        requires_reboot: true,
    },
    TweakMeta {
        id: "nv_telemetry_tasks",
        tab: "nvidia",
        title: "Задачи NVIDIA",
        description: "Вырубает NvTmMon и NvTmRep в планировщике. Отчёты драйвера не уходят.",
        kind: "task",
        control: "toggle",
        requires_reboot: false,
    },
    TweakMeta {
        id: "nv_dlss_indicator",
        tab: "nvidia",
        title: "Индикатор DLSS",
        description: "Ставит ShowDlssIndicator = 1024. В игре появляется служебный оверлей с режимом DLSS.",
        kind: "registry",
        control: "toggle",
        requires_reboot: false,
    },
    // ── AMD ─────────────────────────────────────────────────────
    TweakMeta {
        id: "amd_ulps",
        tab: "amd",
        title: "ULPS",
        description: "Обнуляет EnableUlps и EnableUlps_NA в ключах GPU. Нужен ребут. Побочка: выше энергопотребление в простое.",
        kind: "registry",
        control: "toggle",
        requires_reboot: true,
    },
    TweakMeta {
        id: "amd_uep_service",
        tab: "amd",
        title: "AMD User Experience Program",
        description: "Вырубает службу AUEPLauncher. Телеметрия AMD перестаёт собираться.",
        kind: "service",
        control: "toggle",
        requires_reboot: false,
    },
];

pub fn all() -> Vec<TweakMeta> {
    ALL.to_vec()
}

pub fn find(id: &str) -> Option<&'static TweakMeta> {
    ALL.iter().find(|tweak| tweak.id == id)
}
