# VitroOS 3.2.1

**Debian 12 Live для x86-64 с двумя режимами рабочего стола.** После загрузки работает Lite с панелью на C++. Нажмите **Super+G**, чтобы включить Spatial Glass. Нажмите ещё раз, чтобы вернуться. Открытые приложения остаются в том же сеансе Openbox.

[Скачать ISO и полный ZIP](https://github.com/Pressus1/vitro-os/releases/tag/v3.2.1) · [Сборка](docs/BUILD.md) · [Локальный ИИ и MCP](docs/AI.md) · [Все замеры](docs/benchmarks/3.2.1.md) · [Исследование](docs/RESEARCH.md)

| Lite · экономия памяти | Spatial Glass · то же окно Files |
|---|---|
| [![Lite с проводником](docs/screenshots/files.png)](docs/screenshots/files.png) | [![Glass с тем же проводником](docs/screenshots/glass-files.png)](docs/screenshots/glass-files.png) |

В обновлении 3.2.1 Студия читает список процессов из /proc только на открытой вкладке памяти. В Glass смену окон и раскладки отслеживает модуль C++. В Files исправлены повторное переименование после конфликта и очистка завершённых процессов.

## Что выбрать для слабого ПК

| При 2 ГиБ ОЗУ | VitroOS 3.2.1 Lite | antiX 26.1 Full | Linux Mint 22.3 Xfce |
|---|---:|---:|---:|
| Занято в простое, меньше лучше | **141,66 МиБ** | 196,93 МиБ | 588,71 МиБ |
| CPU за 20 секунд | 0,075% | 0,651% | 0,025% |
| Новых процессов и потоков, включая замер | 8 | 128 | 8 |
| Рабочий стол в этом тесте | Openbox и Vitro Panel | IceWM | Xfce |

В этом запуске VitroOS заняла примерно на **55 МиБ меньше antiX** и на **447 МиБ меньше Mint**. В VitroOS зарегистрировано три занятых тика, в Mint один. Такого интервала мало для уверенного вывода о разнице CPU. Все три ISO загружены в QEMU/KVM с двумя vCPU, VirtIO VGA 1920×1080, без сети и с THP в режиме never. [Исходные показания и ограничения](docs/benchmarks/3.2.1.md).

**Для компьютера с 512 МиБ** выбирайте обычный Lite. Он загрузился и занял 99,37 МиБ по оценке MemTotal − MemAvailable. Для браузера и локальных моделей потребуется дополнительная память. Режим toram переносит образ в память и проверен при 2 ГиБ.

**Для привычной работы с файлами** в VitroOS есть F2, Delete с подтверждением, Ctrl+L и Ctrl+Shift+N. Проверено, что после переключения режима у проводника сохраняются PID и идентификатор окна. Сравнения удобства с участием пользователей Mint пока нет.

## Скриншоты

Сняты в QEMU/KVM из ISO 3.2.1 при 1 ГиБ памяти и двух vCPU. Для Glass использовался XRender. [Рабочий стол Lite](docs/screenshots/desktop.png) · [Рабочий стол Glass](docs/screenshots/glass.png)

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

Для полной сборки на Linux x86-64 нужны Git, Docker Engine, curl, dpkg-deb, tar, xz и сеть. [Подробности и проверенный способ получения релизного ISO](docs/BUILD.md). Сборка запускает привилегированный контейнер. На первом запуске она загружает исходники и зависимости, компилирует ядро и две версии llama.cpp.

```bash
git clone https://github.com/Pressus1/vitro-os.git
cd vitro-os
./build.sh
```

Образ появится в `output/vitro-os-3.2.1-amd64.iso`. Скрипт создаёт и проверяет файл SHA-256 рядом с ним. Для повторной проверки выполните команду из корня проекта.

```bash
(cd output && sha256sum -c vitro-os-3.2.1-amd64.iso.sha256)
```

Чтобы ограничить число параллельных задач при компиляции ядра и движка, используйте `JOBS=2 ./build.sh`. Флаг `--clean` удаляет тома Docker `vitro-build32` и `vitro-k32`, включая закрытый ключ локального архива пакетов.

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
| [linux-vitro](scripts/kernel.sh) | Linux 6.1.194-vitro с MGLRU. THP отключены по умолчанию, в GRUB есть отдельный режим madvise. Включена [ZRAM со сжатием zstd](config/zram.conf) |
| [vitro-desktop](overlay/usr/local/bin/vitro-shell) | [Панель](apps/native/panel.cpp) на C++ / X11 и [меню](apps/native/menu.cpp) на GTK 3. Spatial Glass использует GTK 3, Python, Picom и [модуль событий X11 на C++](apps/native/glass.cpp). Постоянного опроса через внешние команды нет |
| [vitro-files](apps/vitro-files/src/main.rs) | Проводник на Rust с сеткой, списком, фильтром и предпросмотром |
| [vitro-store, vitro-update и vitro-drivers](apps/native/store.cpp) | Интерфейс на C++ для APT, обновлений и просмотра PCI-устройств. Рекомендации по прошивкам для части устройств AMD, Intel и Realtek |
| [vitro-ai](apps/native/ai.cpp) | llama.cpp на CPU с автоматическим выбором базовой сборки или AVX2 |
| [MCP-сервер](overlay/usr/local/bin/vitro-mcp-server) | JSON-RPC 2.0 и [восемь системных навыков](overlay/etc/vitro/skills/registry.json) |

[Скрипт упаковки](scripts/packages.sh) создаёт семь пакетов и подписывает локальный APT-архив в `/opt/vitro/packages`. Системные пакеты обновляются из репозиториев Debian. Для обновления собственных компонентов Vitro нужен новый архив. [Список пакетов выпуска](docs/benchmarks/packages-3.2.1.tsv).
