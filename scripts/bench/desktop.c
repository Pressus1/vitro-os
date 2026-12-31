// Fixed X11 work and counters. No wall-clock changes, disk writes or privileged operations.
#define _POSIX_C_SOURCE 200809L
#include <X11/Xlib.h>
#include <X11/Xatom.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>
static int64_t now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (int64_t)t.tv_sec*1000000+t.tv_nsec/1000;
}
static void until(int64_t deadline) {
    struct timespec t={deadline/1000000,(deadline%1000000)*1000};
    clock_nanosleep(CLOCK_MONOTONIC,TIMER_ABSTIME,&t,0);
}
static int compare(const void *p, const void *q) {
    long a=*(const long*)p,b=*(const long*)q;
    return (a>b)-(a<b);
}
static void counters(const char *phase, int sample) {
    long total=0,available=0,swap=0,used=0,anon=0,reads=0,maj=0;
    char buf[1024];
    FILE *f=fopen("/proc/meminfo","r");
    while (fgets(buf,sizeof buf,f)) {
        sscanf(buf,"MemTotal: %ld",&total);
        sscanf(buf,"MemAvailable: %ld",&available);
        sscanf(buf,"SwapTotal: %ld",&swap);
        sscanf(buf,"SwapFree: %ld",&used);
        sscanf(buf,"AnonPages: %ld",&anon);
    }
    fclose(f);
    f=fopen("/proc/vmstat","r");
    while (fgets(buf,sizeof buf,f)) {
        sscanf(buf,"pgpgin %ld",&reads);
        sscanf(buf,"pgmajfault %ld",&maj);
    }
    fclose(f);
    f=fopen("/proc/stat","r");
    long a,b,c,d,e,g,h,i;
    if(fscanf(f,"cpu %ld%ld%ld%ld%ld%ld%ld%ld",&a,&b,&c,&d,&e,&g,&h,&i)!=8) exit(3);
    fclose(f);
    printf("%s,%d,%ld,%ld,%ld,%ld,%ld,%ld,%ld,%ld\n",phase,sample,(long)now(),total-available,anon,swap-used,a+b+c+d+e+g+h+i,a+b+c+g+h+i,reads,maj);
    fflush(stdout);
}
int main(void) {
    Display *d=XOpenDisplay(NULL);
    if(!d){fprintf(stderr,"No X11 display\n");return 2;}
    Window root=DefaultRootWindow(d);
    int w=DisplayWidth(d,0),h=DisplayHeight(d,0);
    printf("X11 %dx%d\nphase,index,uptime_us,used_kib,anon_kib,swap_kib,total,busy,pgpgin,major\n",w,h);
    for(int k=0;k<=8;k++){if(k)sleep(2);counters("idle",k);}
    Atom name=XInternAtom(d,"_NET_WM_NAME",False),utf=XInternAtom(d,"UTF8_STRING",False);
    Window win=XCreateSimpleWindow(d,root,120,110,800,440,0,0,0x151619);
    XStoreName(d,win,"Desktop CPU test");
    XMapRaised(d,win);
    GC gc=XCreateGC(d,win,0,NULL);
    XSync(d,False);
    sleep(1);
    for(int pass=0;pass<3;pass++){
        long latency[480],late=0;
        int64_t start=now();
        for(int k=0;k<480;k++){
            int64_t target=start+k*1000000LL/60;
            until(target);
            if(k%120==0)counters("load",pass*10+k/120);
            char title[60];
            int len=snprintf(title,sizeof title,"Working %03d / 480",k+1);
            XChangeProperty(d,win,name,utf,8,PropModeReplace,(unsigned char*)title,len);
            XWarpPointer(d,None,root,0,0,0,0,15+(k*4)%(w-30),h-22);
            XSetForeground(d,gc,0x151619);
            XFillRectangle(d,win,gc,0,0,800,440);
            XSetForeground(d,gc,0x8be4cc);
            for (int j=0;j<52;j++)
                XFillRectangle(d,win,gc,10+15*j,40,9,20+(k*4+7*j)%350);
            XDrawString(d,win,gc,12,25,title,len);
            XSync(d,False);
            latency[k]=now()-target;
            late+=latency[k]>16667;
        }
        until(start+8000000);
        counters("load",pass*10+4);
        qsort(latency,480,sizeof(long),compare);
        printf("timing,%d,%ld,%ld,%ld,%ld\n",pass,latency[239],latency[455],latency[479],late);
    }
    XFreeGC(d,gc);
    XCloseDisplay(d);
    return 0;
}
