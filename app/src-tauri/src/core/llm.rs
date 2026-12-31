use serde::{Deserialize, Serialize};
use serde_json::json;
use std::time::{Duration, Instant};

use super::config::AppConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct LlmReply {
    pub content: String,
    pub latency_ms: f64,
}

pub fn generate_session_token() -> Result<String, String> {
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf).map_err(|e| format!("Failed generating token: {e}"))?;
    Ok(hex::encode(buf))
}

#[derive(Clone)]
pub struct LocalLlmClient {
    client: reqwest::Client,
}

impl LocalLlmClient {
    pub fn new(timeout_secs: u64) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_secs.max(1)))
            .build()
            .map_err(|e| format!("Failed building HTTP client: {e}"))?;
        Ok(Self { client })
    }

    pub async fn chat(
        &self,
        cfg: &AppConfig,
        messages: &[ChatMessage],
        token: &str,
    ) -> Result<LlmReply, String> {
        let tier = cfg
            .current_tier()
            .ok_or_else(|| "Active model tier not found in config.".to_string())?;
        let mut body = json!({
            "model": tier.model_id,
            "messages": messages,
            "temperature": cfg.llm_server.temperature,
            "max_tokens": cfg.llm_server.max_tokens,
            "stream": false
        });
        if !tier.thinking_enabled {
            body["chat_template_kwargs"] = json!({ "enable_thinking": false });
        }

        let t0 = Instant::now();
        let mut req = self.client.post(cfg.llm_server.url()).json(&body);
        if !token.is_empty() {
            req = req.bearer_auth(token);
        }

        let resp = req.send().await.map_err(|e| {
            format!(
                "Local LLM server unreachable at {}: {e}",
                cfg.llm_server.url()
            )
        })?;
        if !resp.status().is_success() {
            return Err(format!("Local LLM server returned HTTP {}", resp.status()));
        }
        let data: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Invalid JSON from local LLM server: {e}"))?;
        let content = data["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| "Malformed LLM response (missing choices[0].message.content).".to_string())?
            .to_string();

        Ok(LlmReply {
            content,
            latency_ms: (t0.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0,
        })
    }

    pub async fn check_health(&self, cfg: &AppConfig, token: &str) -> bool {
        let url = format!("http://{}:{}/health", cfg.llm_server.host, cfg.llm_server.port);
        let mut req = self.client.get(url).timeout(Duration::from_secs(2));
        if !token.is_empty() {
            req = req.bearer_auth(token);
        }
        req.send().await.map(|r| r.status().is_success()).unwrap_or(false)
    }
}
