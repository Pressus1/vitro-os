"""Run inside a disposable Live guest with DISPLAY set, as the desktop user."""

import runpy
import subprocess
from unittest.mock import patch

app = runpy.run_path("/usr/local/bin/vitro-studio", run_name="studio_test")
window = app["VitroStudio"]()
window.show_all()
gtk = app["Gtk"]
while gtk.events_pending():
    gtk.main_iteration_do(False)
assert window.get_mapped()
with patch.object(
    subprocess, "Popen", side_effect=AssertionError("external command")
) as proc:
    with patch.dict(
        window.refresh_ram.__globals__, {"top_processes": lambda: "unexpected"}
    ):
        window.select_page("glass")
        window.refresh_ram()
        assert window.top_proc_lbl.get_text() != "unexpected"
    window.select_page("ram")
    window.refresh_ram()
    rows = window.top_proc_lbl.get_text().splitlines()
    assert len(rows) == 5 and all("МиБ" in row for row in rows)
    assert not window.refresh_once()
    assert proc.call_count == 0
    print("Studio OK, 5 RSS rows, 0 subprocess calls, one-shot removed")
window.destroy()
