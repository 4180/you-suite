//! "Did you mean?" for package names and missing commands.
use crate::pkg;
use crate::settings;
use crate::system::{confirm, run, Distro};
use std::collections::HashSet;

/// (Debian name, Void name) where the two differ.
const NAMES: &[(&str, &str)] = &[
    ("ninja-build", "ninja"),
    ("fd-find", "fd"),
    ("build-essential", "base-devel"),
    ("golang-go", "go"),
    ("docker.io", "docker"),
    ("openssh-server", "openssh"),
    ("libssl-dev", "openssl-devel"),
    ("zlib1g-dev", "zlib-devel"),
    ("imagemagick", "ImageMagick"),
];

/// (command, package) where the two differ.
const COMMANDS: &[(&str, &str)] = &[
    ("rg", "ripgrep"),
    ("nvim", "neovim"),
    ("fdfind", "fd-find"),
    ("fd", "fd"),
    ("go", "golang-go"),
    ("gcc", "gcc"),
    ("ninja", "ninja-build"),
];

/// True if one insert, delete or replacement turns `a` into `b`.
fn one_edit(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    a != b && a.len() - start - end <= 1 && b.len() - start - end <= 1
}

/// The first meaningful part of a name that is itself a package.
fn by_words(wanted: &str, available: &HashSet<String>) -> Option<String> {
    wanted
        .split(['-', '_'])
        .filter(|w| w.len() >= 3 && !["dev", "devel", "git", "bin", "doc", "lib"].contains(w))
        .find(|w| *w != wanted && available.contains(*w))
        .map(String::from)
}

/// Best guess for a missing package. Only returns names that really exist.
fn guess(d: Distro, wanted: &str, available: &HashSet<String>) -> Option<String> {
    let known = NAMES.iter().filter_map(|&(debian, void)| match d {
        Distro::Void if wanted == debian => Some(void.to_string()),
        Distro::Debian if wanted == void => Some(debian.to_string()),
        _ => None,
    });
    let renamed = match d {
        Distro::Void => [wanted.strip_suffix("-dev").map(|s| format!("{s}-devel")),
                         wanted.strip_suffix("-build").map(String::from)],
        Distro::Debian => [wanted.strip_suffix("-devel").map(|s| format!("{s}-dev")),
                           Some(format!("{wanted}-build"))],
    };
    if let Some(name) = known.chain(renamed.into_iter().flatten()).find(|n| available.contains(n)) {
        return Some(name);
    }
    // Wrong capitals, then a single typo. `min` keeps the answer stable.
    let case = available.iter().filter(|n| n.eq_ignore_ascii_case(wanted)).min();
    case.or_else(|| {
        (wanted.len() >= 4)
            .then(|| available.iter().filter(|n| one_edit(wanted, n)).min())
            .flatten()
    })
    .cloned()
}

fn available(d: Distro) -> Result<HashSet<String>, String> {
    Ok(pkg::available_names(d, "")?.into_iter().collect())
}

/// Installs, and if that fails because of a wrong name, offers the right one.
pub fn install(d: Distro, pkgs: &[String]) -> Result<(), String> {
    let error = match pkg::install(d, pkgs).iter().try_for_each(run) {
        Ok(()) => return Ok(()),
        Err(e) => e,
    };
    if !settings::enabled("did_you_mean") {
        return Err(error);
    }
    let Ok(names) = available(d) else { return Err(error) };
    let mut fixed = pkgs.to_vec();
    for name in fixed.iter_mut().filter(|n| !names.contains(*n)) {
        let words = || settings::enabled("search_words").then(|| by_words(name, &names)).flatten();
        let Some(better) = guess(d, name, &names).or_else(words) else { return Err(error) };
        if !confirm(&format!("Did you mean \"{better}\" instead of \"{name}\"? Install it?"))? {
            return Err(error);
        }
        *name = better;
    }
    // Nothing renamed: it failed for some other reason.
    if fixed == pkgs {
        return Err(error);
    }
    pkg::install(d, &fixed).iter().try_for_each(run)
}

/// Called by the shell hook when a command does not exist.
pub fn not_found(d: Distro, command: &str) -> Result<(), String> {
    eprintln!("{command}: command not found");
    if !settings::enabled("missing_commands") {
        return Ok(());
    }
    let names = available(d)?;
    let mapped = COMMANDS.iter().filter(|(c, _)| *c == command).map(|&(_, p)| p);
    let found = mapped.chain([command]).find(|p| !p.starts_with('-') && names.contains(*p));
    if let Some(package) = found {
        if confirm(&format!("Install the package \"{package}\"?"))? {
            return pkg::install(d, &[package.to_string()]).iter().try_for_each(run);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &[&str]) -> HashSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn guesses_both_directions() {
        let void = set(&["ninja", "foo-devel", "ripgrep"]);
        assert_eq!(guess(Distro::Void, "ninja-build", &void).as_deref(), Some("ninja"));
        assert_eq!(guess(Distro::Void, "foo-dev", &void).as_deref(), Some("foo-devel"));
        assert_eq!(guess(Distro::Void, "ripgrp", &void).as_deref(), Some("ripgrep"));
        let debian = set(&["ninja-build"]);
        assert_eq!(guess(Distro::Debian, "ninja", &debian).as_deref(), Some("ninja-build"));
        assert_eq!(guess(Distro::Void, "zzzzzz", &void), None);
    }

    #[test]
    fn searches_by_words() {
        let names = set(&["wine", "dev"]);
        assert_eq!(by_words("wine-staging", &names).as_deref(), Some("wine"));
        assert_eq!(by_words("foo-dev", &names), None);
    }

    #[test]
    fn one_edit_only() {
        assert!(one_edit("htop", "htp"));
        assert!(one_edit("htop", "atop"));
        assert!(!one_edit("htop", "htop"));
        assert!(!one_edit("htop", "top2"));
    }
}
