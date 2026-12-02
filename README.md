<div align="center">

<img src="docs/brand/hero.svg" alt="VoidTweaker" width="100%">

**Windows 10 / 11 · Tauri v2 · Rust · React + TypeScript**

</div>

# VoidTweaker

Системный твикер для Windows. Меняет реестр, службы, сетевые параметры и схему питания. Исходные значения пишутся в `backup.json` до первого изменения.

Без фонового агента. Без телеметрии приложения. Без облака.

> Пет-проект. Перед публикацией стоит проверить сборки на чистых VM Windows 10 и 11.

## Экраны

<table>
  <tr>
    <td width="50%"><a href="docs/screens/01-welcome.png"><img src="docs/screens/01-welcome.png" alt="Экран входа" width="100%"></a><br><sub>Экран входа</sub></td>
    <td width="50%"><a href="docs/screens/02-dashboard.png"><img src="docs/screens/02-dashboard.png" alt="Дашборд" width="100%"></a><br><sub>Дашборд</sub></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/screens/03-nvidia.png"><img src="docs/screens/03-nvidia.png" alt="Раздел NVIDIA" width="100%"></a><br><sub>Раздел NVIDIA</sub></td>
    <td width="50%"><a href="docs/screens/05-network.png"><img src="docs/screens/05-network.png" alt="Сеть и пинг" width="100%"></a><br><sub>Сеть и пинг</sub></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/screens/06-cleanup.png"><img src="docs/screens/06-cleanup.png" alt="Очистка" width="100%"></a><br><sub>Очистка</sub></td>
    <td width="50%"><a href="docs/screens/07-onboarding.png"><img src="docs/screens/07-onboarding.png" alt="Первый запуск" width="100%"></a><br><sub>Первый запуск</sub></td>
  </tr>
</table>

Нижний док. Единственная поверхность с liquid glass.

<img src="docs/screens/04-dock.png" alt="Нижний док" width="520">

Интерфейс на AMOLED-чёрном. Поверхности монохромные. Цветных акцентов нет.

## Что меняется

**Игры.** GameDVR и оверлей Xbox. `GPU Priority = 8` и `Priority = 6` для задач Games. Ultimate Performance, мышь 1:1, `HwSchMode = 2`, службы Xbox Live. `HiberbootEnabled = 0` выключает гибридный запуск, старт системы становится дольше. Ultimate Performance жрёт больше энергии в простое. Службы Xbox отключают Game Bar и достижения. HAGS требует ребута и поддержки драйвером.

**Сеть.** `TCPNoDelay = 1`, `TcpAckFrequency = 1`, `NetworkThrottlingIndex = 0xFFFFFFFF`. DNS системный, Cloudflare или Quad9, замер пинга. `autotuninglevel=normal` и `ecncapability=disabled` через `netsh`. `MaxCacheTtl = 0` и `MaxNegativeCacheTtl = 0`. Отказ от кэша увеличивает число запросов.

**Приватность.** `DiagTrack` и `AllowTelemetry = 0`. Рекламный ID, трекинг запуска программ и документов. Диагностические задачи Compatibility Appraiser и CEIP. Веб-результаты и облачные подсказки в поиске Windows. `DisableLocation = 1` в политике `LocationAndSensors`. Камера и микрофон через `LetAppsAccessCamera` и `LetAppsAccessMicrophone` в `AppPrivacy`. Часть диагностики, карты и погода перестают работать.

**Debloat.** Кнопка Copilot через `ShowCopilotButton = 0`. Виджеты через `TaskbarDa = 0`. Подсказки START и экрана блокировки через `SystemPaneSuggestionsEnabled` и подписки `ContentDeliveryManager`. Рекомендованные приложения через `DisableWindowsConsumerFeatures = 1`. Фоновые приложения через `GlobalUserDisabled = 1`, уведомления приходят с задержкой. `EnableClipboardHistory = 0` убирает историю Win+V. Пакеты приложений не удаляются, меняются только параметры оболочки.

**NVIDIA.** `SendTelemetryData = 0` в `nvlddmkm\Global\Startup`. Задачи `NvTmMon` и `NvTmRep`. Индикатор DLSS через `ShowDlssIndicator = 1024`. Параметр телеметрии требует ребута. Индикатор добавляет служебный оверлей в игре.

**AMD.** `EnableUlps = 0` и `EnableUlps_NA = 0` в ключах GPU. Служба `AUEPLauncher`. ULPS требует ребута. На части систем возможны чёрные экраны.

Разделы NVIDIA и AMD заблокированы для чужого GPU. Вендор берётся из `DriverDesc`.

**Очистка.** `C:\Windows\Temp`, папка Temp текущего пользователя, кэш шейдеров DirectX. Кэш пересобирается при следующем запуске игр.

## Установка

Файлы лежат в `release/`.

- `VoidTweaker_0.2.0_x64-setup.exe`. Основной вариант. Ставит WebView2 через `embedBootstrapper`, требует права администратора.
- `voidtweaker.exe`. Отдельный файл. WebView2 должен быть уже установлен.

Из-за манифеста `requireAdministrator` UAC появляется при каждом запуске. Инсталлятор NSIS работает `perMachine`. В GitHub Releases лучше публиковать установщик.

