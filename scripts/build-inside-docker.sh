#!/bin/bash
# VitroOS 1.0 — Full Reproducible Debian Minimal Live ISO Builder (runs inside Docker)
set -euo pipefail

WORK="/work"
BUILD="/tmp/vitro-build"
CHROOT="$BUILD/chroot"
ISO_DIR="$BUILD/iso"
OUT_DIR="$WORK/output"
ISO_NAME="vitro-os-3.2.1-amd64.iso"

mkdir -p "$BUILD" "$CHROOT" "$ISO_DIR/live" "$ISO_DIR/boot/grub/fonts" "$OUT_DIR"

cleanup() {
    for m in dev/pts dev proc sys run; do
        umount -lf "$CHROOT/$m" 2>/dev/null || true
    done
}
trap cleanup EXIT

echo "============================================================"
echo "  [1/6] Bootstrapping Debian 12 (Bookworm) minbase rootfs..."
echo "============================================================"
if [ ! -f "$CHROOT/etc/debian_version" ]; then
    debootstrap --arch=amd64 --variant=minbase bookworm "$CHROOT" http://deb.debian.org/debian
fi

# Configure apt sources (main + non-free-firmware for real Wi-Fi/GPU hardware)
cat > "$CHROOT/etc/apt/sources.list" <<'EOF'
deb http://deb.debian.org/debian bookworm main contrib non-free-firmware
deb http://deb.debian.org/debian-security bookworm-security main contrib non-free-firmware
deb http://deb.debian.org/debian bookworm-updates main contrib non-free-firmware
EOF

# Bind virtual filesystems for chroot
for m in dev dev/pts proc sys run; do
    mkdir -p "$CHROOT/$m"
    mount --bind "/$m" "$CHROOT/$m"
done

echo "============================================================"
echo "  [2/6] Installing minimal kernel, Xorg, glass UI & apps..."
echo "============================================================"
cat > "$CHROOT/tmp/install-packages.sh" <<'CHROOT_EOF'
#!/bin/bash
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
export LC_ALL=C

apt-get update

# Core boot + live + systemd + locales + sudo + zram
apt-get install -y --no-install-recommends \
    xdg-utils libfuse2 libgomp1 linux-image-amd64 \
    live-boot \
    systemd-sysv \
    dbus-x11 \
    locales \
    sudo \
    ca-certificates \
    zram-tools \
    kbd \
    console-setup \
    keyboard-configuration \
    bash-completion \
    htop \
    curl \
    nano \
    parted \
    dosfstools \
    e2fsprogs \
    rsync \
    grub-efi-amd64-bin \
    grub-pc-bin \
    grub2-common \
    efibootmgr

# Minimal Xorg + Mesa OpenGL (supports Intel/AMD/VirtIO/llvmpipe for picom dual_kawase blur)
apt-get install -y --no-install-recommends \
    xserver-xorg-core \
    xserver-xorg-input-libinput \
    xserver-xorg-video-fbdev \
    xserver-xorg-video-vesa \
    xserver-xorg-video-intel \
    xserver-xorg-video-amdgpu \
    xserver-xorg-video-nouveau \
    xserver-xorg-video-qxl \
    xserver-xorg-video-vmware \
    libgl1-mesa-dri \
    libglx-mesa0 \
    mesa-utils \
    xinit \
    x11-xserver-utils \
    x11-utils \
    x11-apps \
    xdotool \
    xclip \
    xcape

# Glass Desktop Environment (Openbox + Picom + Polybar + Tint2 + Rofi + Dunst)
apt-get install -y --no-install-recommends \
    openbox \
    obconf \
    picom \
    polybar \
    tint2 \
    rofi \
    dunst \
    libnotify-bin \
    feh \
    scrot \
    i3lock \
    arandr \
    policykit-1-gnome

# Networking & Audio (lightweight PipeWire + NetworkManager)
apt-get install -y --no-install-recommends \
    network-manager \
    network-manager-gnome \
    wireless-tools \
    wpasupplicant \
    pipewire \
    pipewire-audio \
    pipewire-pulse \
    wireplumber \
    alsa-utils \
    pulseaudio-utils \
    pavucontrol

# Intuitive Minimalist Apps + Browser + Russian Localization
apt-get install -y --no-install-recommends \
    pcmanfm \
    xfce4-terminal \
    mousepad \
    gpicview \
    xarchiver \
    unzip \
    firefox-esr \
    firefox-esr-l10n-ru \
    librsvg2-common \
    shared-mime-info \
    python3 \
    python3-gi \
    python3-gi-cairo \
    gir1.2-gtk-3.0 \
    gir1.2-gdkpixbuf-2.0 \
    adwaita-icon-theme \
    gnome-themes-extra \
    papirus-icon-theme \
    fonts-inter \
    fonts-noto-core \
    fonts-jetbrains-mono \
    fonts-font-awesome \
    fonts-dejavu-core

