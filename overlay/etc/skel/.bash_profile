# ~/.bash_profile
export PATH="$HOME/.local/bin:$PATH"
[ -f ~/.bashrc ] && . ~/.bashrc

# Auto-start frosted glass desktop on tty1 (saves ~50 MB RAM vs Display Manager)
if [ -z "${DISPLAY}" ] && [ "${XDG_VTNR:-0}" -eq 1 ]; then
    exec startx -- -nolisten tcp >/tmp/vitro-xorg.log 2>&1
fi
