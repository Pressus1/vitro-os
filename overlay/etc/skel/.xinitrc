#!/bin/sh
export LANG=ru_RU.UTF-8
export LC_ALL=ru_RU.UTF-8
export LC_TIME=ru_RU.UTF-8
export NO_AT_BRIDGE=1
export XDG_CURRENT_DESKTOP=Openbox
export XDG_SESSION_TYPE=x11
export GTK_THEME=Adwaita-dark

if [ -d /etc/X11/xinit/xinitrc.d ]; then
    for f in /etc/X11/xinit/xinitrc.d/?*.sh; do
        [ -x "$f" ] && . "$f"
    done
fi

exec openbox-session
