use serde::Deserialize;
use anyhow::Result;
use config::{Config, File};
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub mqtt: MqttConfig,
    pub llm: LlmConfig,
    pub agent: AgentConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct MqttConfig {
    pub broker_url: String,
    pub port: u16,
    pub client_id: String,
    pub topic_prefix: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LlmConfig {
    pub api_key: String,
    pub model: String,
    pub api_base: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AgentConfig {
    pub system_prompt: String,
    pub max_tokens: u16,
}

pub fn load_config(path: &str) -> Result<AppConfig> {
    let settings = Config::builder()
        // Start with default configuration
        .set_default("mqtt.broker_url", "localhost")?
        .set_default("mqtt.port", 1883)?
        .set_default("mqtt.client_id", "mqclaw_agent")?
        .set_default("mqtt.topic_prefix", "mqclaw")?
        .set_default("llm.model", "gpt-3.5-turbo")?
        .set_default("agent.max_tokens", 1024)?
        .set_default("agent.system_prompt", "You are MQclaw, a helpful AI assistant.")?
        
        // Add in settings from the config file
        .add_source(File::with_name(path).required(false))
        
        // Add in settings from environment variables (with a prefix of MQCLAW)
        .add_source(config::Environment::with_prefix("MQCLAW").separator("__"))
        .build()?;

    Ok(settings.try_deserialize::<AppConfig>()?)
}
