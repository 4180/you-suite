<p align="center">
  <img src="assets/logo.png" alt="YouSuite!" width="420">
</p>

Lazy `you-*` commands for package and service chores, so you don't have to
remember which distro you're on and/or write unnecessarily absurd commands. Written in Rust with no dependencies.

## Demos

### Struggling with name conventions?
Distros name packages differently: Debian’s `ninja-build` is just `ninja` on
Void. `you-install` asks "Did you mean?" and offers the right one. Typing a command
you don’t have offers to install it too (bash, after `you setup`).

![finding ninja on Void](demos/packages.gif)

### Forgot what you called it?
Tab completes the packages you installed.

![completing an installed package](demos/completion.gif)

### Is that service on?
`you-toggle` tells you, then offers to flip it. Tab lists the services.

![you-toggle](demos/toggle.gif)

## Commands

| Command | Function | Void | Debian/Ubuntu |
|---|---|---|---|
| `you-install <pkg>...` | install packages | `xbps-install -S` | `apt-get update`, `install` |
| `you-remove <pkg>...` | remove packages and unused dependencies | `xbps-remove -R` | `apt-get remove --auto-remove` |
| `you-search <term>` | search repositories | `xbps-query -Rs` | `apt-cache search` |
| `you-list` | list explicitly installed packages | `xbps-query -m` | `apt-mark showmanual` |
| `you-update` | upgrade the system | `xbps-install -Syu` | `apt-get update`, `upgrade --with-new-pkgs` |
| `you-toggle <service>` | enable or disable a service, after asking | runit | systemd |
| `you-browse <words>...` | search DuckDuckGo | `xdg-open` | `xdg-open` |

## Menu

Run `you` for the handbook, feature switches and about page.

## Install

Needs Cargo 1.75 or newer.

    cargo install --locked --git https://github.com/4180/you-suite

Make sure `~/.cargo/bin` is in your `PATH`. If you have `you-*` aliases or
functions already, remove them, as they take priority.

## Tab completion

Works in bash for `you-install`, `you-remove` and `you-toggle`. Run once:

    you setup

It asks before adding `source <(you completions bash)` to `~/.bashrc`.

## Dry run

    YOU_DRY_RUN=1 you-update

prints the package commands instead of running them.

## Development

    cargo test

## Acknowledgement

Started as bash aliases and functions.  
Ported to Rust using Claude Sonnet 5.6.  
Audited by 4180. This is a semi-personal project. 
It will be updated, because I actually use and depend on this.

## License

Copyright (c) 2026 4180. GPL-3.0-or-later, see [COPYING](COPYING).
