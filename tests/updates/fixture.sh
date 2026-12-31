#!/bin/bash
# Use tests/updates/run.sh. Never run this script on a workstation or a Live session.
set -euo pipefail
[[ -f /.dockerenv && ${VITRO_TEST_FIXTURE:-} == yes ]] || exit 77
export LC_ALL=C.UTF-8
tool=/usr/local/sbin/vitro-upgrade
install -Dm755 "/overlay$tool" "$tool"
cp /overlay/usr/lib/systemd/system/vitro-upgrade.* /usr/lib/systemd/system/
cp -a /overlay/etc/systemd/system/timers.target.wants /etc/systemd/system/
systemd-analyze verify /usr/lib/systemd/system/vitro-upgrade.{service,timer}
systemctl is-enabled vitro-upgrade.timer
export GNUPGHOME=/tmp/key
mkdir -m 700 "$GNUPGHOME"
gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Vitro isolated fixture' ed25519 sign 0
gpg --export > /usr/share/keyrings/vitro.gpg
mkdir -p /opt/vitro/packages /tmp/web/pool /tmp/web/dists/bookworm-security/main/binary-amd64 /home/vitro/.config
echo glass > /home/vitro/.config/vitro-desktop
cd /tmp
package() {
    local pkg=$1 dir=$2 version=$3
    mkdir -p stage/DEBIAN stage/etc stage/usr/share/test
    printf "Package: %s\nVersion: %s\nArchitecture: amd64\nMaintainer: Test <test@example.invalid>\nDescription: Vitro fixture\n" "$pkg" "$version" >stage/DEBIAN/control
    echo "$version" >"stage/usr/share/test/$pkg"
    echo "default-$version" >"stage/etc/$pkg"
    echo "/etc/$pkg" >stage/DEBIAN/conffiles
    if [[ $pkg == vitro-fixture && $version == 3 ]]; then
        printf '#!/bin/sh\nexit 1\n' >stage/DEBIAN/postinst
        chmod 755 stage/DEBIAN/postinst
    fi
    dpkg-deb --build stage "$dir/${pkg}_${version}_amd64.deb" >/dev/null
    rm -r stage
}
seal() {
    gpg --batch --yes --clearsign --output InRelease Release
}
localrepo=/opt/vitro/packages
for p in linux-vitro vitro-{desktop,drivers,files,store,update,ai}; do
    package "$p" "$localrepo" 1
done
(cd "$localrepo"; apt-ftparchive packages . >Packages; gzip -nc Packages >Packages.gz; apt-ftparchive -o APT::FTPArchive::Release::Origin=VitroOS release . >Release; seal)
package vitro-fixture . 1
dpkg -i ./vitro-fixture_1_amd64.deb
echo custom > /etc/vitro-fixture
assert_state() {
    test "$(cat /etc/vitro-fixture)" = custom
    test "$(cat /home/vitro/.config/vitro-desktop)" = glass
    test "$(cat /usr/share/test/vitro-fixture)" = "$1"
    test -z "$(dpkg --audit)"
}
publish() {
    local dist=dists/bookworm-security
    (cd web; apt-ftparchive packages pool >"$dist/main/binary-amd64/Packages"
        cd "$dist"
        apt-ftparchive -o APT::FTPArchive::Release::Origin=Debian \
            -o APT::FTPArchive::Release::Suite=bookworm-security \
            -o APT::FTPArchive::Release::Codename=bookworm-security \
            -o APT::FTPArchive::Release::Architectures=amd64 \
            -o APT::FTPArchive::Release::Components=main release . >Release
        seal)
}
expect() {
    local rc=$1 reason=$2 got=0
    shift 2
    "$@" >/tmp/out 2>&1 || got=$?
    if [[ $got != "$rc" ]]; then cat /tmp/out; echo "FAIL $reason, got $got"; exit 1; fi
    echo "PASS $reason ($got)"
}
expect 0 'offline verification' "$tool" verify
expect 0 'status without privileges' runuser -u nobody -- "$tool" status
expect 2 'unknown action' "$tool" invalid
expect 20 'parallel updater' flock /run/vitro-upgrade.lock "$tool" check
for file in InRelease Packages Packages.gz vitro-files_1_amd64.deb; do
    cp "$localrepo/$file" backup
    printf 'X' | dd of="$localrepo/$file" conv=notrunc status=none
    expect 21 "corrupt $file" "$tool" verify
    cp backup "$localrepo/$file"
done
assert_state 1
python3 /test/pressure.py
# Replace only the repository URI and test key in the disposable copy.
# The same apt-get, signature verification, version checks and dpkg run here.
sed -i 's|https://deb.debian.org/debian-security|http://127.0.0.1:8123|g;s|/usr/share/keyrings/debian-archive-keyring.gpg|/usr/share/keyrings/vitro.gpg|g' "$tool"
package vitro-fixture web/pool 2
publish
expect 22 'server unavailable' "$tool" auto
assert_state 1
python3 -m http.server 8123 --bind 127.0.0.1 -d web >server.log 2>&1 &
server=$!
trap 'kill "$server" || true' EXIT
python3 - <<'PYTHON'
import time
from urllib.request import urlopen
for attempt in range(50):
    try:
        with urlopen("http://127.0.0.1:8123/", timeout=1) as resp:
            assert resp.status == 200
        break
    except OSError:
        time.sleep(0.1)
else:
    raise SystemExit("Local test repository unavailable")
PYTHON
expect 0 'signed plan, check only' "$tool" check
assert_state 1
f=web/dists/bookworm-security/InRelease
mv "$f" signed
expect 22 'unsigned metadata refused' "$tool" auto
(cd web/dists/bookworm-security
 sed -i '1i Valid-Until: Sat, 01 Jan 2000 00:00:00 UTC' Release
 seal)
expect 22 'expired signed index refused' "$tool" auto
mv signed "$f"
assert_state 1
f=web/pool/vitro-fixture_2_amd64.deb
cp "$f" backup
printf 'X' | dd of="$f" conv=notrunc status=none
expect 24 'signed metadata, corrupt DEB' "$tool" auto
cp backup "$f"
assert_state 1
expect 0 'automatic install' "$tool" auto
assert_state 2
echo 'PASS preserves modified conffile and user settings'
expect 0 'repeated run' "$tool" auto
assert_state 2
mv "$f" /tmp/
cp vitro-fixture_1_amd64.deb web/pool/
publish
printf 'Package: vitro-fixture\nPin: version 1\nPin-Priority: 1001\n' >/etc/apt/preferences.d/test
expect 23 'pinned downgrade refused' "$tool" auto
assert_state 2
mkdir -p /var/lib/vitro-upgrade
touch /var/lib/vitro-upgrade/pending
expect 25 'interrupted upgrade guard' "$tool" auto
assert_state 2
rm /var/lib/vitro-upgrade/pending /etc/apt/preferences.d/test
package vitro-fixture web/pool 3
publish
expect 25 'failed dpkg postinst' "$tool" auto
grep -qx 'vitro-fixture=3' /var/lib/vitro-upgrade/pending
test -n "$(dpkg --audit)"
expect 25 'partial transaction blocks automatic retry' "$tool" auto
test "$(cat /etc/vitro-fixture)" = custom
test "$(cat /home/vitro/.config/vitro-desktop)" = glass
echo 'PASS installed'
