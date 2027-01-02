//! `you-browse`: open a DuckDuckGo search in the default browser.
use crate::system::{cmd, dry_run, run};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub fn browse(words: &[String]) -> Result<(), String> {
    let url = format!("https://duckduckgo.com/?q={}", encode(&words.join(" ")));
    let command = cmd(&["xdg-open", &url], &[]);
    if dry_run() {
        return run(&command);
    }
    // Its own process group, so Ctrl+C in the terminal leaves the browser open.
    let mut child = Command::new(&command[0])
        .args(&command[1..])
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run xdg-open: {e}"))?;
    // Catch quick failures without waiting for the browser to close.
    for _ in 0..20 {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            return if status.success() {
                Ok(())
            } else {
                Err(format!("could not open a browser ({status})"))
            };
        }
        sleep(Duration::from_millis(100));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries() {
        assert_eq!(encode("c++ & rust é"), "c%2B%2B%20%26%20rust%20%C3%A9");
    }
}
