import json
import re
import shlex

from observations import d, obs
from vm import run


def check(i, t, script, pat, fix="Проверить интеграцию и повторить в Live."):
    r = run(script, 35)
    obs(i, t, bool(re.search(pat, r, re.MULTILINE)), r, fix)
    return r


def guest():
    check(22, "Активное ядро", "uname -r", "^6.1.194-vitro$")
    check(
        23,
        "Режим THP по умолчанию",
        "cat /proc/cmdline /sys/kernel/mm/transparent_hugepage/enabled",
        r"transparent_hugepage=never.*\n.*\[never\]",
    )
    check(24, "MGLRU включён", "cat /sys/kernel/mm/lru_gen/enabled", "0x000[1357]")
    check(25, "PSI для памяти", "cat /proc/pressure/memory", "^some avg10=.*")
    check(
        26,
        "ZRAM и zstd",
        "cat /proc/swaps /sys/block/zram0/comp_algorithm",
        r"/dev/zram0.*\n.*\[zstd\]",
    )
    check(
        27,
        "Параметры подкачки",
        "sysctl vm.swappiness vm.page-cluster",
        "swappiness = 100\nvm.page-cluster = 0",
    )
    check(
        28,
        "Лимит journald",
        'systemd-analyze cat-config systemd/journald.conf | grep -E "^(Storage|RuntimeMaxUse)=";journalctl --disk-usage',
        "Storage=volatile\nRuntimeMaxUse=8M",
    )
    check(
        41,
        "ИИ не запущен в простое",
        'pgrep -a -f "^/usr/lib/vitro/llama-" || echo idle',
        "idle",
    )
    check(42, "Выбор AVX2", "vitro-ai --status", "llama-avx2")
    check(43, "Выбор portable", "vitro-ai --portable --status", "llama-portable")
    check(44, "Лимит потоков", "vitro-ai --status --threads 1", "CPU 1/2")
    check(45, "Нулевая параллельность", "vitro-ai --threads 0;echo rc=$?", "rc=2")
    check(
        46,
        "Отсутствующий GGUF",
        "vitro-ai --model /tmp/missing.gguf;echo rc=$?",
        "rc=1",
    )
    check(
        47,
        "Ошибочный GGUF",
        "echo xyz >/tmp/bad.gguf; vitro-ai --model /tmp/bad.gguf -- -n 2 -p cat >/tmp/bad.log 2>&1;echo rc=$?;tail -3 /tmp/bad.log",
        "rc=[1-9]",
    )
    check(
        48,
        "Тестовый GGUF, целостность",
        "dd if=/dev/vda bs=8192 skip=1 status=none | head -c 1185376 >/tmp/test.gguf; sha256sum /tmp/test.gguf",
        "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d",
    )
    for n, flag in enumerate(["", "--portable"], 49):
        check(
            n,
            "Генерация " + (flag or "AVX2"),
            f'timeout 25 vitro-ai {flag} --model /tmp/test.gguf -- -p "Once upon" -n 8 --seed 42 --temp 0 --no-display-prompt >/tmp/infer 2>&1;echo rc=$?; head -1 /tmp/infer; tail -10 /tmp/infer',
            r"rc=0[\s\S]*eval time",
        )
    check(51, "Диагностика PCI", "vitro-drivers | head -4", "0x[0-9a-f]{4}")
    check(
        52,
        "APT отклоняет неверное имя",
        'vitro-store install "bad name";echo rc=$?',
        "rc=2",
    )
    cmds = [
        ("initialize", {}),
        ("tools/list", {}),
        ("resources/list", {}),
        ("resources/read", {"uri": "vitro://system/status"}),
        ("tools/call", {"name": "vitro_list_skills"}),
        (
            "tools/call",
            {"name": "vitro_launch_app", "arguments": {"command": "unsupported"}},
        ),
        ("fake/method", {}),
        (
            "tools/call",
            {"name": "vitro_set_glass_mode", "arguments": {"mode": "invalid"}},
        ),
    ]
    for i, (m, params) in enumerate(cmds, 53):
        line = json.dumps({"id": i, "jsonrpc": "2.0", "method": m, "params": params})
        out = run(
            "mkdir -p /tmp/mcp-test/.config; echo "
            + shlex.quote(line)
            + " | HOME=/tmp/mcp-test vitro-mcp-server"
        )
        obj = json.loads(out.splitlines()[0])
        r = obj.get("result", {})
        val = False
        if i == 53:
            val = "protocolVersion" in r and "tools" in r.get("capabilities", {})
        if i == 54:
            val = len(r.get("tools", [])) == 8
        if i == 55:
            val = len(r.get("resources", [])) == 2
        if i == 56:
            val = ("3.1" if d == "B" else "3.3") in json.loads(
                r["contents"][0]["text"]
            )["os"]
        if i == 57:
            val = len(json.loads(r["content"][0]["text"])) == 8
        if i == 58:
            val = (
                "error" in obj or json.loads(r["content"][0]["text"]).get("ok") == False
            )
        if i == 59:
            val = obj.get("error", {}).get("code") == -32601
        if i == 60:
            val = obj.get("error", {}).get("code") == -32602
        obs(
            i,
            "MCP "
            + [
                "initialize",
                "8 инструментов",
                "2 ресурса",
                "версия ОС",
                "8 навыков",
                "запрет чужой команды",
                "неизвестный метод",
                "неверный режим",
            ][i - 53],
            val,
            out,
            "Исправить версию или валидацию JSON-RPC.",
        )


if __name__ == "__main__":
    guest()
