use anyhow::Result;
use async_openai::{
    types::{ChatCompletionRequestMessage, CreateChatCompletionRequestArgs, Role},
    Client,
    config::OpenAIConfig,
};
use log::info;

pub struct LlmClient {
    client: Client<OpenAIConfig>,
    model: String,
    system_prompt: String,
    max_tokens: u16,
}

impl LlmClient {
    pub fn new(config: &crate::config::AppConfig) -> Result<Self> {
        let mut client_config = OpenAIConfig::new()
            .with_api_key(&config.llm.api_key);

        if let Some(base) = &config.llm.api_base {
            client_config = client_config.with_api_base(base);
        }

        let client = Client::with_config(client_config);

        Ok(Self {
            client,
            model: config.llm.model.clone(),
            system_prompt: config.agent.system_prompt.clone(),
            max_tokens: config.agent.max_tokens,
        })
    }

    pub async fn chat(&self, user_message: &str) -> Result<String> {
        let request = CreateChatCompletionRequestArgs::default()
            .model(&self.model)
            .messages([
                ChatCompletionRequestMessage {
                    role: Role::System,
                    content: self.system_prompt.clone(),
                    name: None,
                },
                ChatCompletionRequestMessage {
                    role: Role::User,
                    content: user_message.to_string(),
                    name: None,
                },
            ])
            .max_tokens(self.max_tokens)
            .build()?;

        info!("Sending request to LLM...");
        let response = self.client.chat().create(request).await?;

        let content = response.choices.first()
            .and_then(|choice| choice.message.content.clone())
            .unwrap_or_default();

        Ok(content)
    }
}
