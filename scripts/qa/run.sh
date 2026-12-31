#!/bin/bash
# For disposable local VMs only. Nothing here is copied into the Live image.
set -euo pipefail
umask 077
here=$(dirname "$(realpath "$0")")
iso=$(realpath "${1:?ISO path required}")
model=$(realpath "${2:?stories260K.gguf path required}")
app=$(realpath "${3:?Test AppImage path required}")
tmp=$(mktemp -d)
echo "Results: $tmp/results"
cd "$tmp"
mkdir results C
ln -s "$iso" C.iso
ln -s "$app" example.AppImage
echo "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d  $model" | sha256sum -c -
for file in vmlinuz initrd debian debian-initrd; do
    xorriso -osirrox on -indev C.iso -extract "/live/$file" "C/$file"
done
test "$(stat -c%s "$here/probe.sh")" -lt 8192
cp "$here/probe.sh" probe
truncate -s 8192 probe
cat "$model" >>probe
truncate -s 1204224 probe
cat "$app" >>probe
truncate -s %512 probe
export PYTHONPATH="$here"
trap 'python3 -c "from vm import qmp; qmp(\"quit\")" 2>/dev/null || true' EXIT
python3 "$here/boot.py" C
python3 "$here/loop.py" C
python3 "$here/observations.py" C
python3 "$here/guest.py" C
python3 "$here/gui.py" C
python3 - <<'PY'
import json, pathlib
items=[json.loads(p.read_text()) for p in pathlib.Path("results").glob("C???.json")]
bad=[x[0] for x in items if x[2]!="pass"]
expected=set(range(1,13)) | set(range(18,29)) | set(range(41,84))
assert expected=={i[0] for i in items}, "Incomplete run"
if bad: raise SystemExit(f"Failed: {bad}")
PY
