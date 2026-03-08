use anyhow::Result;
use log::{info, warn, error};
use crate::config::AppConfig;
use crate::mqtt::MqttClient;
use crate::llm::LlmClient;

pub struct Agent {
    config: AppConfig,
    mqtt: MqttClient,
    llm: LlmClient,
}

impl Agent {
    pub async fn new(config: AppConfig) -> Result<Self> {
        let mqtt = MqttClient::new(&config.mqtt).await?;
        let llm = LlmClient::new(&config)?;

        Ok(Self {
            config,
            mqtt,
            llm,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        info!("Agent loop started...");
        
        // Subscribe to input topic
        self.mqtt.subscribe().await?;

        loop {
            // Wait for next MQTT message
            match self.mqtt.next_message().await {
                Ok((topic, payload)) => {
                    info!("Received message on {}: {}", topic, payload);
                    
                    // Process message
                    if let Err(e) = self.process_message(&topic, &payload).await {
                        error!("Error processing message: {:?}", e);
                    }
                }
                Err(e) => {
                    error!("MQTT error: {:?}", e);
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                }
            }
        }
    }

    async fn process_message(&self, topic: &str, payload: &str) -> Result<()> {
        // Simple logic: if message is on input topic, send to LLM and reply to output topic
        // We can parse the topic to extract a request ID or session ID if needed.
        // For now, assume topic is mqclaw/input/{session_id}
        
        let parts: Vec<&str> = topic.split('/').collect();
        let session_id = parts.last().unwrap_or(&"default");

        // Call LLM
        let response = self.llm.chat(payload).await?;
        
        // Publish response
        let output_topic = format!("output/{}", session_id);
        self.mqtt.publish(&output_topic, &response).await?;

        Ok(())
    }
}
