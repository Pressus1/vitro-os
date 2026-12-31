#!/bin/sh
# Deterministic failure and radio cases without Wi-Fi hardware or credentials.
set -eu
wifi=$(realpath "$(dirname "$0")/../../overlay/usr/local/bin/vitro-wifi")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export PATH="$tmp:$PATH" HOME="$tmp" LC_ALL=C LOG="$tmp/args"
cat > "$tmp/nmcli" <<'NM'
#!/bin/sh
echo "$*" >>"$LOG"
case "$*" in
    *"device status") printf '%s\n' "$DEVICES" ;;
    *"device show") printf '%s\n' "$DETAILS" ;;
    *"radio wifi") echo disabled ;;
    *) exit 1 ;;
esac
NM
cat > "$tmp/rofi" <<'ROFI'
#!/bin/sh
cat >/dev/null
if [ "$CHOICE" = cancel ]; then exit 1; fi
echo "$CHOICE"
ROFI
cat > "$tmp/xfce4-terminal" <<'TERM'
#!/bin/sh
echo "terminal $*" >>"$LOG"
exit "${EXIT_TERMINAL:-0}"
TERM
printf '#!/bin/sh\nexit 99\n' >"$tmp/nmtui-connect"
for cmd in logger notify-send; do
    printf '#!/bin/sh\necho "error $*" >>"$LOG"\n' >"$tmp/$cmd"
    chmod +x "$tmp/$cmd"
done
chmod +x "$tmp"/nmcli "$tmp"/rofi "$tmp"/xfce4-terminal "$tmp"/nmtui-connect
export DEVICES='loopback:connected (externally):lo' DETAILS=''
[ "$("$wifi" status)" = 'Нет сетевого адаптера' ]
DEVICES='wifi:unavailable:wlan0'
DETAILS='GENERAL.DEVICE:wlan0
GENERAL.TYPE:wifi
GENERAL.DRIVER:iwlwifi
GENERAL.FIRMWARE-MISSING:yes'
result=$("$wifi" diagnose)
printf '%s\n' "$result" | grep -q 'Wi-Fi выключен'
printf '%s\n' "$result" | grep -q 'отсутствует прошивка'
DEVICES='wifi:connected:wlan0'
DETAILS='GENERAL.DEVICE:wlan0
GENERAL.TYPE:wifi
GENERAL.DRIVER:iwlwifi
GENERAL.FIRMWARE-MISSING:no'
[ "$("$wifi" status)" = 'Wi-Fi подключён' ]
"$wifi" diagnose | grep -q 'Шлюз не указан'
CHOICE=cancel "$wifi" menu
if grep -q 'terminal' "$LOG"; then exit 1; fi
CHOICE=1 "$wifi" menu
grep -qx 'terminal -x nmtui-connect' "$LOG"
if EXIT_TERMINAL=1 CHOICE=1 "$wifi" menu 2>"$tmp/error"; then exit 1; fi
grep -q 'Не удалось открыть настройки' "$tmp/error"
grep -q 'user.err' "$LOG"
if grep -E 'password|--show-secrets' "$LOG"; then exit 1; fi
echo 'PASS network menu, no card, Wi-Fi, radio, missing firmware and gateway'
