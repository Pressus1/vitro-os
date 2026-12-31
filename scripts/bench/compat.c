__asm__(".symver orig_start,__libc_start_main@GLIBC_2.2.5");
extern int orig_start(void*,int,char**,void*,void*,void*,void*);
int __wrap___libc_start_main(void* f,int n,char** v,void* a,void* b,void* c,void* d){
 return orig_start(f,n,v,a,b,c,d);
}
