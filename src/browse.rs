//! `you-browse`: open a DuckDuckGo search in the default browser.
use crate::system::{cmd, dry_run, run};
use std::process::{Command, Stdio};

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
    let command = cmd(&["setsid", "-f", "xdg-open", &url], &[]);
    if dry_run() {
        return run(&command);
    }
    Command::new(&command[0])
        .args(&command[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("cannot run setsid: {e}"))?;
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
