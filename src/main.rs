// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Langchain CLI

use langchain::{Chain, Langchain, MemoryType, Message, Model, ModelType, Prompt};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    Langchain::state_path()
}

fn load() -> Langchain {
    let path = state_path();
    if path.exists() {
        if let Ok(m) = Langchain::load_from(&path) {
            return m;
        }
    }
    Langchain::new()
}

fn save(m: &Langchain) -> Result<(), String> {
    m.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-langchain <command> [args]");
    eprintln!("commands:");
    eprintln!("  add-model <id> <name> <type> <endpoint> <max_tokens> <temp>");
    eprintln!("  remove-model <id>");
    eprintln!("  list-models");
    eprintln!("  add-prompt <id> <name> <template> [vars...]");
    eprintln!("  remove-prompt <id>");
    eprintln!("  list-prompts");
    eprintln!("  add-chain <id> <name> <model_id> <prompt_id> <memory>");
    eprintln!("  remove-chain <id>");
    eprintln!("  list-chains");
    eprintln!("  add-message <chain_id> <role> <content>");
    eprintln!("  path");
    exit(2);
}

fn parse_model_type(s: &str) -> ModelType {
    match s.to_lowercase().as_str() {
        "openai" => ModelType::OpenAI,
        "anthropic" => ModelType::Anthropic,
        "local" => ModelType::Local,
        "custom" => ModelType::Custom,
        _ => ModelType::Custom,
    }
}

fn parse_memory_type(s: &str) -> MemoryType {
    match s.to_lowercase().as_str() {
        "none" => MemoryType::None,
        "buffer" => MemoryType::Buffer,
        "summary" => MemoryType::Summary,
        "vector" => MemoryType::Vector,
        _ => MemoryType::None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add-model" => {
                if args.len() != 7 {
                    return Err("usage: sigmaos-langchain add-model <id> <name> <type> <endpoint> <max_tokens> <temp>".into());
                }
                let max_tokens: u32 = args[5]
                    .parse()
                    .map_err(|_| "invalid max_tokens".to_string())?;
                let temperature: f32 = args[6]
                    .parse()
                    .map_err(|_| "invalid temperature".to_string())?;
                let model = Model {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    kind: parse_model_type(&args[3]),
                    api_endpoint: args[4].clone(),
                    max_tokens,
                    temperature,
                };
                mgr.add_model(model).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added model '{}'", args[1]);
            }
            "remove-model" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-langchain remove-model <id>".into());
                }
                mgr.remove_model(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed model '{}'", args[1]);
            }
            "list-models" => {
                for m in mgr.list_models() {
                    println!(
                        "{} — {} ({:?}) — {} — max={} temp={}",
                        m.id, m.name, m.kind, m.api_endpoint, m.max_tokens, m.temperature
                    );
                }
                println!("count: {}", mgr.model_count());
            }
            "add-prompt" => {
                if args.len() < 5 {
                    return Err(
                        "usage: sigmaos-langchain add-prompt <id> <name> <template> [vars...]"
                            .into(),
                    );
                }
                let vars: Vec<String> = args.iter().skip(5).cloned().collect();
                let prompt = Prompt {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    template: args[3].clone(),
                    input_variables: vars,
                };
                mgr.add_prompt(prompt).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added prompt '{}'", args[1]);
            }
            "remove-prompt" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-langchain remove-prompt <id>".into());
                }
                mgr.remove_prompt(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed prompt '{}'", args[1]);
            }
            "list-prompts" => {
                for p in mgr.list_prompts() {
                    println!("{} — {} — vars: {:?}", p.id, p.name, p.input_variables);
                }
                println!("count: {}", mgr.prompt_count());
            }
            "add-chain" => {
                if args.len() != 6 {
                    return Err("usage: sigmaos-langchain add-chain <id> <name> <model_id> <prompt_id> <memory>".into());
                }
                let chain = Chain {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    model_id: args[3].clone(),
                    prompt_id: args[4].clone(),
                    memory_type: parse_memory_type(&args[5]),
                    messages: vec![],
                };
                mgr.add_chain(chain).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added chain '{}'", args[1]);
            }
            "remove-chain" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-langchain remove-chain <id>".into());
                }
                mgr.remove_chain(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed chain '{}'", args[1]);
            }
            "list-chains" => {
                for c in mgr.list_chains() {
                    println!(
                        "{} — {} — model={} prompt={} memory={:?} messages={}",
                        c.id,
                        c.name,
                        c.model_id,
                        c.prompt_id,
                        c.memory_type,
                        c.messages.len()
                    );
                }
                println!("count: {}", mgr.chain_count());
            }
            "add-message" => {
                if args.len() != 4 {
                    return Err(
                        "usage: sigmaos-langchain add-message <chain_id> <role> <content>".into(),
                    );
                }
                let msg = Message {
                    role: args[2].clone(),
                    content: args[3].clone(),
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                };
                mgr.add_message(&args[1], msg).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added message to chain '{}'", args[1]);
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-langchain: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
