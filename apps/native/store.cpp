#include <gtk/gtk.h>
#include <filesystem>
#include <iostream>
#include <fstream>
#include <regex>
#include <sstream>
#include <algorithm>
#include <vector>
#include <sys/wait.h>
#include <unistd.h>
namespace fs = std::filesystem;
using namespace std;
using Args = vector<string>;

static int run(Args a, bool background=false) {
    cout.flush();
    pid_t pid = fork();
    if (pid < 0) return 1;
    if (!pid) {
        vector<char*> av;
        for (auto &s : a) av.push_back(s.data());
        av.push_back(nullptr);
        execvp(av[0], av.data());
        perror(av[0]);
        _exit(127);
    }
    if (background) return 0;
    int status;
    while (waitpid(pid, &status, 0) < 0) if (errno != EINTR) return 1;
    return WIFEXITED(status) ? WEXITSTATUS(status) : 1;
}

static int open_file(const fs::path& input) {
    auto path = fs::absolute(input);
    string ext = path.extension();
    for (char &c : ext) c = g_ascii_tolower(c);
    bool deb = ext == ".deb";
    if ((!deb && ext != ".appimage") || !fs::is_regular_file(path)) return 2;
    auto question=gtk_message_dialog_new(nullptr,GTK_DIALOG_MODAL,GTK_MESSAGE_WARNING,
        GTK_BUTTONS_NONE,"%s",deb ? "Установить пакет с правами администратора?" :
                                    "Запустить приложение с правами пользователя?");
    gtk_message_dialog_format_secondary_text(GTK_MESSAGE_DIALOG(question),
        "%s\n\nПродолжайте, только если доверяете источнику файла.", path.c_str());
    gtk_dialog_add_buttons(GTK_DIALOG(question),"Отмена",GTK_RESPONSE_CANCEL,
        deb ? "Установить" : "Запустить",GTK_RESPONSE_ACCEPT,nullptr);
    auto result=gtk_dialog_run(GTK_DIALOG(question));
    gtk_widget_destroy(question);
    if (result != GTK_RESPONSE_ACCEPT) return 0;
    if (deb) return run({"xfce4-terminal","--hold","-x","vitro-store","deb",path.string()});
    // Modern type 2 runtimes can extract to a temporary directory without fusermount.
    fs::permissions(path, fs::perms::owner_exec, fs::perm_options::add);
    return run({"xfce4-terminal","--hold","-x",path.string(),"--appimage-extract-and-run"});
}

static int apt(string package) {
    if (!regex_match(package,regex("[a-z0-9][a-z0-9+.-]+"))) {
        cerr << "Введите имя пакета Debian, например telegram-desktop.\n";
        return 2;
    }
    if (run({"sudo","/usr/bin/apt-get","update"})) return 1;
    return run({"sudo","/usr/bin/apt-get","--no-remove","install",package});
}

static int drivers(bool install) {

    Args packages;
    if (!fs::is_directory("/sys/bus/pci/devices")) { cerr << "PCI недоступна.\n"; return 1; }
    for (auto &device : fs::directory_iterator("/sys/bus/pci/devices")) {
        string vendor, type;
        ifstream(device.path()/"vendor") >> vendor;
        ifstream(device.path()/"class") >> type;
        error_code ec;
        auto drv = fs::read_symlink(device.path()/"driver",ec);
        cout << device.path().filename().string() << "  " << vendor << "  " << type
             << "  " << (ec ? "—" : drv.filename().string()) << endl;
        if (type.rfind("0x03",0)==0 && vendor=="0x1002") packages.push_back("firmware-amd-graphics");
        if (type.rfind("0x0280",0)==0 && vendor=="0x8086") packages.push_back("firmware-iwlwifi");
        if (type.rfind("0x02",0)==0 && vendor=="0x10ec") packages.push_back("firmware-realtek");
    }
    if (packages.empty()) { cout << "Нет рекомендаций по прошивкам для этих PCI-устройств.\n"; return 0; }
    Args cmd{"sudo","/usr/bin/apt-get","--no-remove","install"};
    cout << "Рекомендованные прошивки по типу устройства и производителю:\n";
    for (auto &pkg : packages) { cout << pkg << endl; cmd.push_back(pkg); }
    if (!install) return 0;
    if (run({"sudo","/usr/bin/apt-get","update"})) return 1;
    return run(cmd);
}

static GtkWidget *entry,*results,*hint;
static unsigned requestId=0;

