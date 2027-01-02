//! Feature switches, saved as `key=on|off` lines.
use std::path::PathBuf;

pub struct Feature {
    pub key: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    default: bool,
}

pub const FEATURES: [Feature; 4] = [
    Feature { key: "did_you_mean", name: "Did you mean?", about: "Suggest a name when install fails", default: true },
    Feature { key: "missing_commands", name: "Missing commands", about: "Offer to install unknown commands", default: true },
    Feature { key: "search_words", name: "Search by words", about: "Suggest a match from part of the name", default: false },
    Feature { key: "confirm_toggle", name: "Confirm toggles", about: "Ask before changing a service", default: true },
];

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("you-suite/settings"))
}

fn lookup(text: &str, key: &str) -> Option<bool> {
    let line = text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| *k == key)?;
    Some(line.1 == "on")
}

/// A missing file or line means the default.
pub fn enabled(key: &str) -> bool {
    let text = path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    lookup(&text, key).unwrap_or_else(|| FEATURES.iter().any(|f| f.key == key && f.default))
}

pub fn set(key: &str, on: bool) -> Result<(), String> {
    let path = path().ok_or("HOME is not set")?;
    let text: String = FEATURES
        .iter()
        .map(|f| {
            let value = if f.key == key { on } else { enabled(f.key) };
            format!("{}={}\n", f.key, if value { "on" } else { "off" })
        })
        .collect();
    let dir = path.parent().ok_or("bad settings path")?;
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(&path, text))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_values() {
        assert_eq!(lookup("a=on\nb=off\n", "b"), Some(false));
        assert_eq!(lookup("a=on\n", "c"), None);
    }
}
