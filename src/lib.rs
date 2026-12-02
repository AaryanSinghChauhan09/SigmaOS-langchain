// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-langchain: Langchain component model.
//!
//! Langchain framework with models, prompts, memory, chains, and tool integration.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ModelType {
    OpenAI,
    Anthropic,
    Local,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MemoryType {
    None,
    Buffer,
    Summary,
    Vector,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub kind: ModelType,
    pub api_endpoint: String,
    pub max_tokens: u32,
    pub temperature: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Prompt {
    pub id: String,
    pub name: String,
    pub template: String,
    pub input_variables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Chain {
    pub id: String,
    pub name: String,
    pub model_id: String,
    pub prompt_id: String,
    pub memory_type: MemoryType,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LangchainError {
    EmptyModelName,
    EmptyApiEndpoint,
    DuplicateModel(String),
    ModelNotFound(String),
    EmptyPromptName,
    EmptyTemplate,
    DuplicatePrompt(String),
    PromptNotFound(String),
    EmptyChainName,
    DuplicateChain(String),
    ChainNotFound(String),
}

impl fmt::Display for LangchainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyModelName => write!(f, "model name must not be empty"),
            Self::EmptyApiEndpoint => write!(f, "API endpoint must not be empty"),
            Self::DuplicateModel(id) => write!(f, "duplicate model {id}"),
            Self::ModelNotFound(id) => write!(f, "model not found {id}"),
            Self::EmptyPromptName => write!(f, "prompt name must not be empty"),
            Self::EmptyTemplate => write!(f, "template must not be empty"),
            Self::DuplicatePrompt(id) => write!(f, "duplicate prompt {id}"),
            Self::PromptNotFound(id) => write!(f, "prompt not found {id}"),
            Self::EmptyChainName => write!(f, "chain name must not be empty"),
            Self::DuplicateChain(id) => write!(f, "duplicate chain {id}"),
            Self::ChainNotFound(id) => write!(f, "chain not found {id}"),
        }
    }
}

impl std::error::Error for LangchainError {}

pub struct Langchain {
    models: BTreeMap<String, Model>,
    prompts: BTreeMap<String, Prompt>,
    chains: BTreeMap<String, Chain>,
}

impl Langchain {
    pub fn new() -> Self {
        Self {
            models: BTreeMap::new(),
            prompts: BTreeMap::new(),
            chains: BTreeMap::new(),
        }
    }

    pub fn add_model(&mut self, model: Model) -> Result<(), LangchainError> {
        if model.name.trim().is_empty() {
            return Err(LangchainError::EmptyModelName);
        }
        if model.api_endpoint.trim().is_empty() {
            return Err(LangchainError::EmptyApiEndpoint);
        }
        let id = model.id.clone();
        if self.models.contains_key(&id) {
            return Err(LangchainError::DuplicateModel(id.clone()));
        }
        self.models.insert(id, model);
        Ok(())
    }

    pub fn remove_model(&mut self, id: &str) -> Result<(), LangchainError> {
        if !self.models.contains_key(id) {
            return Err(LangchainError::ModelNotFound(id.into()));
        }
        self.models.remove(id);
        Ok(())
    }

    pub fn get_model(&self, id: &str) -> Option<&Model> {
        self.models.get(id)
    }

    pub fn list_models(&self) -> impl Iterator<Item = &Model> {
        self.models.values()
    }

    pub fn model_count(&self) -> usize {
        self.models.len()
    }

    pub fn add_prompt(&mut self, prompt: Prompt) -> Result<(), LangchainError> {
        if prompt.name.trim().is_empty() {
            return Err(LangchainError::EmptyPromptName);
        }
        if prompt.template.trim().is_empty() {
            return Err(LangchainError::EmptyTemplate);
        }
        let id = prompt.id.clone();
        if self.prompts.contains_key(&id) {
            return Err(LangchainError::DuplicatePrompt(id.clone()));
        }
        self.prompts.insert(id, prompt);
        Ok(())
    }

    pub fn remove_prompt(&mut self, id: &str) -> Result<(), LangchainError> {
        if !self.prompts.contains_key(id) {
            return Err(LangchainError::PromptNotFound(id.into()));
        }
        self.prompts.remove(id);
        Ok(())
    }

    pub fn get_prompt(&self, id: &str) -> Option<&Prompt> {
        self.prompts.get(id)
    }

    pub fn list_prompts(&self) -> impl Iterator<Item = &Prompt> {
        self.prompts.values()
    }

    pub fn prompt_count(&self) -> usize {
        self.prompts.len()
    }

    pub fn add_chain(&mut self, chain: Chain) -> Result<(), LangchainError> {
        if chain.name.trim().is_empty() {
            return Err(LangchainError::EmptyChainName);
        }
        let id = chain.id.clone();
        if self.chains.contains_key(&id) {
            return Err(LangchainError::DuplicateChain(id.clone()));
        }
        self.chains.insert(id, chain);
        Ok(())
    }

