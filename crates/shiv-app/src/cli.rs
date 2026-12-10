//! Command-line flags. Shiv is a GUI and takes no options, but a flag must
//! never start the window or block: `--version` and `--help` print and
//! exit, anything else starting with `-` is an error (exit 2).

use std::ffi::OsString;

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Cli {
    /// No flags: open the window.
    Run,
    /// Run Discord Rich Presence headlessly without opening the GUI window.
    RpcHeadless,
    /// Launch Steam's `%command%` with `-condebug` and run Discord Rich Presence headlessly.
    LaunchWithCommand(Vec<String>),
    /// Print this to stdout and exit 0.
    Print(String),
    /// Print this to stderr and exit 2.
    Fail(String),
}

const USAGE: &str = "Usage: shiv [--version | --help | --rpc | --launch-with-command -- <command>]

Shiv is a desktop mod manager for Deadlock; run it without options to open
the window.

Options:
  -V, --version                    Print the version and exit
  -h, --help                       Print this help and exit
  --rpc                            Run Discord Rich Presence headlessly until Deadlock closes
  --launch-with-command -- <cmd>   Run Steam's %command% with -condebug and headless Discord RPC
";

/// Parse headless RPC flags for binaries whose UI runtime handles other flags (like `--scene`).
/// Returns `None` when the arguments should be passed through to the GUI runtime.
#[must_use]
pub fn parse_rpc_mode(args: impl IntoIterator<Item = OsString>) -> Option<Cli> {
    let raw: Vec<OsString> = args.into_iter().collect();
    let split = raw.iter().position(|a| a == "--");
    let (head, tail) = match split {
        Some(idx) => (&raw[..idx], &raw[idx + 1..]),
        None => (&raw[..], &[][..]),
    };

    if head.iter().any(|a| a == "--launch-with-command") {
        let cmd: Vec<String> = tail
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        if cmd.is_empty() {
            return Some(Cli::Fail(format!(
                "shiv: --launch-with-command requires a command after `--`\n\n{USAGE}"
            )));
        }
        return Some(Cli::LaunchWithCommand(cmd));
    }
    if head.iter().any(|a| a == "--rpc") {
        return Some(Cli::RpcHeadless);
    }
    None
}

/// Parse process arguments (without `argv[0]`) using the frontend's `version`.
#[must_use]
pub fn parse(args: impl IntoIterator<Item = OsString>, version: &str) -> Cli {
    let raw: Vec<OsString> = args.into_iter().collect();
    if let Some(rpc_cli) = parse_rpc_mode(raw.iter().cloned()) {
        return rpc_cli;
    }
    for arg in raw {
        match arg.to_str() {
            Some("-V" | "--version") => {
                return Cli::Print(format!("shiv {version}\n"));
            }
            Some("-h" | "--help") => return Cli::Print(USAGE.to_owned()),
            Some(flag) if flag.starts_with('-') => {
                return Cli::Fail(format!("shiv: unknown option '{flag}'\n\n{USAGE}"));
            }
            None if arg.to_string_lossy().starts_with('-') => {
                return Cli::Fail(format!("shiv: unknown option\n\n{USAGE}"));
            }
            // Positional arguments were always ignored; keep it that way.
            _ => {}
        }
    }
    Cli::Run
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Cli {
        parse(args.iter().map(OsString::from), env!("CARGO_PKG_VERSION"))
    }

    #[test]
    fn flags_print_or_fail_and_never_run() {
        let version = format!("shiv {}\n", env!("CARGO_PKG_VERSION"));
        assert_eq!(run(&["--version"]), Cli::Print(version.clone()));
        assert_eq!(run(&["-V"]), Cli::Print(version));
        assert!(matches!(run(&["--help"]), Cli::Print(t) if t.starts_with("Usage: shiv")));
        assert!(matches!(run(&["-h"]), Cli::Print(_)));
        assert!(matches!(run(&["--frobnicate"]), Cli::Fail(t) if t.contains("--frobnicate")));
        assert_eq!(run(&[]), Cli::Run);
        assert_eq!(run(&["some/path"]), Cli::Run);
        assert_eq!(run(&["--rpc"]), Cli::RpcHeadless);
        assert_eq!(
            run(&["--launch-with-command", "--", "deadlock", "-novid"]),
            Cli::LaunchWithCommand(vec!["deadlock".into(), "-novid".into()])
        );
        assert!(matches!(run(&["--launch-with-command"]), Cli::Fail(_)));
        assert!(matches!(
            run(&["--launch-with-command", "--"]),
            Cli::Fail(_)
        ));
        assert_eq!(
            parse_rpc_mode(["--scene", "settings-dark"].map(OsString::from)),
            None
        );
    }
}
