#!/bin/sh
exec >/dev/ttyS0 2>&1
export LC_ALL=C
uname -r
cat /sys/kernel/mm/transparent_hugepage/enabled
xrandr -s 1920x1080 || exit 1
xrandr --current | grep ' connected'
path=$(mktemp /tmp/vitro-bench.XXXXXX) || exit 2
dd if=/dev/vda of="$path" bs=4096 skip=1 status=none || exit 2
chmod 700 "$path"
echo READY
(
trap '' HUP
sleep "$(awk '{print ($1 < 54 ? 55-$1 : 7)}' /proc/uptime)"
"$path"
echo RESULT=$?
rm -f "$path"
) </dev/null &
exit
