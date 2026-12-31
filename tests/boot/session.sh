#!/bin/bash
# Destructive, for an isolated, freshly booted VitroOS Live guest only.
set -euo pipefail
[[ ${VITRO_TEST_DISPOSABLE:-} == 1 && $USER == vitro && $HOME == /home/vitro ]]
grep -qw boot=live /proc/cmdline
[[ -e /run/live/medium/live/filesystem.squashfs ]]
run="$XDG_RUNTIME_DIR/vitro-${DISPLAY##*:}"
cfg="$HOME/.config/vitro-desktop"
[[ -s "$run/owner.pid" && ! -e "$cfg" ]]
owner=$(<"$run/owner.pid")
profile=$(sha256sum "$HOME/.config/vitro-glass-mode")
permission=$(stat -c %a "$HOME/.config")
trap 'chmod "$permission" "$HOME/.config"' EXIT

count() { pgrep -u "$UID" -cx "$1" || :; }
lite() { [[ $(count vitro-panel) == 1 && $(count picom) == 0 ]] && ! pgrep -u "$UID" -f '^python3 /usr/local/bin/vitro-shell' >/dev/null; }
glass() { [[ $(count vitro-panel) == 0 && $(count picom) == 1 && $(pgrep -u "$UID" -fc '^python3 /usr/local/bin/vitro-shell') == 1 ]]; }
pass() { printf 'PASS %s\n' "$*"; }
batch() {
    local n=$1 i pid
    local jobs=()
    shift
    for ((i=0;i<n;i++)); do "$@" </dev/null >"$run/test-$i.log" 2>&1 & jobs+=("$!"); done
    sleep .5
    for pid in "${jobs[@]}"; do ! kill -0 "$pid" 2>/dev/null || return 1; wait "$pid"; done
}
lite
printf 'Controller PID %s, ' "$owner"
grep '^Pss:' "/proc/$owner/smaps_rollup"
batch 4 vitro-session
lite
pass '4 concurrent starts, still exactly 1 panel'
batch 4 sh "$HOME/.config/openbox/autostart"
lite
[[ $(count xcape) == 1 ]]
pass '4 duplicate autostarts, 1 hotkey process'
batch 20 vitro-session toggle
sleep 1
lite
[[ $(<"$cfg") == lite && $(<"$run/owner.pid") == "$owner" ]]
pass '20 concurrent toggles, same controller and Lite'

chmod 500 "$HOME/.config"
if vitro-session toggle; then echo 'FAIL unwritable configuration' >&2; exit 1; fi
chmod "$permission" "$HOME/.config"
lite
[[ $(<"$cfg") == lite ]]
pass 'no write permission, mode unchanged'
old=$(pgrep -u "$UID" -x vitro-panel)
kill -KILL "$old"
sleep .60
lite
[[ $(pgrep -u "$UID" -x vitro-panel) != "$old" ]]
pass 'one replacement panel at 600 ms after SIGKILL'

vitro-session toggle
sleep 1
glass
[[ $(<"$cfg") == glass ]]
pass 'Glass and Picom after recovery'
kill -KILL "$(pgrep -u "$UID" -f '^python3 /usr/local/bin/vitro-shell')"
sleep 1
lite
[[ $(<"$cfg") == lite && $(sha256sum "$HOME/.config/vitro-glass-mode") == "$profile" ]]
pass 'Glass crash, fallback to Lite, effects preserved'

kill -KILL "$owner"
sleep .35
[[ $(count vitro-panel) == 0 ]]
vitro-session </dev/null >"$run/restart.log" 2>&1 &
sleep .6
lite
[[ $(<"$run/owner.pid") != "$owner" && $(<"$cfg") == lite ]]
pass 'controller death and restart, no orphaned panel'
for i in 1 2 3; do
    kill -KILL "$(pgrep -u "$UID" -x vitro-panel)"
    sleep .45
done
[[ $(count vitro-panel) == 0 ]]
flock -n "$run/owner.lock" true
pass 'bounded restart after three consecutive failures'
vitro-session </dev/null >"$run/restart.log" 2>&1 &
sleep .6
lite
pass 'manual recovery after restart limit'
