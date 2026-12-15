#!/bin/sh
# Run as the desktop user. The delay lets you close the terminal first.
set -eu
export LC_ALL=C
sleep "${DELAY:-10}"
echo "uptime_s,total_kib,available_kib,anon_kib,shmem_kib,swap_used_kib,processes,cpu_total_ticks,cpu_busy_ticks"
for i in 1 2 3 4 5; do
    awk '
        FILENAME=="/proc/uptime" { uptime=$1 }
        $1=="MemTotal:" { total=$2 }
        $1=="MemAvailable:" { available=$2 }
        $1=="AnonPages:" { anon=$2 }
        $1=="Shmem:" { shmem=$2 }
        $1=="SwapTotal:" { swap=$2 }
        $1=="SwapFree:" { swap-=$2 }
        $1=="cpu" { for(j=2;j<=9;j++) ticks+=$j; busy=ticks-$5-$6 }
        $1=="processes" { processes=$2 }
        END { OFS=","; print uptime,total,available,anon,shmem,swap,processes,ticks,busy }
    ' /proc/uptime /proc/meminfo /proc/stat
    if [ "$i" != 5 ]; then sleep 5; fi
done
