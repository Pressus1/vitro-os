#!/bin/bash
# Called inside the builder after the Debian base is installed.
set -euo pipefail
cd /work
root=/tmp/vitro-build/chroot
stage=/tmp/vitro-build/stage
repo=$root/opt/vitro/packages
export GNUPGHOME=/tmp/vitro-build/signing
mkdir -p "$repo" "$GNUPGHOME" "$root/usr/share/keyrings" "$root/etc/apt/sources.list.d"
chmod 700 "$GNUPGHOME"
rm -f "$repo"/*.deb "$repo"/{Packages,Packages.gz,Release,InRelease}
version=${VITRO_VERSION:-3.3.0-1}
begin() {
    rm -rf "$stage"
    mkdir -p "$stage"/{DEBIAN,usr/bin,usr/share/applications}
}
finish() {
    cat >"$stage/DEBIAN/control" <<META
Package: $1
Architecture: amd64
Version: ${3:-$version}
Maintainer: VitroOS <build@vitro.invalid>
Section: utils
Priority: optional
Depends: $2
Description: VitroOS $1
META
    if [[ -d "$stage/etc" ]]; then
        (cd "$stage" && find etc -type f -printf '/%p\n' > DEBIAN/conffiles)
    fi
    dpkg-deb --root-owner-group -Zzstd -z5 --build "$stage" "$repo/"
}
desktop() {
    cat >"$stage/usr/share/applications/$1.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=$2
Exec=$3
Icon=$4
Categories=System;
DESK
}
flags=(-std=c++17 -Os -Wall -Wextra -s -Wl,-z,relro,-z,now)
begin
g++ "${flags[@]}" apps/native/store.cpp $(pkg-config --cflags --libs gtk+-3.0) -o "$stage/usr/bin/vitro-store"
mkdir -p "$stage/usr/local/bin"
ln -s /usr/bin/vitro-store "$stage/usr/local/bin/xdg-open"
desktop vitro-store "Программы Vitro" vitro-store system-software-install
desktop vitro-open "Установщик Vitro" "vitro-store open %f" system-software-install
printf "%s\n" "NoDisplay=true" "MimeType=application/vnd.debian.binary-package;application/x-deb;application/vnd.appimage;application/x-iso9660-appimage;" >> "$stage/usr/share/applications/vitro-open.desktop"
finish vitro-store "libgtk-3-0, libstdc++6, xfce4-terminal, apt, sudo, curl, ca-certificates, tar, gzip"
for app in update drivers; do
    begin
    ln -s vitro-store "$stage/usr/bin/vitro-$app"
    if [[ $app = update ]]; then label=Обновления; else label=Драйверы; fi
    desktop "vitro-$app" "$label Vitro" "xfce4-terminal --hold -x vitro-$app" preferences-system
    if [[ $app = update ]]; then
        for f in usr/local/sbin/vitro-upgrade usr/lib/systemd/system/vitro-upgrade.{service,timer}; do
            install -D -m "$(stat -c '%a' "overlay/$f")" "overlay/$f" "$stage/$f"
        done
        finish vitro-update "vitro-store (= $version), python3, gpgv, debian-archive-keyring"
    else
        finish vitro-drivers "vitro-store (= $version)"
    fi
done
begin
g++ "${flags[@]}" apps/native/ai.cpp -o "$stage/usr/bin/vitro-ai"
for cpu in portable avx2; do
    install -Dm755 "${VITRO_ENGINE_DIR:-build}/llama-$cpu" "$stage/usr/lib/vitro/llama-$cpu"
done
install -Dm644 "${VITRO_ENGINE_DIR:-build}/llama/LICENSE" "$stage/usr/share/doc/vitro-ai/copyright"
desktop vitro-ai "Локальный ИИ" "vitro-store model" system-run
finish vitro-ai "libstdc++6, libgomp1, xfce4-terminal"
begin
install -Dm755 overlay/usr/local/bin/vitro-files "$stage/usr/local/bin/vitro-files"
cp overlay/usr/share/applications/vitro-files.desktop "$stage/usr/share/applications/"
finish vitro-files "libgtk-3-0"
if [[ ${VITRO_KEEP_KERNEL:-0} == 1 ]]; then
    cp /tmp/vitro-build/linux-vitro_*.deb "$repo/"
else
begin
krel=$(cat /k/linux-source-6.1/include/config/kernel.release)
[[ "$krel" == *-vitro ]]
cp -a /k/export/lib/. "$stage/usr/lib/"
mkdir -p "$stage/boot"
cp /k/linux-source-6.1/arch/x86/boot/bzImage "$stage/boot/vmlinuz-$krel"
cp /k/linux-source-6.1/.config "$stage/boot/config-$krel"
cp /k/linux-source-6.1/System.map "$stage/boot/System.map-$krel"
cat > "$stage/DEBIAN/postinst" <<HOOK
#!/bin/sh
set -e
depmod "$krel"
if [ -e "/boot/initrd.img-$krel" ]; then mode=-u; else mode=-c; fi
update-initramfs "\$mode" -k "$krel"
if [ -e /boot/grub/grub.cfg ]; then update-grub; fi
HOOK
chmod 755 "$stage/DEBIAN/postinst"
finish linux-vitro "initramfs-tools, kmod" "${krel%-vitro}+$version"
fi
begin
mkdir -p "$stage/usr/local/bin" "$stage/usr/share" "$stage/etc"
g++ "${flags[@]}" apps/native/panel.cpp $(pkg-config --cflags --libs cairo-xlib glib-2.0) -o "$stage/usr/bin/vitro-panel"
mkdir -p "$stage/usr/lib/vitro"
g++ "${flags[@]}" -fPIC -shared -Wl,-z,defs apps/native/glass.cpp $(pkg-config --cflags --libs gdk-x11-3.0 x11) -o "$stage/usr/lib/vitro/glass.so"
g++ "${flags[@]}" apps/native/menu.cpp $(pkg-config --cflags --libs gtk+-3.0) -o "$stage/usr/bin/vitro-menu"
for file in overlay/usr/local/bin/vitro-*; do
    if [[ ${file##*/} != vitro-files ]]; then install -m755 "$file" "$stage/usr/local/bin/"; fi