static void suggest(GtkEditable* editable, gpointer) {
    string term=gtk_entry_get_text(GTK_ENTRY(editable));
    ++requestId;
    gtk_combo_box_text_remove_all(GTK_COMBO_BOX_TEXT(results));
    gtk_widget_hide(results);
    if(term.size()<2 || !regex_match(term,regex("[a-z0-9][a-z0-9+.-]*"))) {
        gtk_label_set_text(GTK_LABEL(hint),"Введите начало имени или обновите список пакетов.");
        return;
    }
    // Debounce input. Never refresh the remote index while typing.
    g_timeout_add(230, +[](gpointer data)->gboolean {
        if(GPOINTER_TO_UINT(data)!=requestId)return G_SOURCE_REMOVE;
        GError *error=nullptr;
        auto job=g_subprocess_new(G_SUBPROCESS_FLAGS_STDOUT_PIPE,&error,"apt-cache","pkgnames",
            gtk_entry_get_text(GTK_ENTRY(entry)),nullptr);
        if(!job){gtk_label_set_text(GTK_LABEL(hint),error->message);g_error_free(error);return G_SOURCE_REMOVE;}
        g_subprocess_communicate_utf8_async(job,nullptr,nullptr,+[](GObject* obj,GAsyncResult* res,gpointer cookie){
            gchar* out=nullptr;
            auto ok=g_subprocess_communicate_utf8_finish(G_SUBPROCESS(obj),res,&out,nullptr,nullptr);
            if(GPOINTER_TO_UINT(cookie)==requestId){
                vector<string> names;
                if(ok && out){
                    istringstream input(out);
                    string word;
                    while(input>>word)names.push_back(word);
                }
                sort(names.begin(),names.end());
                for(size_t i=0;i<min(size_t(40),names.size());++i)
                    gtk_combo_box_text_append_text(GTK_COMBO_BOX_TEXT(results),names[i].c_str());
                gtk_widget_set_visible(results,!names.empty());
                gtk_label_set_text(GTK_LABEL(hint),names.empty()?"Нет совпадений в кэше. Обновите список пакетов.":"Выберите пакет из списка или введите точное имя.");
            }
            g_free(out);
        },data);
        g_object_unref(job);
        return G_SOURCE_REMOVE;
    },GUINT_TO_POINTER(requestId));
}

static void choose(GtkComboBoxText* combo, gpointer) {
    auto name=gtk_combo_box_text_get_active_text(combo);
    if(!name)return;
    gtk_entry_set_text(GTK_ENTRY(entry),name);
    g_free(name);
}

static void launch(GtkButton*, gpointer data) {
    string action = static_cast<const char*>(data);
    Args cmd{"xfce4-terminal","--hold","-x","vitro-store",action};
    if (action=="chat" || action=="file") {
        auto dialog = gtk_file_chooser_dialog_new(action=="chat" ? "Выберите локальную модель GGUF" : "Открыть программу", nullptr,
            GTK_FILE_CHOOSER_ACTION_OPEN, "Отмена", GTK_RESPONSE_CANCEL, "Открыть", GTK_RESPONSE_ACCEPT, nullptr);
        auto filter=gtk_file_filter_new();
        if (action=="chat") gtk_file_filter_add_pattern(filter,"*.gguf");
        else {
            gtk_file_filter_add_pattern(filter,"*.deb");
            gtk_file_filter_add_pattern(filter,"*.AppImage");
            gtk_file_filter_add_pattern(filter,"*.appimage");
        }
        gtk_file_chooser_add_filter(GTK_FILE_CHOOSER(dialog),filter);
        if (gtk_dialog_run(GTK_DIALOG(dialog))==GTK_RESPONSE_ACCEPT) {
            auto path=gtk_file_chooser_get_filename(GTK_FILE_CHOOSER(dialog));
            if (action=="chat") run({"xfce4-terminal","--hold","-x","vitro-ai","--model",path},true);
            else run({"vitro-store","open",path},true);
            g_free(path);
        }
        gtk_widget_destroy(dialog);
        return;
    }
    if (action=="install" || action=="search") cmd.push_back(gtk_entry_get_text(GTK_ENTRY(entry)));
    run(cmd,true);
}
static int gui(int argc, char **argv) {
    gtk_init(&argc,&argv);
    auto win=gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(win),"Vitro · Программы");
    gtk_window_set_position(GTK_WINDOW(win),GTK_WIN_POS_CENTER);
    gtk_window_set_default_size(GTK_WINDOW(win),540,-1);
    gtk_container_set_border_width(GTK_CONTAINER(win),24);
    auto box=gtk_box_new(GTK_ORIENTATION_VERTICAL,9);
    gtk_container_add(GTK_CONTAINER(win),box);
    auto add=[&](GtkWidget* w){gtk_box_pack_start(GTK_BOX(box),w,FALSE,FALSE,0);};
    auto button=[&](const char* title,const char* action){
        auto b=gtk_button_new_with_label(title);
        g_signal_connect(b,"clicked",G_CALLBACK(launch),const_cast<char*>(action));
        add(b);
    };
    auto title=gtk_label_new(nullptr);
    gtk_label_set_markup(GTK_LABEL(title),"<span size='x-large' weight='bold'>Программы Vitro</span>");
    add(title);
    add(gtk_label_new("В Live-сеансе установки исчезнут после перезагрузки."));
    button("Открыть файл .deb или .AppImage","file");
    button("Открыть локальную модель GGUF","chat");
    entry=gtk_entry_new();
    gtk_entry_set_placeholder_text(GTK_ENTRY(entry),"Название пакета Debian, например vlc");
    add(entry);
    results=gtk_combo_box_text_new();
    gtk_widget_set_no_show_all(results,TRUE);
    add(results);
    hint=gtk_label_new("Введите начало имени или обновите список пакетов.");
    add(hint);
    g_signal_connect(entry,"changed",G_CALLBACK(suggest),nullptr);
    g_signal_connect(results,"changed",G_CALLBACK(choose),nullptr);
    button("Обновить список пакетов","refresh");
    button("Установить по точному имени","install");
    button("Проверить оборудование и драйверы","drivers");
    button("Установить рекомендованные прошивки","firmware");
    button("Проверить обновления системы","check");
    button("Обновить систему","update");
    g_signal_connect(win,"destroy",G_CALLBACK(gtk_main_quit),nullptr);
    gtk_widget_show_all(win);
    gtk_main();
    return 0;
}

