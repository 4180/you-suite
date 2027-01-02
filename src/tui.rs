//! The small inline menu shown by plain `you`.
use crate::settings::{self, FEATURES};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

const WIDTH: usize = 44;
const PINK: &str = "\x1b[1;38;2;232;40;98m";
const BLUE: &str = "\x1b[1;38;2;17;157;212m";
const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Main,
    Handbook,
    Features,
    About,
}

const MENU: [(&str, &str, Page); 3] = [
    ("Handbook", "Get familiar with the commands!", Page::Handbook),
    ("Features", "Turn extras on or off", Page::Features),
    ("About", "What this is and who made it", Page::About),
];

const HANDBOOK: [&str; 8] = [
    "you-install <pkg>   install packages",
    "you-remove <pkg>    remove packages",
    "you-search <term>   find packages",
    "you-list            list your installs",
    "you-update          upgrade the system",
    "you-toggle <svc>    service on or off",
    "you-browse <words>  search the web",
    "you setup           tab completion",
];

/// A line inside the box, padded to the box width and then colored.
fn boxed(text: &str, color: &str) -> String {
    let text: String = text.chars().take(WIDTH - 4).collect();
    let pad = " ".repeat(WIDTH - 4 - text.chars().count());
    format!("│ {color}{text}{RESET}{pad} │")
}

fn title() -> String {
    let (you, suite) = ("You ", "Suite !");
    let space = WIDTH - 4 - you.len() - suite.len();
    let (left, right) = (" ".repeat(space / 2), " ".repeat(space - space / 2));
    format!("│ {left}{PINK}{you}{BLUE}{suite}{RESET}{right} │")
}

fn item(selected: bool, mark: &str, name: &str) -> String {
    let cursor = if selected { ">" } else { " " };
    boxed(&format!("{cursor} {mark} {name}"), if selected { PINK } else { "" })
}

fn render(page: Page, at: usize, on: &[bool]) -> Vec<String> {
    let line = "─".repeat(WIDTH - 2);
    let mut out = vec![format!("╭{line}╮"), title(), boxed("", "")];
    let keys = match page {
        Page::Main => {
            for (i, (name, _, _)) in MENU.iter().enumerate() {
                out.push(item(i == at, "★", name));
            }
            out.extend([boxed("", ""), boxed(MENU[at].1, "")]);
            "↑↓ move   enter open   q quit"
        }
        Page::Features => {
            for (i, f) in FEATURES.iter().enumerate() {
                out.push(item(i == at, if on[i] { "●" } else { "○" }, f.name));
            }
            out.extend([boxed("", ""), boxed(FEATURES[at].about, "")]);
            "↑↓ move   space toggle   q back"
        }
        Page::Handbook => {
            out.extend(HANDBOOK.iter().map(|l| boxed(l, "")));
            "q back"
        }
        Page::About => {
            let version = concat!("you-suite ", env!("CARGO_PKG_VERSION"));
            for l in [version, "Lazy you-* commands for Void and Debian.", "By Korsandra (4180). GPL-3.0-or-later."] {
                out.push(boxed(l, ""));
            }
            "q back"
        }
    };
    out.push(format!("╰{line}╯"));
    out.push(keys.to_string());
    out
}

fn stty(args: &[&str]) -> Result<String, String> {
    let out = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .output()
        .map_err(|e| format!("cannot run stty: {e}"))?;
    if !out.status.success() {
        return Err("stty failed".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Restores the terminal however the menu is left.
struct Raw(String);

impl Drop for Raw {
    fn drop(&mut self) {
        let _ = stty(&[&self.0]);
        print!("\x1b[?25h");
    }
}

pub fn run() -> Result<(), String> {
    let saved = stty(&["-g"])?;
    let _restore = Raw(saved);
    // -isig: Ctrl+C arrives as a key, so the terminal still gets restored.
    stty(&["-icanon", "-echo", "-isig", "min", "1"])?;
    print!("\x1b[?25l");

    let (mut page, mut at, mut drawn) = (Page::Main, 0, 0);
    let mut key = [0u8; 8];
    loop {
        let on: Vec<bool> = FEATURES.iter().map(|f| settings::enabled(f.key)).collect();
        if drawn > 0 {
            print!("\x1b[{drawn}A\x1b[J");
        }
        let lines = render(page, at, &on);
        drawn = lines.len();
        for l in &lines {
            println!("{l}");
        }
        std::io::stdout().flush().map_err(|e| e.to_string())?;

        let n = std::io::stdin().read(&mut key).map_err(|e| e.to_string())?;
        let count = match page {
            Page::Main => MENU.len(),
            Page::Features => FEATURES.len(),
            _ => 1,
        };
        match &key[..n] {
            b"" | b"\x03" => break,
            b"q" | b"\x1b" if page == Page::Main => break,
            b"q" | b"\x1b" => {
                at = MENU.iter().position(|m| m.2 == page).unwrap_or(0);
                page = Page::Main;
            }
            b"\x1b[A" | b"k" => at = (at + count - 1) % count,
            b"\x1b[B" | b"j" => at = (at + 1) % count,
            b"\r" | b"\n" if page == Page::Main => (page, at) = (MENU[at].2, 0),
            b" " | b"\r" | b"\n" if page == Page::Features => settings::set(FEATURES[at].key, !on[at])?,
            _ => {}
        }
    }
    // Erase the menu so quitting leaves the terminal as it was.
    print!("\x1b[{drawn}A\x1b[J");
    Ok(())
}