## Бэкап и откат

Перед каждым изменением `backup.json` сохраняет:

- исходное значение реестра, тип и сырые байты, либо факт отсутствия значения;
- состояние службы, тип запуска и запущена она или остановлена;
- активную схему питания;
- DNS всех сетевых интерфейсов;
- исходное значение параметра `netsh` и команду для возврата;
- включённость задач планировщика Windows.

Запись идёт только если для ресурса ещё нет бэкапа. Повторное применение не перезаписывает исходное состояние. Откат возвращает ровно то, что было до первого применения. Вызовы `sc`, `netsh`, `powercfg` и `ping` идут без консольного окна.

## Первый запуск и вход

При первом открытии приложение просит выбрать Windows 10 или 11 и ввести имя. Ответ сохраняется в `config.json` рядом с `backup.json`.

Каждый следующий запуск начинается с полноэкранного приветствия. Строка с той же фразой остаётся и на дашборде. Фразы берутся из набора Hello, Holla, Hey, Hi, Welcome back и Good to see you. Экран остаётся до нажатия. Имя и версию Windows можно поменять кнопкой «Изменить» на дашборде.

Анимация есть на экране входа. В нижнем доке остаются только переходы при наведении. Liquid glass остаётся в доке. Остальной интерфейс матовый.

## Команды Tauri

| Команда | Назначение |
| --- | --- |
| `get_tweak_catalog` | список твиков, вкладок и описаний |
| `get_tweaks_status` | какие твики уже применены |
| `apply_tweak(id)` | применить твик, записав бэкап |
| `revert_tweak(id)` | вернуть исходные значения только этого твика |
| `revert_all()` | полный откат и очистка backup.json |
| `get_dns_providers`, `get_dns_state`, `set_dns_provider(id)` | DNS |
| `measure_ping(host)` | средний, min и max пинг, потери |
| `get_cleanup_report`, `run_cleanup(ids)` | очистка и подсчёт освобождённого места |
| `get_system_info`, `get_backup_path` | дашборд и диагностика |
| `get_app_config`, `save_app_config(config)` | версия Windows, ник, флаг первого запуска |

## Сборка

```bash
npm install
npm run tauri build
```

Результат появляется в `src-tauri/target/release/`. Готовые копии лежат в `release/`.

## Структура

```text
VoidTweaker/
├── docs/                     скриншоты и графика для репозитория
├── release/                  готовые exe и установщик
├── src/
│   ├── api.ts                обёртки над Tauri invoke
│   ├── types.ts              типы команд Rust и TS
│   ├── App.tsx               состояние, вкладки, toast, откат
│   ├── App.css               AMOLED, монохром, сетка 4px
│   ├── components/
│   │   ├── Icon.tsx          инлайн SVG-иконки
│   │   ├── Sidebar.tsx       сайдбар со всеми разделами
│   │   ├── BottomDock.tsx    нижний док, единственный liquid glass слой
│   │   ├── Onboarding.tsx    выбор Windows и имени при первом запуске
│   │   ├── WelcomeScreen.tsx экран приветствия при каждом входе
│   │   └── ui.tsx            Panel, Toggle, KindBadge, TweakCard, StatCard
│   └── views/
│       ├── Dashboard.tsx     CPU, GPU, RAM и статус твиков
│       ├── TweaksView.tsx    вкладки твиков
│       ├── NetworkView.tsx   DNS и замер пинга
│       └── CleanupView.tsx   удаление Temp и подсчёт освобождённого места
└── src-tauri/
    ├── build.rs              манифест Tauri с Common Controls v6 и UAC
    ├── tauri.conf.json       productName, окно, NSIS perMachine
    ├── Cargo.toml            tauri 2, serde, winreg, sysinfo, windows-sys
    └── src/
        ├── main.rs           точка входа бинарника
        ├── lib.rs            Tauri commands и generate_handler!
        ├── error.rs          AppError, сериализуемый в frontend
        └── tweaks/
            ├── mod.rs        публичные реэкспорты модулей
            ├── catalog.rs    метаданные твиков для UI
            ├── engine.rs     apply, revert, revert_all, status
            ├── backup.rs     %LOCALAPPDATA%\VoidTweaker\backup.json
            ├── registry.rs   чтение и запись HKLM и HKCU через winreg
            ├── service.rs    управление службами через sc.exe с бэкапом состояния
            ├── power.rs      Ultimate Performance через powercfg
            ├── dns.rs        DNS через netsh и реестр интерфейсов
            ├── network_tuning.rs TCP autotuning и ECN через netsh
            ├── scheduled_task.rs задачи через schtasks /xml
            ├── ping.rs       замер задержки через ping.exe
            ├── config.rs     %LOCALAPPDATA%\VoidTweaker\config.json
            ├── cleanup.rs    Windows Temp, User Temp, D3DSCache
            ├── system_info.rs CPU, GPU, RAM, вендор GPU, права администратора
            └── process.rs    запуск системных утилит без консольного окна
```

## Лицензия

Проект проприетарный. Пастить ссылки и обзоры можно. Копировать код, дизайн, название и сборки нельзя без письменного разрешения. Полные условия в [LICENSE](LICENSE). Сообщения о проблемах описаны в [SECURITY.md](SECURITY.md).
