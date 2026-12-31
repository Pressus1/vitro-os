import sys
from pathlib import Path

from PIL import Image, ImageChops

from guest import check
from observations import d, obs
from vm import run, snap


def photo(name):
    snap("results/" + d + name, 0)
    return Image.open("results/" + d + name + ".png").crop((630, 248, 1230, 374))


def x(steps):
    return run("xdotool " + steps + " sleep .45 getactivewindow getwindowname")


def state():
    return run(
        'pgrep -a -u vitro -f "^(/usr/bin/)?vitro-panel|^python3 /usr/local/bin/vitro-shell|^/usr/bin/python3 /usr/local/bin/vitro-shell"; pgrep -a -x picom || true; xdotool search --onlyvisible --name "Файлы Vitro"'
    )


def gui():
    snap("results/" + d + "lite", 0)
    setup = run(
        "mkdir /home/vitro/qa; cd /home/vitro/qa; echo hello >alpha; echo keep >beta; touch .hidden; cp /opt/vitro/packages/vitro-update*.deb test.deb; dd if=/dev/vda bs=4096 skip=294 status=none|head -c "
        + str(Path("example.AppImage").stat().st_size)
        + " >example.AppImage; chown -R vitro:vitro .; sha256sum example.AppImage; xdotool key super+e sleep .9 getactivewindow getwindowname"
    )
    obs(61, "Super+E", "Файлы Vitro" in setup, setup)
    active = x("key ctrl+l")
    obs(62, "Ctrl+L", "Перейти" in active, active)
    run("xdotool key ctrl+a type /home/vitro/qa; xdotool key Return sleep .7")
    a = photo("dir")
    x("key ctrl+h")
    b = photo("hidden")
    obs(
        63, "Ctrl+H", bool(ImageChops.difference(a, b).getbbox()), "Снимки dir и hidden"
    )
    x("key ctrl+h")
    run("xdotool key ctrl+f type beta; sleep .5")
    c = photo("filter")
    obs(
        64,
        "Ctrl+F",
        bool(ImageChops.difference(a, c).getbbox()),
        "Снимок filter, запрос beta",
    )
    x("key Escape")

    def edit(name):
        run(
            "xdotool mousemove 705 303 click 1 sleep .25 key F2 sleep .28 key ctrl+a type "
            + name
            + "; sleep .3; xdotool mousemove 1102 544 click 1; sleep .7"
        )

    edit("beta")
    photo("collision")
    check(
        66,
        "Отказ замены занятого имени",
        "cd /home/vitro/qa;cat alpha beta",
        "hello\nkeep",
    )
    x("key Escape")
    edit("gamma")
    check(
        65,
        "F2 с сохранением данных",
        "cd /home/vitro/qa; test ! -f alpha && cat gamma",
        "hello",
    )
    photo("rename")
    x("mousemove 1007 303 click 1 sleep .2 key Delete sleep .3 key Escape")
    check(67, "Отмена Delete", "cat /home/vitro/qa/gamma", "hello")
    x("key Delete sleep .45 mousemove 1034 540 click 1")
    check(
        68,
        "Подтверждение Delete",
        "test ! -e /home/vitro/qa/gamma && cat /home/vitro/.local/share/Trash/files/gamma",
        "hello",
    )
    check(
        69,
        "Метаданные корзины",
        "cat /home/vitro/.local/share/Trash/info/gamma.trashinfo",
        "Path=/home/vitro/qa/gamma",
    )
    for i, pos, n, pat in [
        (70, 1135, "DEB", "test.deb"),
        (72, 899, "AppImage", "example.AppImage"),
    ]:
        x(f"mousemove {pos} 303 click --repeat 2 --delay 100 1")
        snap("results/" + d + n, 1000)
        check(
            i,
            "Двойной щелчок " + n,
            "pgrep -a -x vitro-store",
            "vitro-store open /home/vitro/qa/" + pat,
        )
        x("key Escape")
        check(
            i + 1,
            ("Отмена AppImage без зомби" if i == 72 else "Отмена DEB"),
            "! pgrep -x vitro-store && ! pgrep -x apt-get && test ! -x /home/vitro/qa/example.AppImage && echo cancelled",
            "cancelled",
        )
    run("xdotool key ctrl+shift+n sleep .4 type folder; xdotool key Return sleep .6")
    check(74, "Ctrl+Shift+N", "test -d /home/vitro/qa/folder && echo folder", "folder")
    a = photo("new")
    run("mkdir /home/vitro/qa/aaa; xdotool key F5 sleep .6")
    b = photo("refresh")
    obs(
        75,
        "F5 после внешнего изменения",
        bool(ImageChops.difference(a, b).getbbox()),
        "Снимки new и refresh",
    )
    if len(sys.argv) < 3:
        shelltest()


def shelltest():
    ids = 'pgrep -x vitro-files; xdotool search --onlyvisible --name "Файлы Vitro"'
    before = run(ids)
    x("key super+g sleep 2")
    r = state()
    snap("results/" + d + "glass", 0)
    obs(
        76,
        "Lite → Glass",
        "vitro-shell" in r and "vitro-panel" not in r,
        r,
        "Исправить запуск Glass.",
    )
    obs(
        77,
        "Окно и PID в Glass",
        len(before.splitlines()) == 2 and run(ids) == before,
        before + " → " + run(ids),
    )
    obs(78, "Композитор Glass", "picom" in r, r, "Проверить XRender.")
    raw = run(
        "grep -E '^(processes |cpu )' /proc/stat; sleep 10; grep -E '^(processes |cpu )' /proc/stat",
        15,
    )
    _t0, p0, _t1, p1 = raw.splitlines()
    delta = int(p1.split()[1]) - int(p0.split()[1])
    obs(
        79,
        "Glass, ≤10 задач за 10 с",
        delta <= 10,
        f"Δtasks={delta}\n" + raw,
        "Убрать внешние команды из обновлений Glass.",
    )
    x("key super+g sleep 1")
    r = state()
    obs(80, "Glass → Lite", "vitro-panel" in r and "vitro-shell" not in r, r)
    obs(
        81,
        "Окно и PID после возврата",
        run(ids) == before and bool(before),
        before + " → " + run(ids),
    )
    obs(82, "Picom остановлен", "picom" not in r, r, "Проверить остановку композитора.")
    x("key super+g sleep .08 key super+g sleep 1.5")
    r = state()
    obs(
        83,
        "Быстрое двойное Super+G",
        r.count("vitro-panel") == 1 and "vitro-shell" not in r and "picom" not in r,
        r,
        "Сериализовать переключение и запуск Picom.",
    )


if __name__ == "__main__":
    gui()