done
cp -a overlay/usr/share/{themes,backgrounds} "$stage/usr/share/"
cp overlay/usr/share/applications/vitro-{studio,wifi}.desktop "$stage/usr/share/applications/"
cp -a overlay/etc/vitro "$stage/etc/"
finish vitro-desktop "linux-vitro, vitro-ai (= $version), vitro-store (= $version), vitro-files (= $version), vitro-update (= $version), vitro-drivers (= $version), openbox, picom, python3-gi-cairo, zram-tools"
if ! gpg --batch --list-secret-keys --with-colons | grep -q '^sec:'; then
    gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Vitro Local Archive' ed25519 sign 0
fi
gpg --export > "$root/usr/share/keyrings/vitro.gpg"
(
    cd "$repo"
    apt-ftparchive packages . > Packages
    gzip -9nc Packages > Packages.gz
    apt-ftparchive -o APT::FTPArchive::Release::Origin=VitroOS release . > Release
    gpg --batch --clearsign --output InRelease Release
    gpgv --keyring "$root/usr/share/keyrings/vitro.gpg" InRelease
)
echo 'deb [signed-by=/usr/share/keyrings/vitro.gpg] file:/opt/vitro/packages ./' > "$root/etc/apt/sources.list.d/vitro.list"
chroot "$root" apt-get -o Dir::Etc::sourcelist=sources.list.d/vitro.list -o Dir::Etc::sourceparts=- update
if [[ ${VITRO_KEEP_KERNEL:-0} == 1 ]]; then
    chroot "$root" bash -ec 'dpkg -i /opt/vitro/packages/vitro-*.deb'
else
    chroot "$root" bash -ec 'dpkg -i /opt/vitro/packages/*.deb'
fi
ln -sfn ../../../../usr/lib/systemd/system/vitro-upgrade.timer "$root/etc/systemd/system/timers.target.wants/vitro-upgrade.timer"
chroot "$root" dpkg --audit
for pkg in linux-vitro vitro-{desktop,drivers,files,store,update,ai}; do
    chroot "$root" dpkg -s "$pkg" | grep '^Status: install ok installed$'
done
cp docs/AI.md "$root/usr/share/doc/vitro-ai/"
if [[ -r "$root/proc/meminfo" ]]; then chroot "$root" vitro-ai --status; fi
chroot "$root" apt-get clean
