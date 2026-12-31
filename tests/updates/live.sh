#!/bin/bash
# Run as root only inside a disposable VitroOS Live guest.
set -euo pipefail
export LC_ALL=C.UTF-8
test "$EUID" = 0 && grep -qw 'boot=live' /proc/cmdline || exit 77
tool=/usr/local/sbin/vitro-upgrade
systemctl is-enabled vitro-upgrade.timer
for unit in vitro-upgrade.timer vitro-upgrade.service apt-daily.timer apt-daily-upgrade.timer; do
    test "$(systemctl show "$unit" -p ActiveState --value)" = inactive
done
dpkg-query -L vitro-update | grep -Fx "$tool"
sudo -u vitro "$tool" status | grep 'Live'
sudo -u vitro "$tool" verify
"$tool" check
"$tool" auto
if "$tool" apply; then exit 1; else test "$?" = 10; fi
sudo -u vitro /usr/bin/vitro-update
if sudo -u vitro /usr/bin/vitro-update --apply; then exit 1; else test "$?" = 10; fi
test ! -e /var/lib/vitro-upgrade/last
test ! -e /var/lib/vitro-upgrade/pending
echo "PASS live"
