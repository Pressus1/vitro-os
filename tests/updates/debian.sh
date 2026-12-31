#!/bin/bash
# Optional real HTTPS test in a disposable container. Pass the extracted
# Full-Source ZIP directory containing sources/debian/binary and sources/vitro.
set -euo pipefail
src=$(realpath "${1:?Full-Source directory required}")/sources
test -d "$src/debian/binary" && test -f "$src/vitro/vitro.gpg"
cd "$(dirname "$0")/../.."
docker run --rm --entrypoint /bin/bash \
    -v "$PWD/overlay:/overlay:ro" -v "$src/debian/binary:/packages:ro" \
    -v "$src/vitro:/opt/vitro/packages:ro" "${2:-vitro32-remaster}" -ec '
export DEBIAN_FRONTEND=noninteractive
tool=/usr/local/sbin/vitro-upgrade
install -Dm755 "/overlay$tool" "$tool"
cp /overlay/usr/lib/systemd/system/vitro-upgrade.* /usr/lib/systemd/system/
cp -a /overlay/etc/systemd/system/timers.target.wants /etc/systemd/system/
cp /opt/vitro/packages/vitro.gpg /usr/share/keyrings/vitro.gpg
time "$tool" verify
dpkg -i /packages/ca-certificates_*.deb /packages/debian-archive-keyring_*.deb /packages/openssl_*.deb /packages/libssl3_*.deb
time "$tool" check
time "$tool" auto
test -z "$(dpkg --audit)"
test ! -f /var/lib/vitro-upgrade/pending
"$tool" status
'
