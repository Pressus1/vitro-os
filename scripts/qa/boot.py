import time
from pathlib import Path

from PIL import Image

from observations import d, obs
from vm import key, qmp, snap, start, term, typeit

for n, mode in enumerate(("bios", "uefi", "fallback", "toram"), 18):
    ram = 2048 if mode == "toram" else 1024
    p = start(d, ram, opt=mode)
    t = time.monotonic()
    good = False
    try:
        while time.monotonic() - t < 48:
            time.sleep(0.65)
            qmp("screendump", filename="screen.ppm")
            im = Image.open("screen.ppm")
            if (
                im.size == (1920, 1080)
                and len(im.crop((0, 1032, 220, 1080)).getcolors(100000)) > 80
            ):
                time.sleep(1.3)
                snap("results/" + d + mode, 720)
                term(d)
                time.sleep(1)
                if "READY" in Path("serial").read_text(errors="replace"):
                    good = True
                    break
        if not good:
            snap("results/" + d + mode, 720)
        report = Path("serial").read_text(errors="replace")[-600:]
        if mode == "fallback":
            good = good and "6.1.0-58-amd64" in report
        if mode == "toram" and good:
            key("meta_l-t", 1.2)
            typeit("findmnt /run/live/medium\n")
            time.sleep(0.6)
            snap("results/" + d + mode, 1600)
        obs(
            n,
            "Загрузка " + mode,
            good,
            report or "Нет подтверждения от гостя",
            "Проверить меню GRUB и носитель.",
        )
    finally:
        if p.poll() is None:
            qmp("quit")
            p.wait()
