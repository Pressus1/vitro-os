// Launched on demand. GTK handles .desktop field codes and launch contexts via GIO.
#include <gtk/gtk.h>
#include <algorithm>
#include <string>
#include <vector>
#include <filesystem>
using namespace std;
struct Action {
    string name,icon,cmd,keywords;
    GAppInfo* app=nullptr;
    bool searchOnly=false;
};
static vector<Action> actions;
static GtkWidget *grid,*searchBox,*windowUI,*footer;
static Action *first=nullptr;
static string folded(const string& s){
    auto text=g_utf8_casefold(s.c_str(),-1);
    string result=text;g_free(text);return result;
}
static void activate(Action* action){
    if(!action)return;
    GError *error=nullptr;
    if(action->app)g_app_info_launch(action->app,nullptr,nullptr,&error);
    else g_spawn_command_line_async(action->cmd.c_str(),&error);
    if(error){
        gtk_label_set_text(GTK_LABEL(footer),error->message);
        g_error_free(error);
    }else gtk_main_quit();
}
static void update(){
    auto query=folded(gtk_entry_get_text(GTK_ENTRY(searchBox)));
    gtk_container_foreach(GTK_CONTAINER(grid),[](GtkWidget* w,gpointer){gtk_widget_destroy(w);},nullptr);
    first=nullptr;
    int count=0;
    for(auto &a:actions){
        if(query.empty() && (a.app || a.searchOnly))continue;
        if(!query.empty() && folded(a.name+" "+a.keywords).find(query)==string::npos) continue;
        if(!first)first=&a;
        auto button=gtk_button_new();
        auto row=gtk_box_new(GTK_ORIENTATION_HORIZONTAL,10);
        auto icon=a.app?g_app_info_get_icon(a.app):nullptr;
        auto image=icon?gtk_image_new_from_gicon(icon,GTK_ICON_SIZE_LARGE_TOOLBAR):
            gtk_image_new_from_icon_name(a.icon.c_str(),GTK_ICON_SIZE_LARGE_TOOLBAR);
        gtk_box_pack_start(GTK_BOX(row),image,FALSE,FALSE,0);
        auto label=gtk_label_new(a.name.c_str());
        gtk_label_set_ellipsize(GTK_LABEL(label),PANGO_ELLIPSIZE_END);
        gtk_label_set_max_width_chars(GTK_LABEL(label),21);
        gtk_box_pack_start(GTK_BOX(row),label,FALSE,FALSE,0);
        gtk_container_add(GTK_CONTAINER(button),row);
        gtk_widget_set_tooltip_text(button,a.name.c_str());
        g_signal_connect(button,"clicked",G_CALLBACK(+[](GtkButton*,gpointer p){activate(static_cast<Action*>(p));}),&a);
        gtk_grid_attach(GTK_GRID(grid),button,count%2,count/2,1,1);
        ++count;
    }
    gtk_label_set_text(GTK_LABEL(footer),count?"Enter  открыть первое    ·    Esc  закрыть    ·    Super+G  сменить панель":"Ничего не найдено. Попробуйте другое название.");
    gtk_widget_show_all(grid);
}
int main(int argc,char **argv){
    gtk_init(&argc,&argv);
    bool quick=argc>1 && string(argv[1])=="quick";
    vector<Action> apps={
        {"Файлы","folder","vitro-files","files проводник"},
        {"Интернет","firefox-esr","firefox-esr","браузер firefox"},
        {"Программы","system-software-install","vitro-store","магазин установка deb appimage"},
        {"Локальный ИИ","processor","vitro-store model","gguf ai чат"},
        {"Терминал","utilities-terminal","xfce4-terminal","terminal консоль"},
        {"Заметки","accessories-text-editor","mousepad","текст редактор"},
        {"Поиск и навыки","system-search","vitro-lens","mcp линза"},
        {"Все приложения","view-app-grid","vitro-launcher","программы"},
        {"Настройки","preferences-system","vitro-menu quick","система управление"},
        {"Выключение","system-shutdown","vitro-power","перезагрузка питание выход"}
    };
    vector<Action> settings={
        {"Сети и Wi-Fi","network-wireless","vitro-wifi menu","интернет wifi сеть"},
        {"Звук и микрофон","audio-volume-high","pavucontrol","громкость аудио"},
        {"Экран","video-display","arandr","разрешение монитор"},
        {"Обои и эффекты","preferences-desktop-wallpaper","vitro-studio","стекло тема"},
        {"Сменить панель","preferences-desktop","vitro-session toggle","glass lite режим"},
        {"Не беспокоить","preferences-desktop-notification","vitro-skill run focus-mode","уведомления фокус"},
        {"Снимок области","applets-screenshooter","vitro-screenshot area","скриншот"},
        {"Задачи и память","utilities-system-monitor","xfce4-terminal -x htop","процессы озу ram"},
        {"Обновления","system-software-update","xfce4-terminal --hold -x vitro-update","пакеты"},
        {"Драйверы","computer","xfce4-terminal --hold -x vitro-drivers","оборудование"},
        {"Заблокировать","system-lock-screen","vitro-lock","пароль"},
        {"Выключение","system-shutdown","vitro-power","питание выход"}
    };
    actions=quick?settings:apps;
    for(auto a:quick?apps:settings){
        if(a.name=="Выключение")continue;
        a.searchOnly=true;actions.push_back(a);
    }
    auto list=g_app_info_get_all();
    for(auto it=list;it;it=it->next){
        auto app=G_APP_INFO(it->data);
        if(!g_app_info_should_show(app))continue;
        auto name=g_app_info_get_display_name(app);
        auto executable=g_app_info_get_executable(app);
        if(name && executable)actions.push_back({name,"application-x-executable","",executable,app});
    }
    windowUI=gtk_window_new(GTK_WINDOW_TOPLEVEL);
    auto win=GTK_WINDOW(windowUI);
    gtk_window_set_title(win,quick?"Быстрые настройки":"Меню Vitro");
    gtk_window_set_decorated(win,FALSE);
    gtk_window_set_position(win,GTK_WIN_POS_CENTER_ALWAYS);
    auto display=gdk_display_get_default();
    auto monitor=gdk_display_get_monitor_at_point(display,0,0);
    GdkRectangle area{0,0,800,600};
    if(monitor)gdk_monitor_get_workarea(monitor,&area);
    gtk_window_set_default_size(win,min(550,area.width-12),min(quick?530:470,area.height-16));
    auto css=gtk_css_provider_new();
    gtk_css_provider_load_from_data(css,R"(
    window {background:#17191c;color:#f5efe5;border:1px solid #736146;}
    button,entry {background-image:none;background-color:#24272c;color:#f4f0e9;border:1px solid #34383d;border-radius:10px;padding:11px;box-shadow:none;}
    button:hover,button:focus {background-color:#324841;border-color:#76ceba;}
    entry:focus {border-color:#e4bb82;}
    )",-1,nullptr);
    gtk_style_context_add_provider_for_screen(gdk_screen_get_default(),GTK_STYLE_PROVIDER(css),GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
    auto box=gtk_box_new(GTK_ORIENTATION_VERTICAL,12);gtk_container_set_border_width(GTK_CONTAINER(box),18);
    gtk_container_add(GTK_CONTAINER(win),box);
    auto head=gtk_box_new(GTK_ORIENTATION_HORIZONTAL,8);
    auto title=gtk_label_new(nullptr);
    gtk_label_set_markup(GTK_LABEL(title),quick?"<big><b>Быстрые настройки</b></big>":"<big><b>Vitro</b>   ·   Приложения</big>");
    gtk_box_pack_start(GTK_BOX(head),title,FALSE,FALSE,0);
    auto close=gtk_button_new_with_label("Закрыть");
    g_signal_connect(close,"clicked",G_CALLBACK(gtk_main_quit),nullptr);
    gtk_box_pack_end(GTK_BOX(head),close,FALSE,FALSE,0);
    gtk_box_pack_start(GTK_BOX(box),head,FALSE,FALSE,0);
    searchBox=gtk_search_entry_new();
    gtk_entry_set_placeholder_text(GTK_ENTRY(searchBox),"Найти приложение или настройку");
    gtk_box_pack_start(GTK_BOX(box),searchBox,FALSE,FALSE,0);
    grid=gtk_grid_new();gtk_grid_set_column_homogeneous(GTK_GRID(grid),TRUE);
    gtk_grid_set_row_spacing(GTK_GRID(grid),6);gtk_grid_set_column_spacing(GTK_GRID(grid),8);
    auto scroll=gtk_scrolled_window_new(nullptr,nullptr);
    gtk_scrolled_window_set_policy(GTK_SCROLLED_WINDOW(scroll),GTK_POLICY_NEVER,GTK_POLICY_AUTOMATIC);
    gtk_container_add(GTK_CONTAINER(scroll),grid);
    gtk_box_pack_start(GTK_BOX(box),scroll,TRUE,TRUE,0);
    footer=gtk_label_new("");gtk_label_set_line_wrap(GTK_LABEL(footer),TRUE);
    gtk_box_pack_end(GTK_BOX(box),footer,FALSE,FALSE,0);
    g_signal_connect(searchBox,"changed",G_CALLBACK(+[](GtkEditable*,gpointer){update();}),nullptr);
    g_signal_connect(searchBox,"activate",G_CALLBACK(+[](GtkEntry*,gpointer){activate(first);}),nullptr);
    g_signal_connect(win,"key-press-event",G_CALLBACK(+[](GtkWidget*,GdkEventKey* e,gpointer)->gboolean{
        if(e->keyval!=GDK_KEY_Escape)return FALSE;
        gtk_main_quit();return TRUE;
    }),nullptr);
    g_signal_connect(win,"destroy",G_CALLBACK(gtk_main_quit),nullptr);
    g_signal_connect(win,"focus-out-event",G_CALLBACK(+[](GtkWidget*,GdkEvent*,gpointer)->gboolean{gtk_main_quit();return FALSE;}),nullptr);
    update();gtk_widget_show_all(windowUI);gtk_widget_grab_focus(searchBox);
    gtk_main();g_list_free_full(list,g_object_unref);return 0;
}
