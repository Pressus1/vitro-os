#!/bin/bash
# VitroOS 3.2.1 — Интерактивный запуск в QEMU (KVM + UEFI/BIOS + плавная мышь)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ISO="$SCRIPT_DIR/output/vitro-os-3.2.1-amd64.iso"
MODE="${1:-uefi}"
RAM="${2:-2048}"

if [ ! -f "$ISO" ]; then
    echo "ISO не найден: $ISO — сначала запустите ./build.sh"
    exit 1
fi

KVM_ARGS=""
if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
    KVM_ARGS="-enable-kvm -cpu host"
fi

EFI_ARGS=""
if [ "$MODE" = "uefi" ] && [ -f /usr/share/OVMF/OVMF_CODE_4M.fd ]; then
    EFI_ARGS="-drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd"
fi

echo "Запуск VitroOS 3.2.1 ($MODE, ${RAM} МБ ОЗУ)..."
echo "Подсказка: если мышь/клавиатура захватились окном, освободить их — Ctrl+Alt+G"
exec qemu-system-x86_64 \
    $KVM_ARGS \
    $EFI_ARGS \
    -m "$RAM" \
    -smp 2 \
    -vga virtio \
    -display gtk,gl=off,zoom-to-fit=on \
    -device qemu-xhci \
    -device usb-tablet \
    -cdrom "$ISO" \
    -boot d \
    -netdev user,id=net0 \
    -device virtio-net-pci,netdev=net0 \
    -audiodev none,id=snd0
