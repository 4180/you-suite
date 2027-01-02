mod browse;
mod pkg;
mod service;
mod settings;
mod setup;
mod suggest;
mod system;
mod tui;

use std::io::IsTerminal;
use std::path::Path;
use system::{detect, run, Cmd};

const USAGE: &str = "usage:
  you                     (menu)
  you-install <pkg>...    you-remove <pkg>...
  you-search <term>       you-list
  you-update              you-browse <words>...
  you-toggle <service>    you setup (tab completion)
Set YOU_DRY_RUN=1 to print package commands instead of running them.";

const COMPLETION: &str = include_str!("completion.bash");

// Rust ignores SIGPIPE by default, which turns `| head` into a panic.
extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}
const SIGPIPE: i32 = 13;

pub fn main() {
    // SAFETY: restores the default handler (0) before any other work.
    unsafe { signal(SIGPIPE, 0) };
    let mut args: Vec<String> = std::env::args().collect();
    // Run as `you-install`, or as `you install`.
    let name = args
        .first()
        .and_then(|a| Path::new(a).file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("you")
        .to_string();
    args.remove(0);
    let command = match name.strip_prefix("you-") {
        Some(c) => c.to_string(),
        None if !args.is_empty() => args.remove(0),
        None => "menu".to_string(),
    };

    if let Err(e) = dispatch(&command, &args) {
        eprintln!("you: {e}");
        std::process::exit(1);
    }
}

fn run_all(commands: Vec<Cmd>) -> Result<(), String> {
    commands.iter().try_for_each(run)
}

/// Package names must not be empty or look like options.
fn check_packages(args: &[String]) -> Result<(), String> {
    if args.is_empty() || args.iter().any(|a| a.is_empty() || a.starts_with('-')) {
        return Err(USAGE.into());
    }
    Ok(())
}

fn dispatch(command: &str, args: &[String]) -> Result<(), String> {
    match (command, args) {
        // Without a terminal there is nothing to draw on.
        ("menu", []) if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() => {
            return tui::run();
        }
        ("menu", []) => println!("{USAGE}"),
        ("help" | "-h" | "--help", _) => println!("{USAGE}"),
        ("__not_found", [name]) => return suggest::not_found(detect()?, name),
        ("setup", []) => return setup::setup(),
        ("completions", [shell]) if shell == "bash" => print!("{COMPLETION}"),
        ("__complete", [what, prefix]) => return complete(what, prefix),
        ("browse", [_, ..]) => return browse::browse(args),
        ("install", _) => {
            check_packages(args)?;
            return suggest::install(detect()?, args);
        }
        ("remove", _) => {
            check_packages(args)?;
            return run_all(pkg::remove(detect()?, args));
        }
        ("search", [_, ..]) => return run_all(pkg::search(detect()?, args)?),
        ("update", []) => return run_all(pkg::update(detect()?)),
        ("list", []) => return pkg::list(detect()?),
        ("toggle", [svc]) => return service::toggle(detect()?, svc),
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn complete(what: &str, prefix: &str) -> Result<(), String> {
    let d = detect()?;
    let names = match what {
        "toggle" => service::names(d)?,
        "remove" => pkg::installed_names(d)?,
        // Listing every package on an empty prefix is too noisy.
        "install" if !prefix.is_empty() => pkg::available_names(d, prefix)?,
        _ => Vec::new(),
    };
    for name in names.iter().filter(|n| n.starts_with(prefix)) {
        println!("{name}");
    }
    Ok(())
}
