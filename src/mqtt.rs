use anyhow::Result;
use rumqttc::{AsyncClient, MqttOptions, QoS, Event, Packet};
use tokio::task;
use std::time::Duration;
use log::{info, error};

pub struct MqttClient {
    client: AsyncClient,
    eventloop: rumqttc::EventLoop,
    topic_prefix: String,
}

impl MqttClient {
    pub async fn new(config: &crate::config::MqttConfig) -> Result<Self> {
        let mut mqttoptions = MqttOptions::new(&config.client_id, &config.broker_url, config.port);
        mqttoptions.set_keep_alive(Duration::from_secs(5));
        
        if let (Some(u), Some(p)) = (&config.username, &config.password) {
            mqttoptions.set_credentials(u, p);
        }

        let (client, eventloop) = AsyncClient::new(mqttoptions, 10);
        
        Ok(Self {
            client,
            eventloop,
            topic_prefix: config.topic_prefix.clone(),
        })
    }

    pub async fn subscribe(&mut self) -> Result<()> {
        let topic = format!("{}/input/#", self.topic_prefix);
        self.client.subscribe(&topic, QoS::AtMostOnce).await?;
        info!("Subscribed to topic: {}", topic);
        Ok(())
    }

    pub async fn publish(&self, topic_suffix: &str, payload: &str) -> Result<()> {
        let topic = format!("{}/{}", self.topic_prefix, topic_suffix);
        self.client.publish(&topic, QoS::AtMostOnce, false, payload.as_bytes()).await?;
        info!("Published to topic: {}", topic);
        Ok(())
    }

    pub async fn next_message(&mut self) -> Result<(String, String)> {
        loop {
            match self.eventloop.poll().await {
                Ok(Event::Incoming(Packet::Publish(p))) => {
                    let topic = p.topic;
                    let payload = String::from_utf8_lossy(&p.payload).to_string();
                    return Ok((topic, payload));
                }
                Ok(_) => continue,
                Err(e) => {
                    error!("MQTT Connection error: {:?}", e);
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    // In a real app, handle reconnection logic or error propagation
                    continue;
                }
            }
        }
    }
}
