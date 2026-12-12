# VitroOS 2.2 (Spatial Glass + Native Rust Files)

Оригинальный минималистичный дистрибутив Linux на базе **Debian 12 Minimal** с собственной пространственной стеклянной оболочкой (**Spatial Glass Shell**), палитрой «дымчатый обсидиан · опаловый жемчуг · шампань-янтарь», встроенным **JSON-RPC 2.0 MCP-сервером** и системой **8 модульных навыков ОС**.

## Что делает VitroOS 2.0 оригинальной
- **Без шаблонной верхней панели и без macOS-дока**: единый лёгкий процесс [`vitro-shell`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/overlay/usr/local/bin/vitro-shell) (Python + GTK3 + Cairo RGBA) рисует 3 авторских стеклянных элемента с физическим верхним бликом и настоящим `dual_kawase` размытием:
  1. **Левый вертикальный стеклянный рельс** (`Vitro-spine`) — ядро Командной линзы `❖`, закреплённые программы, вертикальные точки рабочих пространств, `EN/RU` и питание.
  2. **Правый верхний остров телеметрии** (`Vitro-island`) — живое Cairo-кольцо ОЗУ, счётчик окон, мгновенное переключение уровня стекла `✦ Стекло`, сеть, звук, часы и русская дата.
  3. **Фоновая карточка навыков** (`Vitro-desk`, всегда под окнами) — статус ОЗУ/ZRAM, бейдж `● MCP + 8 НАВЫКОВ` и 6 кнопок быстрого запуска.
- **Нативный стеклянный проводник на Rust ([`vitro-files`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/apps/vitro-files/src/main.rs))**: 445 КБ бинарник (вдохновлён COSMIC Files, Yazi и Spacedrive) — безрамочное матовое стекло, 3 панели (Места + шкала диска · Сетка/Список · Живой инспектор превью картинок и кода), кликабельные «хлебные крошки» и мгновенный фильтр.
- **Собственная Командная линза ([`vitro-lens`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/overlay/usr/local/bin/vitro-lens))**: единый стеклянный поиск по программам (с чёткими SVG-иконками) и по встроенным навыкам ОС.
- **Студия Vitro 2.0 ([`vitro-studio`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/overlay/usr/local/bin/vitro-studio))**: переключение уровня размытия стекла на лету, 3 архитектурных стеклянных сцены обоев (`Eclipse`, `Monolith`, `Quartz`), управление навыками, живой тест MCP-сервера, монитор ОЗУ/ZRAM и установщик на диск.
- **Встроенный MCP-сервер ([`vitro-mcp-server`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/overlay/usr/local/bin/vitro-mcp-server)) + Навыки ([`vitro-skill`](file:///home/ubuntu/.gemini/antigravity/scratch/vitro-os/overlay/usr/local/bin/vitro-skill))**:
  - Конфиг для подключения ИИ-агентов: `/etc/vitro/mcp-config.json`
  - 8 нативных MCP-инструментов (`vitro_system_status`, `vitro_set_glass_mode`, `vitro_switch_wallpaper`, `vitro_boost_ram`, `vitro_list_skills`, `vitro_run_skill`, `vitro_launch_app`, `vitro_notify`)
  - 8 встроенных навыков ОС в `/etc/vitro/skills/registry.json` (`ram-boost`, `glass-studio`, `scene-switch`, `focus-mode`, `instant-shot`, `wifi-connect`, `mcp-inspector`, `install-os`).

## Быстрый запуск и пересборка
```bash
# Запустить в QEMU (UEFI, 1024 МБ ОЗУ)
./test-qemu.sh uefi 1024

# Запустить в QEMU (Legacy BIOS, 768 МБ ОЗУ)
./test-qemu.sh bios 768

# Пересобрать ISO после правок (~19 сек)
./build.sh
```

- **Логин / Пароль (`vitro` и `root`)**: `vitro` (автовход сразу в систему, `sudo` без пароля в Live-режиме).
