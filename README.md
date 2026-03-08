# MQclaw 🦀

**MQclaw** is an ultra-lightweight, Rust-based AI agent designed to run seamlessly on Home Assistant OS and other low-resource environments. It acts as a bridge between your smart home (via MQTT) and powerful Large Language Models (LLMs), enabling intelligent automation and natural language interaction.

## 🚀 Features

*   **Ultra-Lightweight**: Built with Rust for minimal memory footprint and high performance, perfect for Raspberry Pi and other SBCs.
*   **MQTT Integration**: Native MQTT support for easy integration with Home Assistant, Node-RED, and other IoT platforms.
*   **LLM Power**: Supports OpenAI-compatible APIs (OpenAI, LocalAI, Ollama, vLLM, etc.) for flexible AI backend choices.
*   **Configurable**: easy configuration via environment variables or configuration files.
*   **Event-Driven**: Reacts to MQTT messages instantly to process requests.

## 📦 Getting Started

### Prerequisites

*   **Rust**: You need the Rust toolchain installed. [Install Rust](https://www.rust-lang.org/tools/install).
*   **MQTT Broker**: An MQTT broker (like Mosquitto) running and accessible.
*   **LLM API Key**: An API key for an OpenAI-compatible service (OpenAI, DeepSeek, etc.) or a local LLM endpoint.

### Installation

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/loyalhow/MQclaw.git
    cd MQclaw
    ```

2.  **Configure**:
    Copy the example environment file and update it with your credentials:
    ```bash
    cp .env.example .env
    # Edit .env with your favorite editor
    ```

    **Example `.env`**:
    ```ini
    MQCLAW__MQTT__BROKER_URL=localhost
    MQCLAW__MQTT__PORT=1883
    MQCLAW__MQTT__CLIENT_ID=mqclaw_agent
    MQCLAW__MQTT__TOPIC_PREFIX=mqclaw
    MQCLAW__LLM__API_KEY=sk-your-api-key
    MQCLAW__LLM__MODEL=gpt-3.5-turbo
    MQCLAW__AGENT__MAX_TOKENS=1024
    MQCLAW__AGENT__SYSTEM_PROMPT="You are MQclaw, a helpful AI assistant for Home Assistant."
    ```

3.  **Build and Run**:
    ```bash
    cargo run --release
    ```

## 🛠️ Usage

Once MQclaw is running, it subscribes to `mqclaw/input/#`. You can interact with it by publishing messages to this topic.

**Input**:
Publish a message to `mqclaw/input/session1`:
```text
Hello, who are you?
```

**Output**:
MQclaw will process the request and publish the response to `mqclaw/output/session1`:
```text
I am MQclaw, your AI assistant running on Home Assistant. How can I help you today?
```

### Home Assistant Integration

You can easily integrate MQclaw into Home Assistant using an MQTT Text entity configuration in your `configuration.yaml` or via MQTT Discovery (coming soon).

## 🗺️ Roadmap

- [ ] **Function Calling**: Enable the AI to control Home Assistant entities (turn on lights, check sensors) directly.
- [ ] **Home Assistant Auto-Discovery**: Automatically register the agent as a device in Home Assistant.
- [ ] **Context Awareness**: Maintain conversation history for more natural interactions.
- [ ] **Cross-Compilation**: Pre-built binaries for `aarch64` (Raspberry Pi) and `x86_64` (HAOS).
- [ ] **MCP Support**: Integrate Model Context Protocol for extensible tools.

## 📄 License

MIT License
