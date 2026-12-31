import shutil
import sys
import time
from pathlib import Path

from PIL import Image

from vm import qmp, snap, start, term


def waitfor(text, limit):
    for x in range(int(limit * 5)):
        if text in Path("serial").read_bytes():
            return
        time.sleep(0.2)
    snap("issue")
    raise RuntimeError("missing " + str(text))


def capture(name):
    waitfor(b"DONE", 50)
    for p in ["serial", "qemu.args"]:
        shutil.copyfile(p, "results/" + name + "." + p)
    print(name, Path("serial").read_text(errors="replace")[-650:], flush=True)


def matrix(d, configs):
    for idx, (ram, thp) in enumerate(configs):
        p = start(d, ram, thp)
        name = f"{d}-{ram}-{thp}"
        t0 = time.monotonic()
        while time.monotonic() - t0 < 25:
            time.sleep(0.25)
            qmp("screendump", filename="screen.ppm")
            im = Image.open("screen.ppm")
            if (
                im.size == (1920, 1080)
                and len(im.crop((0, 1032, 220, 1080)).getcolors(100000)) > 80
            ):
                Path("results/" + name + ".boot").write_text(
                    "%.2f" % (time.monotonic() - t0)
                )
                break
        else:
            snap("issue")
            raise RuntimeError("no panel")
        time.sleep(
            max(
                0,
                (29 if ram == 2048 and thp == "never" else 10) - time.monotonic() + t0,
            )
        )
        term(d)
        waitfor(b"READY", 6)
        capture(name)
        if idx + 1 != len(configs):
            qmp("quit")
            p.wait()


if __name__ == "__main__":
    matrix(
        sys.argv[1], [(r, t) for t in ("always", "never") for r in (512, 2048, 1024)]
    )
