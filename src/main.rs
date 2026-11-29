#![forbid(unsafe_code)]
//! sigmaos-langchain — LLM CLI runner for SigmaOS.
//!
//! Detects an available local/agent LLM backend and runs prompts
//! through it. Backends (first available wins): aider, mods, sgpt,
//! ollama, llm.

use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const BACKENDS: &[&str] = &["aider", "mods", "sgpt", "ollama", "llm"];

#[derive(Parser)]
#[command(name = "sigmaos-langchain", about = "LLM chain runner for SigmaOS")]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List candidate backends and which are installed
    List,
    /// Run a prompt through the first available backend
    Run { prompt: Vec<String> },
    /// Show detection status
    Status,
}

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick() -> Option<&'static str> {
    BACKENDS.iter().copied().find(|b| which(b).is_some())
}

fn backend_args(backend: &str, prompt: &str) -> Vec<String> {
    match backend {
        "aider" => vec!["--message".into(), prompt.into()],
        "mods" => vec!["-p".into(), prompt.into()],
        "sgpt" => vec![prompt.into()],
        "ollama" => vec!["run".into(), "llama3.2".into(), prompt.into()],
        "llm" => vec!["-m".into(), "llama3.2".into(), prompt.into()],
        _ => vec![prompt.into()],
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => {
            for b in BACKENDS {
                match which(b) {
                    Some(p) => println!("  = {b} ({})", p.display()),
                    None => println!("  - {b}"),
                }
            }
        }
        Commands::Status => match pick() {
            Some(b) => println!("sigmaos-langchain: ready — {}", which(b).unwrap().display()),
            None => {
                eprintln!("sigmaos-langchain: no LLM backend found; install aider, mods, sgpt, ollama, or llm");
                exit(1);
            }
        },
        Commands::Run { prompt } => {
            let text = prompt.join(" ");
            if text.trim().is_empty() {
                eprintln!("sigmaos-langchain: empty prompt");
                exit(2);
            }
            match pick() {
                Some(b) => {
                    let path = which(b).unwrap();
                    let args = backend_args(b, &text);
                    match Command::new(&path).args(&args).status() {
                        Ok(s) => exit(s.code().unwrap_or(1)),
                        Err(e) => {
                            eprintln!("sigmaos-langchain: failed to run {b}: {e}");
                            exit(1);
                        }
                    }
                }
                None => {
                    eprintln!("sigmaos-langchain: no LLM backend found");
                    exit(1);
                }
            }
        }
    }
}
