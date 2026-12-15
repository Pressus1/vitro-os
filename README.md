# VitroOS 3.1

Лёгкий Live-дистрибутив на базе Debian 12 для компьютеров x86-64. По умолчанию запускается лёгкая панель на C++. Нажмите **Super+G**, чтобы переключиться на Spatial Glass или вернуться в Lite без закрытия приложений. В комплекте есть проводник на Rust, установщик программ на C++ и движок для локальных моделей GGUF.

[Скриншоты](#скриншоты) · [Сборка ISO](#сборка-iso) · [Запуск в QEMU](#запуск-в-qemu) · [Локальный ИИ](docs/AI.md) · [Устройство системы](#устройство-системы)

![Рабочий стол VitroOS 3.1 с обоями Eclipse, панелью приложений и карточкой навыков](docs/screenshots/desktop.png)

## Скриншоты

Снимки сделаны в QEMU при загрузке Live ISO с двумя виртуальными ядрами и 1 ГиБ ОЗУ. В простое у VitroOS 3.1 Lite было занято около **121 МиБ** по оценке MemTotal − MemAvailable. Система также загрузилась с 512 МиБ ОЗУ. Для браузера и моделей потребуется больше памяти. [Методика и сравнительные замеры](docs/benchmarks/README.md).

| Меню · Super | Быстрые настройки · Super+X |
| --- | --- |
| [![Приложения и поиск](docs/screenshots/menu.png)](docs/screenshots/menu.png) | [![Управление системой](docs/screenshots/quick.png)](docs/screenshots/quick.png) |

| Проводник · Super+E | Программы · Super+A |
| --- | --- |
| [![Vitro Files с боковой панелью мест и предпросмотром](docs/screenshots/files.png)](docs/screenshots/files.png) | [![Окно установки программ, драйверов и обновлений](docs/screenshots/programs.png)](docs/screenshots/programs.png) |
| **Командная линза · Super+R** | **Студия Vitro · Super+I** |
| [![Поиск по приложениям, навыкам и инструментам MCP](docs/screenshots/lens.png)](docs/screenshots/lens.png) | [![Выбор обоев и интенсивности размытия в Студии](docs/screenshots/studio.png)](docs/screenshots/studio.png) |

[Посмотреть рабочий стол Spatial Glass](docs/screenshots/glass.png)

## Первые шаги

- **Быстрый доступ.** Клавиша Super открывает поиск программ и настроек. Нажмите Super+X для доступа к сети, микрофону, экрану и режиму «Не беспокоить». Щелчок по часам открывает те же настройки.
- **Проводник.** Ctrl+L открывает путь, Ctrl+F включает фильтр, Ctrl+H показывает скрытые файлы, Ctrl+Shift+N создаёт папку, F2 переименовывает выбранный объект. Delete отправляет его в корзину после подтверждения. Для групповых операций выберите «Ещё действия…».

- **Установка программ.** Скачайте файл `.deb` и дважды щёлкните по нему в проводнике. После подтверждения APT проверит зависимости. Для поиска пакета по имени нажмите **Super+A**.
- **AppImage.** Для современных файлов типа 2 используется режим `--appimage-extract-and-run`. Он доступен не во всех версиях AppImage. Запускайте только файлы из доверенных источников.
- **Локальный чат.** Нажмите **Super+A** и выберите файл GGUF на диске. Модели в ISO не включены. [Настройка потоков и контекста](docs/AI.md).
- **Рабочий стол.** Нажмите **Super+S**, чтобы сменить обои, **Super+T** для терминала или **Super+B** для браузера. Клавиша Super обычно отмечена логотипом Windows.

> [!WARNING]
> В Live-сеансе изменения теряются при перезагрузке. Для пользователей `vitro` и `root` задан пароль `vitro`, а `sudo` работает без пароля. Установщик на диск стирает выбранный накопитель и копирует настройки Live. Для знакомства с системой используйте виртуальную машину. Перед постоянным использованием смените пароли, отключите автоматический вход и уберите правило беспарольного sudo.

## Сборка ISO

На Linux x86-64 понадобятся Git, Docker Engine и доступ к сети. Сборка запускает привилегированный контейнер. На первом запуске она загружает исходники и зависимости, компилирует ядро и две версии llama.cpp.

```bash
git clone https://github.com/Pressus1/vitro-os.git
cd vitro-os
./build.sh
```

Образ появится в `output/vitro-os-3.1-amd64.iso`. Скрипт создаёт и проверяет файл SHA-256 рядом с ним. Для повторной проверки выполните команду из корня проекта.

```bash
(cd output && sha256sum -c vitro-os-3.1-amd64.iso.sha256)
```

Чтобы ограничить число параллельных задач при компиляции ядра и движка, используйте `JOBS=2 ./build.sh`. Флаг `--clean` удаляет тома Docker `vitro-build3` и `vitro-k3`, включая закрытый ключ локального архива пакетов.

<details>
<summary>Пересборка проводника после изменений в Rust</summary>

По умолчанию в образ попадает готовый файл из `overlay/usr/local/bin/`. Для его обновления нужны Cargo, Rust, pkg-config и заголовки GTK 3. Собирайте в окружении Debian 12 для совместимости с Live-системой.

```bash
cd apps/vitro-files
cargo build --release --locked
install -m 755 target/release/vitro-files vitro-files-bin
install -m 755 target/release/vitro-files ../../overlay/usr/local/bin/vitro-files
cd ../..
./build.sh
```

</details>

## Запуск в QEMU

Установите QEMU для x86-64 с поддержкой GTK. Для UEFI понадобится OVMF. Если файл `/usr/share/OVMF/OVMF_CODE_4M.fd` отсутствует, скрипт использует BIOS. KVM включается автоматически при наличии доступа к `/dev/kvm`.

```bash
./test-qemu.sh uefi 2048
# Или с BIOS и 1 ГиБ ОЗУ
./test-qemu.sh bios 1024
```

Основное ядро Vitro не подписано для Secure Boot. Если на компьютере не работает графика или не определяется устройство, попробуйте последний пункт меню GRUB с резервным ядром Debian.

## Устройство системы

| Компонент | Реализация |
| --- | --- |
| [linux-vitro](scripts/kernel.sh) | Linux 6.1 с конфигурацией Vitro, MGLRU, THP отключены по умолчанию с отдельным режимом madvise в GRUB и [ZRAM со сжатием zstd](config/zram.conf) |
| [vitro-desktop](overlay/usr/local/bin/vitro-shell) | [Панель](apps/native/panel.cpp) на C++ / X11 и [меню](apps/native/menu.cpp) на GTK 3. Альтернативный режим Spatial Glass использует Python, GTK 3 и Picom |
| [vitro-files](apps/vitro-files/src/main.rs) | Проводник на Rust с сеткой, списком, фильтром и предпросмотром |
| [vitro-store, vitro-update и vitro-drivers](apps/native/store.cpp) | Интерфейс на C++ для APT, обновлений и просмотра PCI-устройств. Рекомендации по прошивкам для части устройств AMD, Intel и Realtek |
| [vitro-ai](apps/native/ai.cpp) | llama.cpp на CPU с автоматическим выбором базовой сборки или AVX2 |
| [MCP-сервер](overlay/usr/local/bin/vitro-mcp-server) | JSON-RPC 2.0 и [восемь системных навыков](overlay/etc/vitro/skills/registry.json) |

[Скрипт упаковки](scripts/packages.sh) создаёт семь пакетов и подписывает локальный APT-архив в `/opt/vitro/packages`. Системные пакеты обновляются из репозиториев Debian. Для обновления собственных компонентов Vitro нужен новый архив.
