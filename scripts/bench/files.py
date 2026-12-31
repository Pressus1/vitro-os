"""Run inside the disposable graphical VM, as vitro, with no Files window open."""

import ctypes
import os
import struct
import subprocess as sp
import tempfile
import time
from pathlib import Path


def x(*args):
    return (
        sp.check_output(["xdotool", *args], timeout=16, stderr=sp.DEVNULL)
        .decode()
        .strip()
    )


def sample(pid):
    info = Path("/proc") / str(pid)
    ticks = sum(map(int, (info / "stat").read_text().split()[13:15]))
    rss = next(
        int(s.split()[1])
        for s in (info / "status").read_text().splitlines()
        if s.startswith("VmRSS:")
    )
    io = {
        s.split(":")[0]: int(s.split()[1])
        for s in (info / "io").read_text().splitlines()
    }
    return [ticks, rss, io["read_bytes"] // 1024, io["syscr"]]


def wait(name):
    t = time.monotonic()
    while time.monotonic() - t < 12:
        try:
            if name in x("getactivewindow", "getwindowname"):
                return
        except sp.CalledProcessError:
            pass
        time.sleep(0.007)
    raise RuntimeError("no active window " + name)


def test(path):
    t = time.monotonic()
    p = sp.Popen(["vitro-files", path], stdout=sp.DEVNULL, stderr=sp.DEVNULL)
    try:
        wait("Файлы Vitro")
        elapsed = round((time.monotonic() - t) * 1000)
        time.sleep(0.5)
        first = sample(p.pid)
        # Directory watches count real directory opens, not logical calls in our code.
        libc = ctypes.CDLL(None)
        fd = libc.inotify_init1(os.O_NONBLOCK | os.O_CLOEXEC)
        assert libc.inotify_add_watch(fd, os.fsencode(path), 0x20 | 0x10) >= 0
        delay = []
        for i in range(6):
            t = time.monotonic()
            x(
                "mousemove",
                str(846 + (i % 2) * 150),
                "345",
                "mousedown",
                "1",
                "mouseup",
                "1",
                "key",
                "F2",
            )
            wait("Переименовать")
            delay.append(round((time.monotonic() - t) * 1000))
            x("key", "Escape")
            wait("Файлы Vitro")
            time.sleep(0.28)
        try:
            data = os.read(fd, 65536)
            offset = 0
            events = 0
            while offset < len(data):
                _wd, mask, _cookie, size = struct.unpack_from("iIII", data, offset)
                if mask & 0x20 and not size:
                    events += 1
                offset += 16 + size
        except BlockingIOError:
            events = 0
        os.close(fd)
        end = sample(p.pid)
        print("FILES", "batch-1200", elapsed, first, end, events, delay, flush=True)
    finally:
        p.terminate()
        p.wait(timeout=4)


with tempfile.TemporaryDirectory(prefix="vfbench-") as name:
    for i in range(1200):
        (Path(name) / f"f{i:05}.txt").write_text("QEMU")
    for i in range(3):
        test(name)
