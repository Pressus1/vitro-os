// Loaded in the GTK main thread. Share its X connection and event queue.
#include <gdk/gdkx.h>
#include <X11/XKBlib.h>
#include <X11/Xatom.h>
#include <string>
#include <algorithm>
#include <vector>
#include <cctype>
namespace {
Display *display;
Window root;
Atom clients, desktop, type, dock, background;
int xkb = -1;
guint pending = 0;
using Callback = void (*)(unsigned, unsigned, unsigned, const char*);
Callback publish;
std::vector<unsigned long> property(Window w, Atom name) {
    Atom actual;
    int format;
    unsigned long count, left;
    unsigned char *data = nullptr;
    std::vector<unsigned long> values;
    if (XGetWindowProperty(display, w, name, 0, 4096, False, AnyPropertyType,
                           &actual, &format, &count, &left, &data) == Success
            && format == 32 && count) {
        auto p = reinterpret_cast<unsigned long*>(data);
        values.assign(p,p+count);
    }
    if (data) XFree(data);
    return values;
}
gboolean refresh(gpointer) {
    pending = 0;
    auto gdk = gdk_display_get_default();
    gdk_x11_display_error_trap_push(gdk); // a client may close mid-snapshot
    auto desktops = property(root,desktop);
    XkbStateRec state{};
    XkbGetState(display,XkbUseCoreKbd,&state);
    std::string classes;
    unsigned count=0;
    for (auto window : property(root,clients)) {
        auto kinds = property(window,type);
        if (!kinds.empty() && (kinds.front()==dock || kinds.front()==background)) continue;
        ++count;
        XClassHint hint{};
        if (XGetClassHint(display,window,&hint)) {
            for (auto s : {hint.res_name,hint.res_class}) {
                if (s) { classes += s; classes += '\n'; XFree(s); }
            }
        }
    }
    gdk_x11_display_error_trap_pop_ignored(gdk);
    std::transform(classes.begin(),classes.end(),classes.begin(),
                   [](unsigned char ch){return std::tolower(ch);});
    publish(desktops.empty()?0:desktops.front(),state.group,count,classes.c_str());
    return G_SOURCE_REMOVE;
}
GdkFilterReturn filter(GdkXEvent *raw,GdkEvent*,gpointer) {
    auto event = static_cast<XEvent*>(raw);
    bool changed = event->type==PropertyNotify && event->xproperty.window==root &&
        (event->xproperty.atom==clients || event->xproperty.atom==desktop);
    if ((changed || event->type==xkb) && !pending) pending=g_idle_add(refresh,nullptr);
    return GDK_FILTER_CONTINUE;
}
}
extern "C" void vitro_watch(Callback callback) {
    publish=callback;
    display=gdk_x11_get_default_xdisplay();
    root=DefaultRootWindow(display);
    clients=XInternAtom(display,"_NET_CLIENT_LIST",False);
    desktop=XInternAtom(display,"_NET_CURRENT_DESKTOP",False);
    type=XInternAtom(display,"_NET_WM_WINDOW_TYPE",False);
    dock=XInternAtom(display,"_NET_WM_WINDOW_TYPE_DOCK",False);
    background=XInternAtom(display,"_NET_WM_WINDOW_TYPE_DESKTOP",False);
    XWindowAttributes attr{};
    XGetWindowAttributes(display,root,&attr);
    XSelectInput(display,root,attr.your_event_mask|PropertyChangeMask);
    int op,err,major=XkbMajorVersion,minor=XkbMinorVersion;
    if (XkbQueryExtension(display,&op,&xkb,&err,&major,&minor))
        XkbSelectEventDetails(display,XkbUseCoreKbd,XkbStateNotify,XkbGroupStateMask,XkbGroupStateMask);
    gdk_window_add_filter(nullptr,filter,nullptr);
    refresh(nullptr);
}
extern "C" void vitro_toggle_group() {
    XkbStateRec state{};
    if (XkbGetState(display,XkbUseCoreKbd,&state)==Success)
        XkbLockGroup(display,XkbUseCoreKbd,state.group?0:1);
    XFlush(display);
}
