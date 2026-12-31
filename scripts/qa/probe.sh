#!/bin/sh
exec >/dev/ttyS0 2>&1
echo READY
cat /proc/uptime
uname -r
if grep -qw transparent_hugepage=always /proc/cmdline && ! grep -Fq "[always]" /sys/kernel/mm/transparent_hugepage/enabled; then
    echo "THP override after boot"
    echo always >/sys/kernel/mm/transparent_hugepage/enabled
fi
cat /sys/kernel/mm/transparent_hugepage/enabled
xrandr --current | grep ' connected'
xrandr -s 1920x1080
xrandr --current | grep ' connected'
(
trap '' HUP
export LC_ALL=C
sleep 10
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
echo DONE
stty raw -echo </dev/ttyS0
while IFS= read -r line; do
 echo "$line" | base64 -d | bash
 echo ENDCMD
done </dev/ttyS0
) </dev/null &
exit
