//! SigmaOS-tools-codex-cli — codex request/response CLI.
//!
//! Commands:
//!   context <shell> <cwd> [--nosandbox]   print system_context
//!   check <command> [explanation]         build CodexResponse and
//!                                          report safe/destructive
//!   shells                               list ShellType variants

use std::process::ExitCode;
use tools_codex_cli::{CodexRequest, CodexResponse, ShellType};

fn parse_shell(s: &str) -> Option<ShellType> {
    match s.to_ascii_lowercase().as_str() {
        "bash" | "sh" => Some(ShellType::Bash),
        "zsh" => Some(ShellType::Zsh),
        "fish" => Some(ShellType::Fish),
        "powershell" | "pwsh" | "ps" => Some(ShellType::PowerShell),
        _ => None,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: codex-cli context|check|shells ...");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "shells" => {
            for s in ["bash", "zsh", "fish", "powershell"] {
                println!("{s}");
            }
            ExitCode::SUCCESS
        }
        "context" => {
            let (Some(shell_s), Some(cwd)) = (args.get(1), args.get(2)) else {
                eprintln!("usage: codex-cli context <shell> <cwd> [--nosandbox]");
                return ExitCode::from(2);
            };
            let Some(shell) = parse_shell(shell_s) else {
                eprintln!("unknown shell: {shell_s}");
                return ExitCode::from(2);
            };
            let mut req = CodexRequest::new("", shell, cwd);
            if args.iter().any(|a| a == "--nosandbox") {
                req.sandbox = false;
            }
            println!("{}", req.system_context());
            ExitCode::SUCCESS
        }
        "check" => {
            let Some(cmd) = args.get(1) else {
                eprintln!("usage: codex-cli check <command> [explanation]");
                return ExitCode::from(2);
            };
            let expl = args.get(2).map(String::as_str).unwrap_or("");
            let safe = !CodexResponse::new(cmd, expl, true).is_destructive();
            let r = CodexResponse::new(cmd, expl, safe);
            println!(
                "command={:?} safe={} destructive={} explanation={:?}",
                r.command,
                r.safe,
                r.is_destructive(),
                r.explanation
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
