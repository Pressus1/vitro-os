import json
import re
import statistics
import sys
from pathlib import Path

d = sys.argv[1]


def obs(n, title, ok, evidence, fix=""):
    out = Path("results") / (d + f"{n:03}.json")
    status = "pass" if ok else ("needs-fix" if ok is None else "fail")
    value = [n, title, status, str(evidence).strip()[:900], fix if not ok else ""]
    out.write_text(json.dumps(value, ensure_ascii=False))
    print(n, status, title, str(evidence)[:75], flush=True)


def metrics(name):
    raw = Path("results/" + name + ".serial").read_text()
    a = [
        [float(x) for x in l.split(",")]
        for l in raw.splitlines()
        if re.match(r"^\d+\.\d+,", l)
    ]
    assert len(a) == 5
    mem = statistics.median((l[1] - l[2]) / 1024 for l in a)
    cpu = 100 * (a[-1][-1] - a[0][-1]) / (a[-1][-2] - a[0][-2])
    return (
        re.search(r"\[(always|never|madvise)\]", raw)[1],
        round(mem, 2),
        round(cpu, 3),
        int(a[-1][-3] - a[0][-3]),
        a[0][0],
        a[-1][0],
    )


def matrix():
    for i, (r, t) in enumerate(
        [(r, t) for r in (512, 1024, 2048) for t in ("never", "always")], 1
    ):
        name = f"{d}-{r}-{t}"
        thp, mem, cpu, p, u, v = metrics(name)
        obs(
            i,
            f"{r} МиБ, THP {t}",
            thp == t and 0 < mem < r and 0 <= cpu <= 100,
            f"[{thp}] {mem} МиБ, CPU {cpu}%, Δtasks {p}, t={u}–{v}",
            "Явно включить THP после загрузки на малой памяти и повторить.",
        )
        boot = Path("results/" + name + ".boot").read_text()
        obs(
            i + 6,
            f"Старт {r}, запрос {t}",
            0 < float(boot) < 25,
            boot + " с до нижней панели, фактически " + thp,
        )
    for i, k in enumerate(["anti", "mint"], 13):
        if not Path("results/" + k + "-2048-never.serial").exists():
            continue
        thp, mem, cpu, p, u, v = metrics(k + "-2048-never")
        obs(
            i,
            ("antiX 26.1 Full" if i == 13 else "Mint 22.3 Xfce") + " 2 ГиБ",
            thp == "never",
            f"{mem} МиБ, CPU {cpu}%, Δtasks {p}, t={u}–{v}",
        )


if __name__ == "__main__":
    matrix()
