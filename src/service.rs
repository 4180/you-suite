//! `you-toggle`: enable or disable a service (runit or systemd).
use crate::system::{capture, cmd, has_systemd, run, Distro};
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::Command;

const SV_DIR: &str = "/etc/sv";
const RUN_DIR: &str = "/var/service";

#[derive(Clone, Copy)]
enum Init {
    Runit,
    Systemd,
}

fn init(d: Distro) -> Result<Init, String> {
    match d {
        Distro::Void => Ok(Init::Runit),
        Distro::Debian if has_systemd() => Ok(Init::Systemd),
        Distro::Debian => Err("only systemd is supported on Debian/Ubuntu".into()),
    }
}

fn valid_name(s: &str) -> bool {
    !s.is_empty() && !s.starts_with(['-', '.']) && !s.contains(['/', ' '])
}

pub fn names(d: Distro) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = match init(d)? {
        Init::Runit => std::fs::read_dir(SV_DIR)
            .map_err(|e| format!("cannot read {SV_DIR}: {e}"))?
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect(),
        Init::Systemd => parse_units(&capture(&cmd(
            &["systemctl", "list-unit-files", "--type=service", "--no-legend", "--no-pager"],
            &[],
        ))?),
    };
    names.sort();
    Ok(names)
}

/// Keeps only units that can be toggled (not static, masked or templates).
fn parse_units(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?.strip_suffix(".service")?;
            let state = fields.next()?;
            (matches!(state, "enabled" | "disabled") && !name.ends_with('@'))
                .then(|| name.to_string())
        })
        .collect()
}

fn is_enabled(init: Init, svc: &str) -> Result<bool, String> {
    match init {
        Init::Runit => {
            if !Path::new(SV_DIR).join(svc).is_dir() {
                return Err(format!("no such service: {svc}"));
            }
            // symlink_metadata also sees a dangling link.
            Ok(Path::new(RUN_DIR).join(svc).symlink_metadata().is_ok())
        }
        Init::Systemd => {
            // is-enabled exits non-zero for "disabled", so read the text.
            let out = Command::new("systemctl")
                .args(["is-enabled", "--", svc])
                .output()
                .map_err(|e| format!("cannot run systemctl: {e}"))?;
            match String::from_utf8_lossy(&out.stdout).trim() {
                "enabled" => Ok(true),
                "disabled" => Ok(false),
                "" | "not-found" => Err(format!("no such service: {svc}")),
                other => Err(format!("{svc} is '{other}' and cannot be toggled")),
            }
        }
    }
}

fn confirm(question: &str) -> Result<bool, String> {
    print!("{question} [y/N] ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).map_err(|e| e.to_string())?;
    Ok(answer.starts_with(['y', 'Y']))
}

pub fn toggle(d: Distro, svc: &str) -> Result<(), String> {
    if !valid_name(svc) {
        return Err(format!("invalid service name: {svc}"));
    }
    let init = init(d)?;
    let enabled = is_enabled(init, svc)?;
    let (state, verb, done) = if enabled {
        ("ENABLED", "Disable", "Disabled")
    } else {
        ("DISABLED", "Enable", "Enabled")
    };
    if !confirm(&format!("{svc} is {state}. {verb} it?"))? {
        return Ok(());
    }
    let source = format!("{SV_DIR}/{svc}");
    let link = format!("{RUN_DIR}/{svc}");
    let command = match (init, enabled) {
        (Init::Runit, true) => cmd(&["sudo", "rm", &link], &[]),
        (Init::Runit, false) => cmd(&["sudo", "ln", "-s", &source, &link], &[]),
        (Init::Systemd, true) => cmd(&["sudo", "systemctl", "disable", "--now", "--", svc], &[]),
        (Init::Systemd, false) => cmd(&["sudo", "systemctl", "enable", "--now", "--", svc], &[]),
    };
    run(&command)?;
    println!("{done} {svc}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_tricks() {
        assert!(valid_name("sshd"));
        for bad in ["", "..", "../x", "a/b", "-rf"] {
            assert!(!valid_name(bad), "{bad}");
        }
    }

    #[test]
    fn lists_toggleable_units_only() {
        let text = "ssh.service enabled enabled\ncron.service disabled enabled\n\
                    getty@.service enabled enabled\ndbus.service static -\n";
        assert_eq!(parse_units(text), ["ssh", "cron"]);
    }
}