int main(int argc,char **argv) try {
    string app=fs::path(argv[0]).filename();
    string action = argc>1 ? argv[1] : "";
    if (app=="xdg-open") {
        error_code ec;
        if (argc==2 && fs::exists(argv[1],ec)) {
            string ext=fs::path(argv[1]).extension();
            for (char &c : ext) c=g_ascii_tolower(c);
            if (ext==".deb" || ext==".appimage") {
                fs::path path(argv[1]);
                gtk_init(&argc,&argv);
                return open_file(path);
            }
            // Let GIO read the MIME database even on a minimal Live system without file(1).
            auto file=g_file_new_for_path(argv[1]);
            auto uri=g_file_get_uri(file);
            auto opened=g_app_info_launch_default_for_uri(uri,nullptr,nullptr);
            g_free(uri);
            if(opened){g_object_unref(file);return 0;}
            gtk_init(&argc,&argv);
            auto picker=gtk_app_chooser_dialog_new(nullptr,GTK_DIALOG_MODAL,file);
            if(gtk_dialog_run(GTK_DIALOG(picker))==GTK_RESPONSE_OK) {
                auto selected=gtk_app_chooser_get_app_info(GTK_APP_CHOOSER(picker));
                if(selected){
                    GList files{file,nullptr,nullptr};
                    opened=g_app_info_launch(selected,&files,nullptr,nullptr);
                    g_object_unref(selected);
                }
            }
            gtk_widget_destroy(picker);
            g_object_unref(file);
            return opened?0:1;
        }
        execv("/usr/bin/xdg-open",argv);
        return 1;
    }
    if (app=="vitro-update") action=action=="--apply" ? "update" : "check";
    if (app=="vitro-drivers") action=action=="--install" ? "firmware" : "drivers";
    if (action.empty()) return gui(argc,argv);
    if (action=="model") {
        gtk_init(&argc,&argv);
        launch(nullptr,const_cast<char*>("chat"));
        return 0;
    }
    if (action=="open" && argc==3) {
        fs::path path(argv[2]);
        gtk_init(&argc,&argv);
        return open_file(path);
    }
    if (action=="deb" && argc==3) {
        auto path=fs::absolute(argv[2]);
        if (path.extension()!=".deb" || !fs::is_regular_file(path)) return 2;
        if (run({"dpkg-deb","--info",path.string()})) return 1;
        if (run({"sudo","/usr/bin/apt-get","update"}))
            cerr << "Нет свежего индекса. Проверяю локальные зависимости.\n";
        return run({"sudo","/usr/bin/apt-get","--no-remove","install",path.string()});
    }
    if (action=="chat") return run({"vitro-ai"});
    if (action=="install" && argc==3) return apt(argv[2]);
    if (action=="search" && argc==3 && *argv[2]) {
        if (run({"sudo","/usr/bin/apt-get","update"})) return 1;
        return run({"apt-cache","search","--names-only","--",argv[2]});
    }
    if (action=="refresh") return run({"sudo","/usr/bin/apt-get","update"});
    if (action=="drivers" || action=="firmware") return drivers(action=="firmware");
    if (action=="update" || action=="check") {
        if (run({"sudo","/usr/bin/apt-get","update"})) return 1;
        if (action=="check") return run({"apt","list","--upgradable"});
        return run({"sudo","/usr/bin/apt-get","--no-remove","upgrade"});
    }
    cerr << "vitro-store [open FILE|chat|install NAME|search NAME|drivers|firmware|check|update]\n";
    return 2;
} catch(const exception &e) { cerr << e.what() << endl; return 1; }