# Generate Russian + English UTF-8 locales
sed -i 's/^# *ru_RU.UTF-8/ru_RU.UTF-8/' /etc/locale.gen
sed -i 's/^# *en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen
locale-gen
update-locale LANG=ru_RU.UTF-8

# Disable heavy/unneeded background timers & services to keep RAM minimal
systemctl disable apt-daily.timer apt-daily-upgrade.timer 2>/dev/null || true
systemctl mask systemd-rfkill.socket 2>/dev/null || true
systemctl enable NetworkManager zramswap 2>/dev/null || true

# Clean apt caches inside chroot to keep ISO compact
apt-get autoremove -y
apt-get clean
rm -rf /var/lib/apt/lists/* /tmp/install-packages.sh
CHROOT_EOF

if [ ! -f "$BUILD/.packages-installed" ]; then
    chmod +x "$CHROOT/tmp/install-packages.sh"
    chroot "$CHROOT" /tmp/install-packages.sh
    touch "$BUILD/.packages-installed"
else
    echo "  (Cached packages detected — ensuring polish packages xfce4-terminal & librsvg2-common...)"
    rm -f "$CHROOT/tmp/install-packages.sh"
    if [ ! -f "$CHROOT/usr/bin/xfce4-terminal" ] || ! chroot "$CHROOT" python3 -c "import cairo, gi" 2>/dev/null; then
        chroot "$CHROOT" bash -c 'export DEBIAN_FRONTEND=noninteractive; apt-get update -qq && apt-get install -y --no-install-recommends xfce4-terminal librsvg2-common shared-mime-info python3-gi-cairo && update-mime-database /usr/share/mime && apt-get clean && rm -rf /var/lib/apt/lists/*'
    fi
fi

echo "============================================================"
echo "  [3/6] Applying VitroOS glass overlay, themes & tuning..."
echo "============================================================"
rm -rf "$CHROOT/usr/share/backgrounds/vitro" "$CHROOT/usr/share/applications/vitro-settings.desktop" "$CHROOT/usr/share/applications/vitro-welcome.desktop" "$CHROOT/usr/share/applications/vitro-launcher.desktop"
rsync -a --chown=0:0 "$WORK/overlay/" "$CHROOT/"

# Keep the PipeWire sockets enabled. Start the audio services on first connection.
for service in pipewire pipewire-pulse; do
    if [ -L "$CHROOT/etc/systemd/user/sockets.target.wants/$service.socket" ] &&
       [ -L "$CHROOT/etc/systemd/user/default.target.wants/$service.service" ]; then
        unlink "$CHROOT/etc/systemd/user/default.target.wants/$service.service"
    fi
done
# Make all scripts executable
chmod +x "$CHROOT"/usr/local/bin/vitro-*
chmod +x "$CHROOT"/etc/skel/.xinitrc "$CHROOT"/etc/skel/.config/openbox/autostart

# Apply low-RAM kernel/zram/journald/Firefox tuning
cp "$WORK/config/sysctl-vitro.conf" "$CHROOT/etc/sysctl.d/99-vitro.conf"
cp "$WORK/config/zram.conf" "$CHROOT/etc/default/zramswap"
mkdir -p "$CHROOT/etc/systemd/journald.conf.d"
cp "$WORK/config/journald-vitro.conf" "$CHROOT/etc/systemd/journald.conf.d/vitro.conf"
mkdir -p "$CHROOT/etc/firefox-esr"
cp "$WORK/config/firefox-user.js" "$CHROOT/etc/firefox-esr/vitro-prefs.js"

# Hide background daemon/helper desktop entries so Rofi glass launcher stays clean & intuitive
for hidden in picom.desktop tint2.desktop tint2conf.desktop compton.desktop; do
    if [ -f "$CHROOT/usr/share/applications/$hidden" ]; then
        grep -q '^NoDisplay=' "$CHROOT/usr/share/applications/$hidden" \
            && sed -i 's/^NoDisplay=.*/NoDisplay=true/' "$CHROOT/usr/share/applications/$hidden" \
            || echo "NoDisplay=true" >> "$CHROOT/usr/share/applications/$hidden"
    fi
done

# Update gdk-pixbuf loader cache so SVG Papirus icons render crisply in Rofi & GTK
chroot "$CHROOT" /usr/lib/x86_64-linux-gnu/gdk-pixbuf-2.0/gdk-pixbuf-query-loaders --update-cache 2>/dev/null || true

