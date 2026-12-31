#!/bin/bash
# Disposable QEMU guests only. This probe reads a 32 MiB interval on the Live DVD.
set -euo pipefail
export LC_ALL=C
grep -qw boot=live /proc/cmdline
test "$(cat /sys/block/sr0/ro)" = 1
snapshot(){
    printf '%s ' "$1"
    awk '$1=="pgpgin"||$1=="pgmajfault"||$1=="pswpin"||$1=="oom_kill"{printf "%s=%d ",$1,$2}' /proc/vmstat
    awk '{printf "sectors=%s ",$3}' /sys/block/sr0/stat
    awk '$1=="cpu"{s=0; for(i=2;i<=9;i++)s+=$i;print "total="s,"busy="s-$5-$6}' /proc/stat
}
snapshot idle
sleep 3
snapshot start
dd if=/dev/sr0 of=/dev/null iflag=direct bs=128K count=256 skip=400 status=none
snapshot read
timeout 2 sha256sum /dev/zero >/dev/null || test "$?" -eq 124
snapshot cpu
