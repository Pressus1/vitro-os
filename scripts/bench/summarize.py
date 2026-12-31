"""Validate the seven serial logs and emit desktop measurements as CSV."""

import csv
import itertools
import sys
from pathlib import Path
from statistics import median

CASES = {
    "Base512": ("VitroOS 3.2.1", 512),
    "Vitro33-512": ("VitroOS 3.3", 512),
    "Base2": ("VitroOS 3.2.1", 2048),
    "Vitro33": ("VitroOS 3.3", 2048),
    "antiX": ("antiX 26.1 Full", 2048),
    "Mint": ("Linux Mint 22.3 Xfce", 2048),
    "Astra": ("Astra Linux CE 2.12.43.6", 2048),
}


def measure(path):
    lines = path.read_text().splitlines()
    if "X11 1920x1080" not in lines or "RESULT=0" not in lines:
        raise ValueError(f"{path}: wrong resolution or interrupted probe")

    def rows(phase, indexes, width):
        data = [
            list(map(int, l.split(",")[1:])) for l in lines if l.startswith(phase + ",")
        ]
        if [r[0] for r in data] != list(indexes) or any(len(r) != width for r in data):
            raise ValueError(f"{path}: missing or malformed {phase} rows")
        return data

    idle = rows("idle", range(9), 9)
    load = rows("load", (10 * i + j for i in range(3) for j in range(5)), 9)
    times = rows("timing", range(3), 5)
    samples = idle + load
    for a, b in itertools.pairwise(samples):
        if b[1] <= a[1] or any(b[i] < a[i] for i in (5, 6, 7, 8)):
            raise ValueError(f"{path}: time or cumulative counter inconsistent")
    for _, mid, p95, peak, late in times:
        if not (0 <= mid <= p95 <= peak and 0 <= late <= 480):
            raise ValueError(f"{path}: invalid timing")

    def phase(data):
        total = data[-1][5] - data[0][5]
        busy = data[-1][6] - data[0][6]
        if not (total > 0 and 0 <= busy <= total):
            raise ValueError(f"{path}: invalid CPU deltas")
        return [f"{median(x[2] for x in data) / 1024:.2f}", f"{100 * busy / total:.3f}"]

    return [
        *phase(idle),
        *phase(load),
        median(x[2] for x in times),
        sum(x[4] for x in times),
        f"{median(x[4] for x in idle) / 1024:.2f}",
        idle[0][7],
    ]


if __name__ == "__main__":
    root = Path(sys.argv[1])
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(
        [
            "system",
            "ram_mib",
            "idle_mib",
            "idle_cpu_pct",
            "load_mib",
            "load_cpu_pct",
            "median_block_p95_us",
            "late_16667us",
            "idle_swap_mib",
            "initial_pgpgin_kib",
        ]
    )
    for stem, case in CASES.items():
        out.writerow([*case, *measure(root / (stem + ".serial"))])
