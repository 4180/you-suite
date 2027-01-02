//! Detects the system and runs external commands.
use std::io::{BufRead, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Distro {
    Debian,
    Void,
}

pub fn detect() -> Result<Distro, String> {
    let text = std::fs::read_to_string("/etc/os-release")
        .map_err(|e| format!("cannot read /etc/os-release: {e}"))?;
    parse_os_release(&text).ok_or_else(|| "unsupported distro (need Debian, Ubuntu or Void)".into())
}

/// Checks ID and ID_LIKE, so derivatives such as Mint also match.
fn parse_os_release(text: &str) -> Option<Distro> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(key, _)| *key == "ID" || *key == "ID_LIKE")
        .flat_map(|(_, value)| value.trim_matches(['"', '\'']).split_whitespace())
        .find_map(|id| match id {
            "debian" | "ubuntu" => Some(Distro::Debian),
            "void" => Some(Distro::Void),
            _ => None,
        })
}

/// A command line: program followed by its arguments. No shell is involved.
pub type Cmd = Vec<String>;

pub fn cmd(fixed: &[&str], extra: &[String]) -> Cmd {
    fixed.iter().map(|s| s.to_string()).chain(extra.iter().cloned()).collect()
}

pub fn dry_run() -> bool {
    std::env::var_os("YOU_DRY_RUN").is_some_and(|v| !v.is_empty() && v != "0")
}

/// Runs a command in the terminal. With YOU_DRY_RUN set, only prints it.
pub fn run(c: &Cmd) -> Result<(), String> {
    if dry_run() {
        println!("{}", c.join(" "));
        return Ok(());
    }
    let status = Command::new(&c[0])
        .args(&c[1..])
        .status()
        .map_err(|e| format!("cannot run {}: {e}", c[0]))?;
    // Signal 13 is SIGPIPE: the reader (e.g. `head`) had enough.
    if status.success() || status.signal() == Some(13) {
        Ok(())
    } else {
        Err(format!("`{}` failed ({status})", c.join(" ")))
    }
}

/// Runs a read-only query and returns its stdout.
pub fn capture(c: &Cmd) -> Result<String, String> {
    let out = Command::new(&c[0])
        .args(&c[1..])
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run {}: {e}", c[0]))?;
    if !out.status.success() {
        return Err(format!("`{}` failed ({})", c.join(" "), out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Asks a yes/no question. Anything but "y" means no.
pub fn confirm(question: &str) -> Result<bool, String> {
    print!("{question} [y/N] ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).map_err(|e| e.to_string())?;
    Ok(answer.starts_with(['y', 'Y']))
}

pub fn has_systemd() -> bool {
    Path::new("/run/systemd/system").is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_distros() {
        assert_eq!(parse_os_release("ID=void\n"), Some(Distro::Void));
        assert_eq!(parse_os_release("ID=ubuntu\nID_LIKE=debian\n"), Some(Distro::Debian));
        assert_eq!(parse_os_release("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n"), Some(Distro::Debian));
        assert_eq!(parse_os_release("ID=arch\n"), None);
    }
}
