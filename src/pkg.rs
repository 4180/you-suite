//! Package commands for each supported distro.
use crate::system::{capture, cmd, dry_run, run, Cmd, Distro};
use std::io::{IsTerminal, Write};
use std::process::{Command, Stdio};

pub fn install(d: Distro, pkgs: &[String]) -> Vec<Cmd> {
    match d {
        Distro::Void => vec![cmd(&["sudo", "xbps-install", "-S"], pkgs)],
        Distro::Debian => vec![
            cmd(&["sudo", "apt-get", "update"], &[]),
            cmd(&["sudo", "apt-get", "install"], pkgs),
        ],
    }
}

pub fn remove(d: Distro, pkgs: &[String]) -> Vec<Cmd> {
    match d {
        Distro::Void => vec![cmd(&["sudo", "xbps-remove", "-R"], pkgs)],
        Distro::Debian => vec![cmd(&["sudo", "apt-get", "remove", "--auto-remove"], pkgs)],
    }
}

pub fn update(d: Distro) -> Vec<Cmd> {
    match d {
        // xbps refuses to upgrade the system while it is outdated itself.
        Distro::Void => vec![
            cmd(&["sudo", "xbps-install", "-Syu", "xbps"], &[]),
            cmd(&["sudo", "xbps-install", "-Syu"], &[]),
        ],
        Distro::Debian => vec![
            cmd(&["sudo", "apt-get", "update"], &[]),
            cmd(&["sudo", "apt-get", "upgrade", "--with-new-pkgs"], &[]),
        ],
    }
}

pub fn search(d: Distro, terms: &[String]) -> Result<Vec<Cmd>, String> {
    match d {
        Distro::Void if terms.len() > 1 => Err("Void search takes one term; quote phrases".into()),
        Distro::Void => Ok(vec![cmd(&["xbps-query", "-Rs"], terms)]),
        Distro::Debian => Ok(vec![cmd(&["apt-cache", "search", "--"], terms)]),
    }
}

fn manual_query(d: Distro) -> Cmd {
    match d {
        Distro::Void => cmd(&["xbps-query", "-m"], &[]),
        Distro::Debian => cmd(&["apt-mark", "showmanual"], &[]),
    }
}

/// Lists explicitly installed packages, in columns when on a terminal.
pub fn list(d: Distro) -> Result<(), String> {
    let query = manual_query(d);
    if dry_run() || !std::io::stdout().is_terminal() {
        return run(&query);
    }
    let text = capture(&query)?;
    match Command::new("column").arg("--fillrows").stdin(Stdio::piped()).spawn() {
        Ok(mut child) => {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
            }
            child.wait().map_err(|e| e.to_string())?;
        }
        // `column` is optional.
        Err(_) => print!("{text}"),
    }
    Ok(())
}

/// Turns "name-1.2_1" into "name".
fn strip_version(pkgver: &str) -> &str {
    pkgver.rsplit_once('-').map_or(pkgver, |(name, _)| name)
}

/// Names for completing `you-remove`.
pub fn installed_names(d: Distro) -> Result<Vec<String>, String> {
    let text = capture(&manual_query(d))?;
    Ok(text
        .lines()
        .map(|l| match d {
            Distro::Void => strip_version(l).to_string(),
            Distro::Debian => l.to_string(),
        })
        .collect())
}

/// Names for completing `you-install`.
pub fn available_names(d: Distro, prefix: &str) -> Result<Vec<String>, String> {
    match d {
        Distro::Debian => {
            let text = capture(&cmd(&["apt-cache", "pkgnames", "--", prefix], &[]))?;
            Ok(text.lines().map(String::from).collect())
        }
        Distro::Void => {
            // Lines look like: "[-] name-1.0_1   description"
            let query = cmd(&["xbps-query", "-Rs", ""], &[]);
            Ok(capture(&query)?
                .lines()
                .filter_map(|l| l.split_whitespace().nth(1))
                .map(|p| strip_version(p).to_string())
                .collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_the_version() {
        assert_eq!(strip_version("font-awesome6-6.5.1_1"), "font-awesome6");
    }

    #[test]
    fn arguments_stay_separate() {
        let pkgs = vec!["a; rm -rf /".to_string()];
        assert_eq!(install(Distro::Void, &pkgs)[0].last(), Some(&pkgs[0]));
    }
}
