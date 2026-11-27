#![forbid(unsafe_code)]
//! SigmaOS LangChain integration: LLM chain and prompt template management.
use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum LangchainError {
    #[error("chain not found: {0}")] ChainNotFound(String),
    #[error("invalid template: {0}")] InvalidTemplate(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LlmProvider { OpenAI, Anthropic, Ollama, HuggingFace }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate { pub name: String, pub template: String, pub variables: Vec<String> }
impl PromptTemplate {
    pub fn new(name: &str, template: &str, variables: Vec<&str>) -> Result<Self, LangchainError> {
        if template.is_empty() { return Err(LangchainError::InvalidTemplate("template cannot be empty".into())); }
        Ok(Self { name: name.into(), template: template.into(), variables: variables.into_iter().map(String::from).collect() })
    }
    pub fn render(&self, values: &[(&str, &str)]) -> String {
        let mut result = self.template.clone();
        for (k, v) in values { result = result.replace(&format!("{{{{{}}}}}", k), v); }
        result
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LangChain { pub id: String, pub provider: LlmProvider, pub template: PromptTemplate, pub temperature: f32 }
impl LangChain {
    pub fn new(id: &str, provider: LlmProvider, template: PromptTemplate) -> Self {
        Self { id: id.into(), provider, template, temperature: 0.7 }
    }
    pub fn with_temperature(mut self, t: f32) -> Self { self.temperature = t; self }
}

pub struct LangchainManager { chains: Vec<LangChain> }
impl LangchainManager {
    pub fn new() -> Self { Self { chains: vec![] } }
    pub fn add_chain(&mut self, c: LangChain) { self.chains.push(c); }
    pub fn get_chain(&self, id: &str) -> Result<&LangChain, LangchainError> {
        self.chains.iter().find(|c| c.id == id).ok_or_else(|| LangchainError::ChainNotFound(id.into()))
    }
    pub fn list_chains(&self) -> &[LangChain] { &self.chains }
}
impl Default for LangchainManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_chain_aaa() {
        // Arrange
        let mut mgr = LangchainManager::new();
        let tmpl = PromptTemplate::new("qa", "Answer: {{question}}", vec!["question"]).unwrap();
        let chain = LangChain::new("qa-chain", LlmProvider::OpenAI, tmpl).with_temperature(0.5);
        // Act
        mgr.add_chain(chain);
        // Assert
        assert_eq!(mgr.get_chain("qa-chain").unwrap().temperature, 0.5);
    }
    #[test]
    fn test_template_render_aaa() {
        // Arrange
        let tmpl = PromptTemplate::new("greeting", "Hello, {{name}}!", vec!["name"]).unwrap();
        // Act
        let rendered = tmpl.render(&[("name", "SigmaOS")]);
        // Assert
        assert_eq!(rendered, "Hello, SigmaOS!");
    }
    #[test]
    fn test_chain_not_found_aaa() {
        // Arrange
        let mgr = LangchainManager::new();
        // Act / Assert
        assert!(matches!(mgr.get_chain("missing"), Err(LangchainError::ChainNotFound(_))));
    }
    #[test]
    fn test_invalid_template_aaa() {
        // Arrange / Act
        let result = PromptTemplate::new("bad", "", vec![]);
        // Assert
        assert!(matches!(result, Err(LangchainError::InvalidTemplate(_))));
    }
}
