#pragma once

// Diagnostic mode reads local sysfs only. Keep the candidate list constant:
// neither device names nor arbitrary sysfs text may become APT arguments.
namespace vitro_pci {

static const char* recommendation(const string& vendor, const string& id, const string& cls) {
    if (vendor == "0x1002" && cls.rfind("0x03", 0) == 0) return "firmware-amd-graphics";
    if (vendor == "0x8086" && cls.rfind("0x0280", 0) == 0) return "firmware-iwlwifi";
    if (vendor == "0x10ec" && (cls.rfind("0x0280", 0) == 0 ||
        (cls.rfind("0x0200", 0) == 0 && (id == "0x8168" || id == "0x8125"))))
        return "firmware-realtek";
    return nullptr;
}

static int inspect(bool install, const fs::path& devices) {
    error_code ec;
    vector<fs::path> paths;
    for (fs::directory_iterator it(devices, ec), end; !ec && it != end; it.increment(ec))
        paths.push_back(it->path());
    if (ec) {
        cerr << "Не удалось прочитать список PCI. Проверьте доступ к " << devices
             << " или загрузитесь с резервным ядром.\n";
        return 1;
    }
    if (paths.empty()) {
        cout << "Устройств PCI не найдено. Для USB-адаптера запустите vitro-wifi diagnose.\n";
        return 0;
    }
    sort(paths.begin(), paths.end());
    Args packages;
    bool net = false, missing = false, incomplete = false;
    cout << "Адрес PCI     Производитель и модель   Класс     Драйвер\n";
    for (const auto& dev : paths) {
        string vendor, id, type;
        if (!(ifstream(dev/"vendor") >> vendor) || !(ifstream(dev/"device") >> id) ||
            !(ifstream(dev/"class") >> type)) {
            cerr << dev.filename().string() << "  Не удалось прочитать устройство. Повторите проверку.\n";
            incomplete = true;
            continue;
        }
        auto drv = fs::read_symlink(dev/"driver", ec);
        const bool ethernet = type.rfind("0x02", 0) == 0;
        const bool gpu = type.rfind("0x03", 0) == 0;
        net |= ethernet;
        missing |= ec && (ethernet || gpu);
        // Bridges and other platform devices often work without a bound PCI driver.
        cout << dev.filename().string() << "  " << vendor << " " << id << "  " << type
             << "  " << (ec ? (ethernet || gpu ? "драйвер не назначен" : "—") : drv.filename().string())
             << (ethernet ? "  · сеть" : gpu ? "  · графика" : "") << '\n';
        if (auto pkg = recommendation(vendor, id, type)) packages.push_back(pkg);
    }
    if (incomplete) {
        cerr << "Список неполный. Установка прошивок пропущена.\n";
        return 1;
    }
    if (net) cout << "Состояние сетевой карты и прошивки — vitro-wifi diagnose\n";
    if (missing)
        cout << "Для проверки драйвера загрузите резервное ядро или изучите журнал командой sudo journalctl -k -b.\n";
    if (packages.empty()) {
        cout << "Для этих PCI-устройств нет рекомендаций по прошивкам.\n";
        return 0;
    }
    sort(packages.begin(), packages.end());
    packages.erase(unique(packages.begin(), packages.end()), packages.end());
    cout << "Возможные пакеты по модели PCI. Список сам по себе не означает, что прошивка отсутствует.\n";
    for (const auto& pkg : packages) cout << "  " << pkg << '\n';
    if (!install) {
        cout << "Если прошивка нужна, подключите интернет и выполните vitro-drivers --install.\n";
        return 0;
    }
    if (run({"sudo", "/usr/bin/apt-get", "-o", "APT::Update::Error-Mode=any",
             "-o", "Acquire::Retries=0", "-o", "Acquire::http::Timeout=10",
             "-o", "Acquire::https::Timeout=10", "update"})) {
        cerr << "Не удалось обновить индекс APT. Установка отменена. Проверьте сеть (vitro-wifi diagnose), дату и источники пакетов.\n";
        return 1;
    }
    Args cmd{"sudo", "/usr/bin/apt-get", "--no-remove", "install"};
    cmd.insert(cmd.end(), packages.begin(), packages.end());
    if (run(cmd)) {
        cerr << "Установка не завершена. Проверьте свободное место и наличие раздела non-free-firmware в источниках Debian.\n";
        return 1;
    }
    cout << "Пакеты проверены. Переподключите устройство. Изменения сеанса Live пропадут при перезагрузке.\n";
    return 0;
}
} // namespace vitro_pci

static int drivers(bool install) {
    return vitro_pci::inspect(install, "/sys/bus/pci/devices");
}
