# Bash completion for the you-* commands.
_you_complete() {
    local cur=${COMP_WORDS[COMP_CWORD]} cmd=${COMP_WORDS[0]##*/}
    cmd=${cmd#you-}
    COMPREPLY=()
    # you-toggle takes exactly one service.
    [[ $cmd == toggle && $COMP_CWORD -gt 1 ]] && return
    mapfile -t COMPREPLY < <(you __complete "$cmd" "$cur" 2>/dev/null)
}
complete -F _you_complete you-toggle you-install you-remove
