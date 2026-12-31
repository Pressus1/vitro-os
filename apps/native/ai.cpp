#include <algorithm>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <sched.h>
#include <string>
#include <unistd.h>
#include <vector>
using namespace std;

int main(int argc, char **argv) {
    cpu_set_t allowed;
    int cores = sched_getaffinity(0, sizeof allowed, &allowed) == 0 ?
        CPU_COUNT(&allowed) : max(1L, sysconf(_SC_NPROCESSORS_ONLN));
    long available = 0;
    string key, rest;
    ifstream mem("/proc/meminfo");
    while (mem >> key) {
        if (key == "MemAvailable:") { mem >> available; break; }
        getline(mem, rest);
    }
    available /= 1024;
    int ctx = available < 1800 ? 512 : available < 4000 ? 1024 : 2048;
    string model = string(getenv("HOME") ? getenv("HOME") : ".") + "/Models/default.gguf";
    int threads = cores, i = 1;
    bool dry = false, portable = false;
    for (; i < argc; ++i) {
        string arg = argv[i];
        if (arg == "--") { ++i; break; }
        if (arg == "--status") dry = true;
        else if (arg == "--portable") portable = true;
        else if (arg == "--model" && i+1 < argc) model = argv[++i];
        else if (arg == "--threads" && i+1 < argc) {
            char *end;
            long n = strtol(argv[++i], &end, 10);
            if (*end || n < 1 || n > cores) return 2;
            threads = n;
        } else {
            cout << "vitro-ai [--status] [--model file.gguf] [--threads N] [--portable] [-- llama-cli options]\n";
            return arg == "--help" ? 0 : 2;
        }
    }
    bool fast = !portable && __builtin_cpu_supports("avx2") && __builtin_cpu_supports("fma")
        && __builtin_cpu_supports("f16c") && __builtin_cpu_supports("bmi2")
        && __builtin_cpu_supports("sse4.2");
    string engine = string("/usr/lib/vitro/llama-") + (fast ? "avx2" : "portable");
    cout << "CPU " << threads << "/" << cores << " · " << engine
         << " · доступно " << available << " МиБ · контекст " << ctx << endl;
    if (dry) return 0;
    error_code ec;
    auto size = filesystem::file_size(model, ec);
    if (ec || !filesystem::is_regular_file(model,ec)) { cerr << "Нет модели " << model << ". Выберите файл GGUF через Super+A или укажите --model." << endl; return 1; }
    if (available > 0 && available < 480 && long(size >> 20) + 160 > available) {
        cerr << "Недостаточно памяти. Доступно " << available << " МиБ. Выберите модель меньше "
             << max(0L,available-160) << " МиБ или закройте приложения.\n";
        return 3;
    }
    if (available < long(size >> 20) + 200)
        cerr << "Мало памяти. Закройте другие программы или выберите меньшую модель.\n";
    string t = to_string(threads);
    setenv("OMP_NUM_THREADS", t.c_str(), 1);
    setenv("OPENBLAS_NUM_THREADS", "1", 1);
    setenv("MALLOC_ARENA_MAX", "2", 1);
    vector<string> args{engine, "-m", model, "-t", t, "-tb", t, "-c", to_string(ctx),
        "-b", "64", "-ub", "32", "--no-warmup"};
    if (i == argc) args.push_back("-cnv");
    for (; i < argc; ++i) args.emplace_back(argv[i]);
    vector<char*> av;
    for (auto &s: args) av.push_back(s.data());
    av.push_back(nullptr);
    execv(av[0], av.data());
    perror("llama-cli");
    return 1;
}
