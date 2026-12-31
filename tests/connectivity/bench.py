"""Measure both CLI paths in the Live guest, with no external timing utility."""

import os
import resource
import statistics
import subprocess
import time


def cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


for command in (("vitro-wifi", "status"), ("vitro-drivers",)):
    env = dict(os.environ, LC_ALL="ru_RU.UTF-8")
    baseline = subprocess.check_output(command, env=env)
    wall = []
    c0 = cpu()
    for _ in range(20):
        begin = time.monotonic_ns()
        assert subprocess.check_output(command, env=env) == baseline
        wall.append((time.monotonic_ns() - begin) / 1e6)
    print(
        command[0],
        "median_ms",
        round(statistics.median(wall), 2),
        "mean_cpu_ms",
        round((cpu() - c0) / 20 * 1000, 2),
    )