# Fix tint2rc mousepad desktop file path if different in Debian Bookworm
if [ ! -f "$CHROOT/usr/share/applications/org.xfce.mousepad.desktop" ] && [ -f "$CHROOT/usr/share/applications/mousepad.desktop" ]; then
    sed -i 's/org.xfce.mousepad.desktop/mousepad.desktop/g' "$CHROOT/etc/skel/.config/tint2/tint2rc"
fi

# Configure hosts, user 'vitro', sudo, and fast tty1 autologin (zero Display Manager RAM overhead!)
cat > "$CHROOT/etc/hosts" <<'EOF'
127.0.0.1 localhost
127.0.1.1 vitro-os
::1       localhost ip6-localhost ip6-loopback
EOF

mkdir -p "$CHROOT/etc/systemd/system/getty@tty1.service.d"
cat > "$CHROOT/etc/systemd/system/getty@tty1.service.d/autologin.conf" <<'EOF'
[Service]
ExecStart=
ExecStart=-/sbin/agetty --autologin vitro --noclear %I $TERM
EOF

# Create live user 'vitro' (password: vitro) and root (password: vitro)
chroot "$CHROOT" bash -c '
set -euo pipefail
if ! id -u vitro >/dev/null 2>&1; then
    useradd -m -s /bin/bash vitro
fi
for grp in sudo audio video netdev plugdev render; do
    if getent group "$grp" >/dev/null 2>&1; then
        usermod -aG "$grp" vitro
    fi
done
echo "vitro:vitro" | chpasswd
echo "root:vitro" | chpasswd
cp -a /etc/skel/. /home/vitro/
mkdir -p /home/vitro/Документы /home/vitro/Загрузки /home/vitro/Изображения/Скриншоты
chown -R vitro:vitro /home/vitro
echo "vitro ALL=(ALL) NOPASSWD: ALL" > /etc/sudoers.d/vitro
chmod 0440 /etc/sudoers.d/vitro
'

# Rebuild initramfs so live-boot + squashfs + overlay are ready
"$WORK/scripts/packages.sh"

# Verify desktop launcher files referenced by tint2rc exist
echo "Verifying Tint2 dock .desktop entries:"
grep '^launcher_item_app' "$CHROOT/etc/skel/.config/tint2/tint2rc" | awk -F= '{print $2}' | tr -d ' ' | while read -r f; do
    if [ -f "$CHROOT$f" ]; then
        echo "  [OK] $f"
    else
        echo "  [WARN] Missing $f — available matches:"
        ls "$CHROOT/usr/share/applications/" | grep -i "$(basename "$f" .desktop | cut -d. -f1)" || true
    fi
done

echo "============================================================"
echo "  [4/6] Extracting kernel & initrd, unmounting chroot..."
echo "============================================================"
KREL=$(cat /k/linux-source-6.1/include/config/kernel.release)
cp "$CHROOT/boot/vmlinuz-$KREL" "$ISO_DIR/live/vmlinuz"
cp "$CHROOT/boot/initrd.img-$KREL" "$ISO_DIR/live/initrd"
fallback=$(ls "$CHROOT"/boot/vmlinuz-*-amd64 | sort -V | tail -n1)
cp "$fallback" "$ISO_DIR/live/debian"
cp "$CHROOT/boot/initrd.img-${fallback##*/vmlinuz-}" "$ISO_DIR/live/debian-initrd"
# NetworkManager populates resolv.conf at boot. Never ship the build host DNS.
: > "$CHROOT/etc/resolv.conf"
: > "$CHROOT/etc/machine-id"
# Unmount before squashfs
cleanup
trap - EXIT

# Clean logs/temp inside chroot
rm -rf "$CHROOT/tmp/"* "$CHROOT/var/tmp/"* "$CHROOT/var/log/"*.log

echo "============================================================"
echo "  [5/6] Compressing rootfs into zstd SquashFS..."
echo "============================================================"
mksquashfs "$CHROOT" "$ISO_DIR/live/filesystem.squashfs" \
    -comp zstd -Xcompression-level 9 -b 256K -noappend -processors "$(nproc)"

echo "============================================================"
echo "  [6/6] Building Hybrid BIOS + UEFI Bootable ISO..."
echo "============================================================"
cp "$WORK/config/grub.cfg" "$ISO_DIR/boot/grub/grub.cfg"
if [ -f /usr/share/grub/unicode.pf2 ]; then
    cp /usr/share/grub/unicode.pf2 "$ISO_DIR/boot/grub/fonts/unicode.pf2"
fi

grub-mkrescue -o "$OUT_DIR/$ISO_NAME" "$ISO_DIR" \
    -- -volid "VITRO_OS_3_2_1"

ls -lh "$OUT_DIR/$ISO_NAME"
(cd "$OUT_DIR" && sha256sum "$ISO_NAME" > "$ISO_NAME.sha256")
echo "✓ DONE: $OUT_DIR/$ISO_NAME"
