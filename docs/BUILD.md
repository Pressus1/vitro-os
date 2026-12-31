# VitroOS 3.3 для x86-64

## Что проверено

Релизный ISO получен из проверенного Live 3.1 командой ремастеринга ниже. Базовые пакеты Debian, ядра, initramfs и два исполняемых файла llama.cpp сохранены. Проводник пересобран в Debian 12 из Rust-исходников. Шесть пакетов пользовательского пространства имеют версию 3.3.0-1. Пакет linux-vitro остался 6.1.194+3.1.0-1. Встроенный APT-архив подписан локальным ключом проекта. Его публичный отпечаток равен `892A010246FA19CEE5C662060CBDC9D47CF88C46`.

Контрольная сумма образа 3.3 равна `3ada86f7be9f0b14abc43dc66fd0dc99784a920567286e83263309dff533561a`. Это отдельная проверка от подписи индекса пакетов внутри Live. Для проверки в госте выполните

```bash
cd /opt/vitro/packages
gpgv --keyring /usr/share/keyrings/vitro.gpg InRelease
apt-cache policy vitro-desktop
dpkg --audit
```

## Полный ZIP

В [релизе](https://github.com/Pressus1/vitro-os/releases/tag/v3.3) файл разделён на части. Скачайте все восемь частей .001–.008 в пустой каталог вместе с SHA256SUMS. Сначала проверьте части, затем соедините их в порядке номеров и проверьте итоговый файл.

```bash
grep -E 'zip\.[0-9]+$' SHA256SUMS | sha256sum -c -
cat VitroOS-3.3-Full-Source.zip.[0-9][0-9][0-9] > VitroOS-3.3-Full-Source.zip
grep 'Full-Source.zip$' SHA256SUMS | sha256sum -c -
unzip -q VitroOS-3.3-Full-Source.zip
cd VitroOS-3.3
sha256sum -c SHA256SUMS
```

- REVISION указывает коммит в main. Внутренний SHA256SUMS охватывает все файлы кроме самого списка.
- В sources/linux лежат исходный архив 6.1.194, пакет с этим архивом и две конфигурации. Оба ядра используют Linux 6.1.194. Готовое резервное ядро 6.1.0-58-amd64 находится в sources/debian/binary, собранное 6.1.194-vitro — в sources/vitro.
- sources/llama.cpp хранит CPU-движок b5401. sources/rust содержит 73 зависимости Cargo.lock. Модели GGUF, ключи подписи и кэши не поставляются. Словари для тестов токенизации в llama.cpp не являются моделями чата.
- sources/packages.tsv перечисляет 585 установленных пакетов с версиями. Для 578 внешних пакетов приложены DEB и соответствующие исходники Debian. В sources/debian/source хранится 387 файлов .dsc и их исходные архивы, включая Linux. Для распаковки конкретного пакета используйте `dpkg-source -x имя.dsc`. Шесть приложений и собственное ядро упакованы в sources/vitro.
- Внешние зависимости сборочной машины, образы Docker и полные цепочки сборки всех сторонних пакетов не входят. ZIP сам по себе не даёт полностью автономную сборку Debian. Лицензии сторонних компонентов сохранены в их исходниках и пакетах.

## Пересборка Files

В Debian 12 понадобятся совместимая версия Rust 1.x, Cargo, pkg-config и libgtk-3-dev. В полном архиве Cargo использует локальный каталог. В обычном Git-клоне при первом запуске уберите `--offline`.

```bash
cd apps/vitro-files
cargo build --offline --locked --release
install -m755 target/release/vitro-files vitro-files-bin
install -m755 target/release/vitro-files ../../overlay/usr/local/bin/vitro-files
cd ../..
```

## Полная сборка с ядром

На Linux amd64 нужны Docker Engine, Git, curl, dpkg-deb, tar, xz, сеть и свободное место для исходников, объектных файлов и корня Live. Выполняйте только для доверенного дерева. Последний контейнер запускается с привилегиями.

```bash
JOBS=2 ./build.sh
(cd output && sha256sum -c vitro-os-3.3-amd64.iso.sha256)
```

Скрипт проверяет SHA-256 исходников ядра из Debian Snapshot и загружает фиксированную ревизию llama.cpp. При наличии локальных исходников в полном ZIP скрипт использует их. Для ядра берётся config/config-6.1.194-vitro. Внешний Debian rootfs формирует debootstrap из текущих репозиториев Bookworm. Флаг `--clean` удаляет тома vitro-build32 и vitro-k32, включая прежний локальный ключ подписи. Новый ключ, даты, версии Debian и состояние кэша могут изменить байты образа. Полная компиляция всего дерева с нуля в этом цикле не проводилась.

## Ремастеринг из 3.1

Запускайте из корня проекта в чистой копии. Нужен прежний ISO 3.1 с хешем, указанным в scripts/remaster.sh. Используется отдельный том, чтобы приватный ключ не попадал в репозиторий. При повторе берите новый том и переместите старый ISO из output.

```bash
docker build -t vitro32-remaster - < scripts/Dockerfile.remaster
volume=$(docker volume create)
mkdir -p output
docker run --network none --rm \
  -v "$PWD/vitro-os-3.1-amd64.iso:/base.iso:ro" \
  -v "$PWD:/work" -v "$volume:/tmp/vitro-build" vitro32-remaster
(cd output && sha256sum -c vitro-os-3.3-amd64.iso.sha256)
```

Docker собирает приложения и пакеты, обновляет локальный индекс, создаёт SquashFS и заново формирует гибридный образ через grub-mkrescue. Не публикуйте содержимое тома со служебным каталогом signing.
