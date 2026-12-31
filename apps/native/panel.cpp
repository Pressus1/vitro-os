// Vitro panel. Window changes arrive as EWMH events, keyboard changes via XKB.
#include <X11/Xlib.h>
#include <X11/Xatom.h>
#include <X11/Xutil.h>
#include <X11/XKBlib.h>
#include <cairo/cairo-xlib.h>
#include <algorithm>
#include <chrono>
#include <csignal>
#include <ctime>
#include <fstream>
#include <map>
#include <poll.h>
#include <cerrno>
#include <set>
#include <fcntl.h>
#include <unistd.h>
#include <vector>
#include <string>
#include <glib.h>
using namespace std;
using Clock=chrono::steady_clock;
constexpr int H=48;
Display *d;
Window root,panel;
int width,height,mouse=-1,group=0;
long used=0;
string timeText;
struct Item {int x,w; string label,command; Window id; bool active;};
vector<Item> items;
vector<Item> drawn;
int oldMouse=-1;
cairo_surface_t *target=nullptr;
void invalidate(){
    if(target)cairo_surface_destroy(target);
    target=nullptr;
    drawn.clear();
}
map<string,Atom> atoms;
Atom atom(const string& name){
    auto &id=atoms[name];
    if(!id) id=XInternAtom(d,name.c_str(),False);
    return id;
}
vector<unsigned long> prop(Window win,const char* key){
    Atom type; int fmt; unsigned long n,left; unsigned char* bytes=nullptr;
    vector<unsigned long> v;
    if(XGetWindowProperty(d,win,atom(key),0,4096,False,AnyPropertyType,&type,&fmt,&n,&left,&bytes)==Success && fmt==32 && n){
        auto start=reinterpret_cast<unsigned long*>(bytes);
        v.assign(start,start+n);
    }
    if(bytes) XFree(bytes);
    return v;
}
unsigned long first(Window win,const char *key){
    auto values=prop(win,key);
    return values.empty()?0:values.front();
}
string title(Window win){
    Atom type; int fmt; unsigned long n,left; unsigned char* data=nullptr;
    string s;
    if(XGetWindowProperty(d,win,atom("_NET_WM_NAME"),0,256,False,AnyPropertyType,&type,&fmt,&n,&left,&data)==Success && fmt==8 && n){
        auto valid=g_utf8_make_valid(reinterpret_cast<char*>(data),n);
        s=valid; g_free(valid);
    }
    if(data) XFree(data);
    return s.empty()?"Окно":s;
}
void setProperty(const char* key, Atom type, vector<unsigned long> values){
    XChangeProperty(d,panel,atom(key),type,32,PropModeReplace,
        reinterpret_cast<unsigned char*>(values.data()),values.size());
}
void message(Window win,const char* key,long a,long b){
    XEvent event{};
    auto &m=event.xclient;
    m.type=ClientMessage; m.window=win; m.message_type=atom(key); m.format=32;
    m.data.l[0]=a; m.data.l[1]=b;
    XSendEvent(d,root,False,SubstructureRedirectMask|SubstructureNotifyMask,&event);
}
void geometry(){
    invalidate();
    XWindowAttributes attr{};
    XGetWindowAttributes(d,root,&attr);
    width=attr.width; height=attr.height;
    XSizeHints hints{};
    hints.flags=USPosition|USSize|PMinSize|PMaxSize;
    hints.x=0;hints.y=height-H;
    hints.width=hints.min_width=hints.max_width=width;
    hints.height=hints.min_height=hints.max_height=H;
    XSetWMNormalHints(d,panel,&hints);
    XMoveResizeWindow(d,panel,0,height-H,width,H);
    setProperty("_NET_WM_STRUT",XA_CARDINAL,{0,0,0,H});
    setProperty("_NET_WM_STRUT_PARTIAL",XA_CARDINAL,{0,0,0,H,0,0,0,0,0,0,0,(unsigned long)width-1});
}
void launch(const string& cmd){
    // Parse only constant launch strings, never X11 titles or file names.
    GError *error=nullptr;
    if(!g_spawn_command_line_async(cmd.c_str(),&error)){
        g_warning("Не удалось запустить %s: %s",cmd.c_str(),error->message);
        g_error_free(error);
        g_spawn_command_line_async("notify-send Vitro 'Не удалось открыть приложение. Проверьте установку через Super+A.'",nullptr);
    }
}
void layout(){
    items.clear();
    int x=8;
    auto add=[&](int size,string label,string cmd){
        items.push_back({x,size,label,cmd,0,false}); x+=size+4;
    };
    add(96,"◆  Vitro","vitro-menu");
    add(74,"Файлы","vitro-files");
    if(width>=800) add(86,"Браузер","firefox-esr");
    if(width>=980) add(112,"Программы","vitro-store");
    if(width>=1160) add(102,"Терминал","xfce4-terminal");
    int left=x+6;
    int right=width-8;
    auto end=[&](int size,string label,string cmd){
        right-=size+4; x=right; add(size,label,cmd);
    };
    end(60,"Выкл","vitro-power");
    end(width>=1000?136:65,timeText,"vitro-menu quick");
    end(46,group?"RU":"EN","layout");
    if(width>=720) end(62,"Звук","pavucontrol");
    if(width>=850) end(62,"Сеть","vitro-wifi menu");
    if(width>=1280) end(102,to_string(used)+" МиБ","xfce4-terminal -x htop");
    if(width>=660) end(52,"ИИ","vitro-store model");
    auto current=first(root,"_NET_CURRENT_DESKTOP");
    auto active=first(root,"_NET_ACTIVE_WINDOW");
    vector<Window> visible;
    for(auto win:prop(root,"_NET_CLIENT_LIST")){
        if(win==panel) continue;
        XSelectInput(d,win,PropertyChangeMask);
        auto desk=first(win,"_NET_WM_DESKTOP");
        if(desk!=current && desk!=0xffffffffUL) continue;
        auto state=prop(win,"_NET_WM_STATE");
        if(find(state.begin(),state.end(),atom("_NET_WM_STATE_SKIP_TASKBAR"))!=state.end()) continue;
        auto type=first(win,"_NET_WM_WINDOW_TYPE");
        if(type!=atom("_NET_WM_WINDOW_TYPE_DOCK") && type!=atom("_NET_WM_WINDOW_TYPE_DESKTOP")) visible.push_back(win);
    }
    int size=min(210,(right-left-4)/max(1,int(visible.size())));
    if(size<50 && !visible.empty()){
        x=left;add(max(32,right-left-6),"Окна","rofi -show window");
    } else for(auto win:visible){
        items.push_back({left,size-4,title(win),"",win,win==active});
        left+=size;
    }
}
void paint(){
    if(!target)target=cairo_xlib_surface_create(d,panel,DefaultVisual(d,DefaultScreen(d)),width,H);
    auto c=cairo_create(target);
    auto color=[&](int rgb){cairo_set_source_rgb(c,(rgb>>16)/255.,((rgb>>8)&255)/255.,(rgb&255)/255.);};
    // Buffer only the damaged bounds. A pointer moving within a pill costs no X drawing.
    vector<bool> dirty(items.size(),true);
    if(drawn.size()==items.size()){
        bool partial=true;
        for(size_t i=0;i<items.size();i++){
            auto &a=items[i], &b=drawn[i];
            if(a.x!=b.x || a.w!=b.w){partial=false;break;}
            auto hover=[&](int pos){return pos>=a.x && pos<a.x+a.w;};
            dirty[i]=a.label!=b.label || a.id!=b.id || a.active!=b.active || hover(mouse)!=hover(oldMouse);
            if(dirty[i])cairo_rectangle(c,a.x-1,1,a.w+2,H-1);
        }
        if(partial)cairo_clip(c);
        else{cairo_new_path(c);fill(dirty.begin(),dirty.end(),true);}
    }
    cairo_push_group(c);color(0x121418);cairo_paint(c);
    color(0x45413c);cairo_rectangle(c,0,0,width,1);cairo_fill(c);
    for(size_t index=0;index<items.size();++index){
        if(!dirty[index])continue;
        const auto &item=items[index];
        bool over=mouse>=item.x && mouse<item.x+item.w;
        bool logo=item.x==8;
        color(logo? (over?0xffdda3:0xf2c88a):over?0x30363c:item.active?0x1d4843:item.id?0x27292d:0x121418);
        cairo_set_line_width(c,34);cairo_set_line_cap(c,CAIRO_LINE_CAP_ROUND);
        cairo_move_to(c,item.x+17,24);cairo_line_to(c,item.x+item.w-17,24);cairo_stroke(c);
        cairo_save(c);cairo_rectangle(c,item.x+4,0,item.w-8,H);cairo_clip(c);
        color(logo?0x241d14:item.active||item.label=="ИИ"?0x80e5cd:0xf1ede6);
        cairo_select_font_face(c,"DejaVu Sans",CAIRO_FONT_SLANT_NORMAL,logo?CAIRO_FONT_WEIGHT_BOLD:CAIRO_FONT_WEIGHT_NORMAL);
        cairo_set_font_size(c,logo?15:13);
        cairo_text_extents_t ext; cairo_text_extents(c,item.label.c_str(),&ext);
        cairo_move_to(c,item.x+max(8.,(item.w-ext.x_advance)/2),29);
        cairo_show_text(c,item.label.c_str());cairo_restore(c);
    }
    cairo_pop_group_to_source(c);cairo_paint(c);cairo_destroy(c);XFlush(d);
    drawn=items;oldMouse=mouse;
}
void click(int x,int button){
    for(auto &item:items) if(x>=item.x && x<item.x+item.w){
        if(item.id){
            if(button==2) message(item.id,"_NET_CLOSE_WINDOW",CurrentTime,2);
            else if(item.active) XIconifyWindow(d,item.id,DefaultScreen(d));
            else message(item.id,"_NET_ACTIVE_WINDOW",2,CurrentTime);
        } else if(item.command=="layout") XkbLockGroup(d,XkbUseCoreKbd,group?0:1);
        else if(item.command=="pavucontrol" && button!=1)
            launch(button==4?"vitro-volume up":button==5?"vitro-volume down":"vitro-volume mute");
        else if(button==1) launch(item.command);
        else if(button==3) launch("vitro-menu quick");
        return;
    }
    if(button==1)message(root,"_NET_SHOWING_DESKTOP",!first(root,"_NET_SHOWING_DESKTOP"),0);
    if(button==3)launch("vitro-menu quick");
}
void telemetry(){
    ifstream in("/proc/meminfo");
    string key,unit; long total=0,kb;
    while(in>>key>>kb>>unit){
        if(key=="MemTotal:") total=kb;
        if(key=="MemAvailable:"){used=(total-kb)/1024;break;}
    }
    time_t now=time(nullptr);
    char buf[64]; strftime(buf,sizeof buf,width>=1000?"%d.%m   %H:%M":"%H:%M",localtime(&now));
    timeText=buf;
}
int main(){
    d=XOpenDisplay(nullptr);if(!d)return 1;
    signal(SIGCHLD,SIG_IGN);
    XSetErrorHandler([](Display*,XErrorEvent*){return 0;}); // clients may exit during enumeration
    root=DefaultRootWindow(d);
    panel=XCreateSimpleWindow(d,root,0,0,1,H,0,0,0x121418);
    XStoreName(d,panel,"Vitro Panel");
    XWMHints wm{};wm.flags=InputHint;wm.input=False;XSetWMHints(d,panel,&wm);
    char name[]="vitro-panel",cls[]="VitroPanel";
    XClassHint classHint{name,cls};XSetClassHint(d,panel,&classHint);
    setProperty("_NET_WM_WINDOW_TYPE",XA_ATOM,{atom("_NET_WM_WINDOW_TYPE_DOCK")});
    setProperty("_NET_WM_DESKTOP",XA_CARDINAL,{0xffffffffUL});
    setProperty("_NET_WM_STATE",XA_ATOM,{atom("_NET_WM_STATE_ABOVE"),atom("_NET_WM_STATE_SKIP_TASKBAR")});
    XSelectInput(d,panel,ExposureMask|ButtonPressMask|PointerMotionMask|LeaveWindowMask);
    XSelectInput(d,root,PropertyChangeMask|StructureNotifyMask);
    int opcode,xkb=-1,err,major=XkbMajorVersion,minor=XkbMinorVersion;
    if(XkbQueryExtension(d,&opcode,&xkb,&err,&major,&minor))
        XkbSelectEventDetails(d,XkbUseCoreKbd,XkbStateNotify,XkbGroupStateMask,XkbGroupStateMask);
    XkbStateRec state{};
    if(XkbGetState(d,XkbUseCoreKbd,&state)==Success)group=state.group;
    geometry();XMapRaised(d,panel);
    pollfd fd{ConnectionNumber(d),POLLIN,0};
    auto next=Clock::now(),namesDue=next;
    set<Window> changed;
    auto hovered=[](int pos){
        for(const auto &i:items)if(pos>=i.x && pos<i.x+i.w)return i.x;
        return -1;
    };
    bool firstFrame=true;
    for(;;){
        bool refresh=firstFrame,redraw=false;
        firstFrame=false;
        for(int batch=0;batch<128 && XPending(d);++batch){
            XEvent e;XNextEvent(d,&e);
            if(e.type==ButtonPress)click(e.xbutton.x,e.xbutton.button);
            if(e.type==MotionNotify||e.type==LeaveNotify){
                mouse=e.type==LeaveNotify?-1:e.xmotion.x;
                redraw|=hovered(mouse)!=hovered(oldMouse);
            }
            if(e.type==Expose){drawn.clear();redraw=true;}
            if(e.type==ConfigureNotify && e.xconfigure.window==root){geometry();next=Clock::now();refresh=true;}
            if(e.type==xkb){XkbStateRec state{};XkbGetState(d,XkbUseCoreKbd,&state);group=state.group;refresh=true;}
            if(e.type==PropertyNotify){
                Atom a=e.xproperty.atom;
                if(a==atom("_NET_WM_NAME"))changed.insert(e.xproperty.window);
                if(a==atom("_NET_ACTIVE_WINDOW")||a==atom("_NET_CLIENT_LIST")||a==atom("_NET_CURRENT_DESKTOP")||
                   a==atom("_NET_WM_STATE")||a==atom("_NET_WM_DESKTOP"))refresh=true;
            }
        }
        auto now=Clock::now();
        if(now>=next){
            auto last=used;auto stamp=timeText;telemetry();
            if(last!=used||stamp!=timeText){
                for(auto &item:items){
                    if(item.command=="vitro-menu quick"){item.label=timeText;redraw|=stamp!=timeText;}
                    if(item.command=="xfce4-terminal -x htop"){item.label=to_string(used)+" МиБ";redraw|=last!=used;}
                }
            }
            next=now+chrono::seconds(width>=1280?10:1+59-time(nullptr)%60);
        }
        if(refresh){layout();changed.clear();}
        if(!changed.empty() && now>=namesDue){
            for(auto &item:items)if(item.id && changed.count(item.id)){
                auto text=title(item.id);
                if(text!=item.label){item.label=move(text);redraw=true;}
            }
            changed.clear();
            namesDue=now+chrono::milliseconds(80);
        }
        if(refresh||redraw)paint();
        auto deadline=changed.empty()?next:min(next,namesDue);
        if(!XPending(d))poll(&fd,1,max(0,int(chrono::ceil<chrono::milliseconds>(deadline-Clock::now()).count())));
    }
}
