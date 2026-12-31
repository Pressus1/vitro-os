// Standalone fixture tests. No real sudo or APT calls.
#include <algorithm>
#include <cassert>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>
#include <unistd.h>

namespace fs = std::filesystem;
using namespace std;
using Args = vector<string>;
static vector<Args> calls;
static size_t fail_at;

static int run(Args a) {
    calls.push_back(a);
    return calls.size() == fail_at;
}

#include "../../apps/native/drivers.hpp"

int main() {
    char name[] = "/tmp/vitro-pci.XXXXXX";
    assert(mkdtemp(name));
    const fs::path mock = name;
    auto device = [&](string slot, string vendor, string id, string cls) {
        auto dev = mock/slot;
        fs::create_directory(dev);
        ofstream(dev/"vendor") << vendor;
        ofstream(dev/"device") << id;
        ofstream(dev/"class") << cls;
    };
    (void)&drivers;
    using vitro_pci::inspect;
    assert(inspect(true, mock/"absent") == 1 && calls.empty());
    assert(inspect(true, mock) == 0 && calls.empty());
    device("0000:01:00.0", "0x10ec", "0x8139", "0x020000");
    assert(inspect(true, mock) == 0 && calls.empty());
    device("0000:01:00.1", "0x8086", "0x2725", "0x028000");
    device("0000:01:00.2", "0x8086", "0x2725", "0x028000");
    device("0000:01:00.3", "0x1002", "0x67df", "0x030000");
    device("0000:01:00.4", "0x10ec", "0x8168", "0x020000");
    assert(inspect(false, mock) == 0 && calls.empty());
    fail_at = 1;
    assert(inspect(true, mock) == 1 && calls.size() == 1);
    assert(calls[0].back() == "update");
    assert(find(calls[0].begin(), calls[0].end(), "APT::Update::Error-Mode=any") != calls[0].end());
    calls.clear();
    fail_at = 2;
    assert(inspect(true, mock) == 1 && calls.size() == 2);
    assert(calls[1] == Args({"sudo", "/usr/bin/apt-get", "--no-remove", "install",
                            "firmware-amd-graphics", "firmware-iwlwifi", "firmware-realtek"}));
    calls.clear();
    fail_at = 0;
    assert(inspect(true, mock) == 0 && calls.size() == 2);
    calls.clear();
    fs::remove(mock/"0000:01:00.4"/"class");
    assert(inspect(true, mock) == 1 && calls.empty());
    fs::remove_all(mock);
    cout << "PASS 8 PCI cases\n";
}
