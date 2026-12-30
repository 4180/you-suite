//! `you setup`: adds tab completion to ~/.bashrc.
use std::fs::OpenOptions;
use std::io::{BufRead, ErrorKind, Write};
use std::path::PathBuf;

const LINE: &str = "source <(you completions bash)";

/// True if an uncommented line already loads the completions.
fn is_set_up(bashrc: &str) -> bool {
    bashrc
        .lines()
        .any(|l| !l.trim_start().starts_with('#') && l.contains("you completions bash"))
}

pub fn setup() -> Result<(), String> {
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    let path = PathBuf::from(home).join(".bashrc");
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());

    // Only a missing file counts as empty; other read errors stop here.
    let current = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(fail(e)),
    };
    if is_set_up(&current) {
        println!("Tab completion is already set up.");
        return Ok(());
    }

    print!("Add `{LINE}` to {}? [y/N] ", path.display());
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).map_err(|e| e.to_string())?;
    if !answer.starts_with(['y', 'Y']) {
        return Ok(());
    }

    let mut file = OpenOptions::new().create(true).append(true).open(&path).map_err(fail)?;
    write!(file, "\n# you: tab completion\n{LINE}\n").map_err(fail)?;
    println!("Done. Open a new shell to use it.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_commented_lines() {
        assert!(is_set_up("alias a=b\nsource <(you completions bash)\n"));
        assert!(!is_set_up("# source <(you completions bash)\n"));
    }
}
