# Bash integration: tab completion and the missing-command hook.
_you_complete() {
    local cur=${COMP_WORDS[COMP_CWORD]} cmd=${COMP_WORDS[0]##*/}
    cmd=${cmd#you-}
    COMPREPLY=()
    # you-toggle takes exactly one service.
    [[ $cmd == toggle && $COMP_CWORD -gt 1 ]] && return
    mapfile -t COMPREPLY < <(you __complete "$cmd" "$cur" 2>/dev/null)
}
complete -F _you_complete you-toggle you-install you-remove

# Offer to install missing commands, only when someone is there to answer.
command_not_found_handle() {
    if [[ -t 0 && -t 1 ]] && command -v you >/dev/null; then
        you __not_found "$1"
    else
        printf '%s: command not found\n' "$1" >&2
    fi
    return 127
}
