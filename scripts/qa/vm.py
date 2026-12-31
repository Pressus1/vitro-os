import base64
import json
import shlex
import socket
import subprocess
import time
from pathlib import Path

from PIL import Image


def qmp(cmd, **args):
    s = socket.socket(socket.AF_UNIX)
    s.connect("monitor")
    f = s.makefile("r")
    f.readline()
    for c in [{"execute": "qmp_capabilities"}, {"execute": cmd, "arguments": args}]:
        s.sendall((json.dumps(c) + "\n").encode())
        while True:
            r = json.loads(f.readline())
            if "return" in r:
                break
            if "error" in r:
                raise RuntimeError(r)
    return r["return"]


def key(k, delay=0.14):
    qmp("human-monitor-command", **{"command-line": "sendkey " + k + " 45"})
    time.sleep(delay)


def typeit(t):
    for l in t:
        key(
            {
                " ": "spc",
                "/": "slash",
                ";": "semicolon",
                "-": "minus",
                ".": "dot",
                "\n": "ret",
            }.get(l, l),
            0.08,
        )


def snap(file="shot", size=850):
    qmp("screendump", filename="screen.ppm")
    im = Image.open("screen.ppm")
    if size and im.width > size:
        im.thumbnail((size, 1000))
    im.save(file + ".png")


def term(d):
    key("meta_l-t" if d in ("B", "C") else "ctrl-alt-t", 1.25)
    typeit("sudo sh /dev/vda;exit\n")


def start(d, ram, thp="never", opt="", *, network=False):
    if Path("monitor").exists():
        try:
            qmp("query-status")
        except OSError:
            pass
        else:
            raise RuntimeError("active")
    for p in ["monitor", "console", "serial"]:
        Path(p).unlink(missing_ok=True)
    cmdlines = {
        "mint": "boot=casper uuid=6e72f523-dc09-4880-8910-93ffa64401c5 username=mint hostname=mint",
        "anti": "",
        "B": "boot=live locales=ru_RU.UTF-8 keyboard-layouts=us,ru",
    }
    nic = ["-nic", "none"]
    if network:
        # DHCP and link-state tests only. Never forward guest traffic to the LAN.
        nic = [
            "-netdev",
            "user,id=eth,restrict=on",
            "-device",
            "virtio-net-pci,id=lan,netdev=eth",
        ]
    args = [
        "qemu-system-x86_64",
        "-name",
        "VitroQA",
        "-enable-kvm",
        "-cpu",
        "host",
        "-smp",
        "2",
        "-m",
        str(ram),
        "-vga",
        "virtio",
        "-display",
        "none",
        *nic,
        "-no-reboot",
        "-qmp",
        "unix:monitor,server=on,wait=off",
        "-chardev",
        "socket,id=s,path=console,server=on,wait=off,logfile=serial",
        "-serial",
        "chardev:s",
        "-cdrom",
        d + ".iso",
        "-drive",
        "file=probe,if=virtio,format=raw,readonly=on",
    ]
    if opt in ("bios", "uefi"):
        args += ["-boot", "d"]
        if opt == "uefi":
            args += [
                "-drive",
                "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd",
            ]
    else:
        fb = opt == "fallback"
        args += [
            "-kernel",
            d + ("/debian" if fb else "/vmlinuz"),
            "-initrd",
            d + ("/debian-initrd" if fb else "/initrd"),
            "-append",
            cmdlines.get(d, cmdlines["B"])
            + " quiet transparent_hugepage="
            + thp
            + (" toram" if opt == "toram" else ""),
        ]
    Path("started").write_text(str(time.monotonic()))
    Path("qemu.args").write_text(shlex.join(args))
    return subprocess.Popen(
        args,
        stdout=open("qemu.log", "w"),
        stderr=subprocess.STDOUT,
        start_new_session=True,
    )


def run(t, timeout=10):
    s = socket.socket(socket.AF_UNIX)
    s.connect("console")
    s.settimeout(timeout)
    s.sendall(base64.b64encode(t.encode()) + b"\n")
    r = b""
    while b"ENDCMD" not in r:
        data = s.recv(32768)
        if not data:
            raise ConnectionError("Guest serial channel closed")
        r += data
    return r.decode(errors="replace").replace("\r", "").split("ENDCMD")[0].strip()
