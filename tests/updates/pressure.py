"""Check resource guards with controlled system readings, without filling a disk."""

import runpy
from types import SimpleNamespace
from unittest.mock import patch

tool = runpy.run_path("/usr/local/sbin/vitro-upgrade")
with patch("shutil.disk_usage", return_value=SimpleNamespace(free=4 * 1024**3)):
    for label, available, swap, extra, blocked in (
        ("free memory with zram", 115, 200, 1, False),
        ("low memory", 65, 200, 1, True),
        ("low available memory and no swap", 115, 0, 1, True),
        ("low disk after unpacking", 256, 200, 4000, True),
    ):
        info = f"MemAvailable: {available * 1024} kB\nSwapFree: {swap * 1024} kB"
        with patch("pathlib.Path.read_text", return_value=info):
            try:
                tool["guard_space"](extra * 1024**2)
            except tool["Failure"] as error:
                assert blocked and error.code == 26, label
            else:
                assert not blocked, label
        print("PASS mock", label)