    pub fn remove_chain(&mut self, id: &str) -> Result<(), LangchainError> {
        if !self.chains.contains_key(id) {
            return Err(LangchainError::ChainNotFound(id.into()));
        }
        self.chains.remove(id);
        Ok(())
    }

    pub fn get_chain(&self, id: &str) -> Option<&Chain> {
        self.chains.get(id)
    }

    pub fn get_chain_mut(&mut self, id: &str) -> Option<&mut Chain> {
        self.chains.get_mut(id)
    }

    pub fn list_chains(&self) -> impl Iterator<Item = &Chain> {
        self.chains.values()
    }

    pub fn chain_count(&self) -> usize {
        self.chains.len()
    }

    pub fn add_message(&mut self, chain_id: &str, message: Message) -> Result<(), LangchainError> {
        let chain = self
            .chains
            .get_mut(chain_id)
            .ok_or_else(|| LangchainError::ChainNotFound(chain_id.into()))?;
        chain.messages.push(message);
        Ok(())
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_LANGCHAIN_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/langchain.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            models: BTreeMap<String, Model>,
            prompts: BTreeMap<String, Prompt>,
            chains: BTreeMap<String, Chain>,
        }
        let d = Disk {
            models: self.models.clone(),
            prompts: self.prompts.clone(),
            chains: self.chains.clone(),
        };
        let j = serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // langchain state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            models: BTreeMap<String, Model>,
            prompts: BTreeMap<String, Prompt>,
            chains: BTreeMap<String, Chain>,
        }
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let d: Disk = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            models: d.models,
            prompts: d.prompts,
            chains: d.chains,
        })
    }
}

impl Default for Langchain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let m = Langchain::new();
        assert_eq!(m.model_count(), 0);
        assert_eq!(m.prompt_count(), 0);
        assert_eq!(m.chain_count(), 0);
    }

    #[test]
    fn test_add_model() {
        let mut m = Langchain::new();
        let model = Model {
            id: "m1".into(),
            name: "GPT-4".into(),
            kind: ModelType::OpenAI,
            api_endpoint: "https://api.openai.com/v1".into(),
            max_tokens: 4096,
            temperature: 0.7,
        };
        m.add_model(model).unwrap();
        assert_eq!(m.model_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = Langchain::new();
        let model = Model {
            id: "m1".into(),
            name: "".into(),
            kind: ModelType::OpenAI,
            api_endpoint: "https://api.openai.com/v1".into(),
            max_tokens: 4096,
            temperature: 0.7,
        };
        assert!(m.add_model(model).is_err());
    }

    #[test]
    fn test_add_prompt() {
        let mut m = Langchain::new();
        let prompt = Prompt {
            id: "p1".into(),
            name: "Chat".into(),
            template: "Hello {name}".into(),
            input_variables: vec!["name".into()],
        };
        m.add_prompt(prompt).unwrap();
        assert_eq!(m.prompt_count(), 1);
    }

    #[test]
    fn test_empty_template_rejected() {
        let mut m = Langchain::new();
        let prompt = Prompt {
            id: "p1".into(),
            name: "Chat".into(),
            template: "".into(),
            input_variables: vec![],
        };
        assert!(m.add_prompt(prompt).is_err());
    }

    #[test]
    fn test_add_chain() {
        let mut m = Langchain::new();
        let chain = Chain {
            id: "c1".into(),
            name: "ChatBot".into(),
            model_id: "m1".into(),
            prompt_id: "p1".into(),
            memory_type: MemoryType::Buffer,
            messages: vec![],
        };
        m.add_chain(chain).unwrap();
        assert_eq!(m.chain_count(), 1);
    }

    #[test]
    fn test_add_message() {
        let mut m = Langchain::new();
        let chain = Chain {
            id: "c1".into(),
            name: "ChatBot".into(),
            model_id: "m1".into(),
            prompt_id: "p1".into(),
            memory_type: MemoryType::Buffer,
            messages: vec![],
        };
        m.add_chain(chain).unwrap();
        let msg = Message {
            role: "user".into(),
            content: "Hello".into(),
            timestamp: 1,
        };
        m.add_message("c1", msg).unwrap();
        assert_eq!(m.get_chain("c1").unwrap().messages.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut m = Langchain::new();
        let model = Model {
            id: "m1".into(),
            name: "GPT-4".into(),
            kind: ModelType::OpenAI,
            api_endpoint: "https://api.openai.com/v1".into(),
            max_tokens: 4096,
            temperature: 0.7,
        };
        m.add_model(model).unwrap();
        let path = PathBuf::from("/tmp/test-langchain.json");
        m.save_to(&path).unwrap();
        let m2 = Langchain::load_from(&path).unwrap();
        assert_eq!(m2.model_count(), 1);
        std::fs::remove_file(path).ok();
    }
}
