#!/bin/bash
# Run in a disposable Debian 12 builder with an isolated /tmp/vitro-build.
# Inputs: /base.iso (VitroOS 3.1), /work (checkout), output in /work/output.
set -euo pipefail
cd /work
echo '3aee548c2860c926b15ab6b071557842fb38188feab9bebd98dc4538ffebc85d  /base.iso' | sha256sum -c -
dir=/tmp/vitro-build
root=$dir/chroot
mkdir -p "$dir" output
if [[ ! -e "$dir/.extracted" ]]; then
    test ! -e "$root"
    xorriso -osirrox on -indev /base.iso -extract /live/filesystem.squashfs "$dir/base.sq"
    unsquashfs -processors 3 -d "$root" "$dir/base.sq"
    cp "$root"/opt/vitro/packages/linux-vitro_*.deb "$dir/"
    unlink "$dir/base.sq"
    touch "$dir/.extracted"
fi
mkdir -p "$dir/engine/llama"
cp "$root"/usr/lib/vitro/llama-* "$dir/engine/"
cp "$root/usr/share/doc/vitro-ai/copyright" "$dir/engine/llama/LICENSE"
rsync -a --chown=0:0 overlay/ "$root/"
rsync -a --chown=1000:1000 overlay/etc/skel/ "$root/home/vitro/"
VITRO_KEEP_KERNEL=1 VITRO_ENGINE_DIR="$dir/engine" scripts/packages.sh
chroot "$root" dpkg-query -W -f='${binary:Package}\t${Version}\t${source:Package}\t${source:Version}\n' > output/packages.tsv
rm -f "$root"/var/log/*.log
mksquashfs "$root" "$dir/live.sq" -comp zstd -Xcompression-level 9 -b 128K -noappend -processors 3 -no-progress
out=output/vitro-os-3.3-amd64.iso
if [[ -e "$out" ]]; then echo "Move $out aside first" >&2; exit 1; fi
mkdir -p "$dir/iso/live" "$dir/iso/boot/grub/fonts"
for file in vmlinuz initrd debian debian-initrd; do
    xorriso -osirrox on -indev /base.iso -extract "/live/$file" "$dir/iso/live/$file"
done
cp config/grub.cfg "$dir/iso/boot/grub/grub.cfg"
cp /usr/share/grub/unicode.pf2 "$dir/iso/boot/grub/fonts/"
ln -f "$dir/live.sq" "$dir/iso/live/filesystem.squashfs"
grub-mkrescue -o "$out" "$dir/iso" -- -volid VITRO_OS_3_3
(cd output && sha256sum "${out##*/}" > "${out##*/}.sha256")
