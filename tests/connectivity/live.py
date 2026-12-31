"""Run from the host, using one disposable KVM guest and a restricted LAN."""

import argparse
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / "scripts" / "qa"))
import vm

USER = (
    "sudo -u vitro env DISPLAY=:0 HOME=/home/vitro "
    "XAUTHORITY=/home/vitro/.Xauthority LANG=ru_RU.UTF-8 LC_ALL=ru_RU.UTF-8 "
    "DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus XDG_RUNTIME_DIR=/run/user/1000 "
)


def expect(label, script, *needles):
    output = vm.run(script, 20)
    if not all(s in output for s in needles):
        raise AssertionError(f"{label} failed, received {output!r}")
    print("PASS", label)
    return output


def wait_guest(command, match):
    for _ in range(40):
        result = vm.run(command)
        if match in result:
            return
        time.sleep(0.25)
    raise RuntimeError(f"Timeout waiting for {command}, received {result!r}")


def test():
    time.sleep(11)
    vm.term("C")
    for _ in range(40):
        if b"DONE" in Path("serial").read_bytes():
            break
        time.sleep(0.25)
    else:
        raise RuntimeError("No serial probe")
    print(vm.run("head -1 /etc/os-release; uname -r"))
    wait_guest(USER + "vitro-wifi status", "Кабель подключён")
    print(
        expect(
            "DHCP",
            USER + "vitro-wifi diagnose",
            "virtio_net",
            "10.0.2.",
            "Wi-Fi-адаптер не обнаружен",
        )
    )
    print(expect("PCI", USER + "vitro-drivers", "virtio-pci", "0x1af4", "· сеть"))
    print(
        expect(
            "warm timings",
            USER + "python3 - <<'PY'\n" + (here / "bench.py").read_text() + "\nPY\n",
            "median_ms",
            "mean_cpu_ms",
        )
    )
    vm.run(USER + "vitro-wifi menu >/tmp/rofi-test.log 2>&1 &")
    wait_guest("pgrep -x rofi && echo opened", "opened")
    time.sleep(0.4)
    vm.snap("network-menu", 0)
    vm.key("down")
    vm.key("ret")
    wait_guest("pgrep -af '^([^ ]*/)?nmtui(-connect)?( |$)'", "nmtui")
    print("PASS connection chooser")
    vm.key("esc")
    vm.qmp("set_link", name="lan", up=False)
    wait_guest("cat /sys/class/net/en*/carrier", "0")
    expect("lost cable", USER + "vitro-wifi status", "Кабель отключён")
    vm.qmp("set_link", name="lan", up=True)
    wait_guest(USER + "vitro-wifi status", "Кабель подключён")
    print("PASS link restored")
    expect(
        "missing client",
        "PATH=/usr/local/bin /usr/local/bin/vitro-wifi diagnose; echo rc=$?",
        "Нет клиента",
        "rc=4",
    )
    expect(
        "stopped service",
        "systemctl stop NetworkManager; " + USER + "vitro-wifi diagnose; echo rc=$?",
        "NetworkManager недоступен",
        "rc=3",
    )
    vm.run("systemctl start NetworkManager", 15)
    wait_guest(USER + "vitro-wifi status", "Кабель подключён")
    print("PASS service restored")
    # Only detach the emulated NIC in this disposable guest. The block device
    # sharing the PCI transport must stay attached.
    vm.run(
        'slot=$(basename "$(readlink -f /sys/class/net/en*/device/..)"); '
        '[ "$(cat /sys/bus/pci/devices/$slot/class)" = 0x020000 ] && '
        'echo "$slot" > /sys/bus/pci/drivers/virtio-pci/unbind'
    )
    wait_guest(USER + "vitro-wifi status", "Нет сетевого адаптера")
    expect("unbound NIC", USER + "vitro-drivers", "драйвер не назначен")
    expect("no adapter", USER + "vitro-wifi diagnose", "Подключите адаптер")
    expect("no OOM", "cat /proc/vmstat | grep '^oom_kill '", "oom_kill 0")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    args = parser.parse_args()
    iso = args.iso.resolve(strict=True)
    root = Path(tempfile.mkdtemp(prefix="vitro-net-"))
    print("Guest logs and screenshot", root, flush=True)
    os.chdir(root)
    Path("C").mkdir()
    Path("C.iso").symlink_to(iso)
    for name in ("vmlinuz", "initrd"):
        subprocess.run(
            [
                "xorriso",
                "-osirrox",
                "on",
                "-indev",
                "C.iso",
                "-extract",
                f"/live/{name}",
                f"C/{name}",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
        )
    # Reuse the standard guest probe, omitting the 30 s idle-only measurement.
    probe = Path(vm.__file__).with_name("probe.sh").read_text()
    probe = probe[: probe.index("sleep 10\n")] + probe[probe.index("echo DONE\n") :]
    Path("probe").write_bytes(probe.encode().ljust(8192, b"\0"))
    guest = vm.start("C", 512, network=True)
    try:
        test()
    finally:
        if guest.poll() is None:
            try:
                vm.qmp("quit")
            except OSError:
                guest.terminate()
            guest.wait(timeout=10)


if __name__ == "__main__":
    main()
