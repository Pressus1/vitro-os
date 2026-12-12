# VitroOS 1.0 — Clean Minimalist Shell
case $- in
    *i*) ;;
      *) return;;
esac

HISTCONTROL=ignoreboth
HISTSIZE=1000
HISTFILESIZE=2000
shopt -s histappend checkwinsize

PS1='\[\033[38;5;39m\]◈ \u\[\033[0m\] \[\033[38;5;245m\]\w\[\033[0m\] \[\033[38;5;117m\]❯\[\033[0m\] '

alias ls='ls --color=auto'
alias ll='ls -alF'
alias ram='free -h'
alias update='sudo apt update && sudo apt upgrade'
alias install='sudo apt install'
alias settings='/usr/local/bin/vitro-settings &'
