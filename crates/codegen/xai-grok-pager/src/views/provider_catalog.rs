//! Public model metadata from models.dev. No credentials are sent to the
//! directory, and only protocols the Astra sampler actually implements appear.

use super::connect_wizard::{PRESET_DEFS, ProtocolBackend};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(super) struct CatalogProvider {
    pub id: String,
    pub label: String,
    pub url: String,
    pub protocol: ProtocolBackend,
    pub models: Vec<String>,
    pub injects_think_tags: bool,
}

impl CatalogProvider {
    pub fn picker_label(&self) -> String {
        format!("{} ({})  ·  {}", self.label, self.id, self.models.len())
    }
}

pub(super) async fn fetch() -> Result<Vec<CatalogProvider>, String> {
    let client = xai_grok_extra_ca::build_reqwest_client(|builder| {
        builder.timeout(std::time::Duration::from_secs(8))
    })
    .map_err(|error| error.to_string())?;
    let response = client
        .get("https://models.dev/api.json")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    let json: Value = response.json().await.map_err(|error| error.to_string())?;
    let providers = parse(&json);
    if providers.is_empty() {
        return Err("No compatible providers in models.dev".into());
    }
    Ok(providers)
}

fn parse(json: &Value) -> Vec<CatalogProvider> {
    let Some(entries) = json.as_object() else {
        return Vec::new();
    };
    let mut providers = Vec::new();
    for (id, entry) in entries {
        // Match the maintained native presets first.
        // Keep our existing vendor's API version and protocol instead of
        // copying an SDK-specific endpoint that expects different semantics.
        let preset = PRESET_DEFS.iter().find(|preset| preset.id == id);
        let (protocol, url, injects_think_tags) = if let Some(preset) = preset {
            (
                preset.protocol,
                preset.base_url.to_owned(),
                preset.injects_think_tags,
            )
        } else {
            let npm = entry.get("npm").and_then(Value::as_str).unwrap_or("");
            let protocol = match npm {
                "@ai-sdk/anthropic" => ProtocolBackend::Messages,
                "@ai-sdk/openai-compatible"
                | "@ai-sdk/openai"
                | "@openrouter/ai-sdk-provider"
                | "@ai-sdk/xai"
                | "@ai-sdk/groq"
                | "@ai-sdk/mistral"
                | "@ai-sdk/deepseek"
                | "@ai-sdk/cerebras"
                | "@ai-sdk/togetherai"
                | "@ai-sdk/fireworks"
                | "@ai-sdk/perplexity" => ProtocolBackend::ChatCompletions,
                _ => continue,
            };
            // A few SDKs imply their base URL rather than including it.
            let fallback = match id.as_str() {
                "xai" => "https://api.x.ai/v1",
                "groq" => "https://api.groq.com/openai/v1",
                "mistral" => "https://api.mistral.ai/v1",
                "cerebras" => "https://api.cerebras.ai/v1",
                "togetherai" => "https://api.together.xyz/v1",
                "fireworks-ai" => "https://api.fireworks.ai/inference/v1",
                "perplexity" => "https://api.perplexity.ai",
                _ => "",
            };
            (
                protocol,
                entry
                    .get("api")
                    .and_then(Value::as_str)
                    .unwrap_or(fallback)
                    .to_owned(),
                false,
            )
        };
        let Ok(parsed_url) = url::Url::parse(&url) else {
            continue;
        };
        if parsed_url.scheme() != "https"
            || parsed_url.host_str().is_none()
            || !parsed_url.username().is_empty()
            || parsed_url.password().is_some()
            || parsed_url.query().is_some()
            || parsed_url.fragment().is_some()
        {
            continue;
        }
        let Some(models) = entry.get("models").and_then(Value::as_object) else {
            continue;
        };
        let mut models: Vec<String> = models
            .iter()
            .filter_map(|(model_id, meta)| {
                // Astra needs a text model for coding, not an audio/image-only endpoint.
                if meta.get("tool_call").and_then(Value::as_bool) == Some(false) {
                    return None;
                }
                if let Some(output) = meta.pointer("/modalities/output").and_then(Value::as_array)
                    && !output.iter().any(|value| value.as_str() == Some("text"))
                {
                    return None;
                }
                Some(model_id.clone())
            })
            .collect();
        models.sort_unstable();
        models.dedup();
        if models.is_empty() {
            continue;
        }
        let label = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_owned();
        providers.push(CatalogProvider {
            id: id.clone(),
            label,
            url,
            protocol,
            models,
            injects_think_tags,
        });
    }
    providers.sort_by_key(|provider| provider.label.to_lowercase());
    providers
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn supported_providers_infer_protocol_and_skip_non_coding_models() {
        let data = json!({
            "openrouter": {"name": "OpenRouter", "api": "https://openrouter.ai/api/v1", "npm": "@openrouter/ai-sdk-provider",
               "models": {"org/coder": {"tool_call": true}, "image": {"tool_call": false}}},
            "anthropic": {"name": "Anthropic", "npm": "@ai-sdk/anthropic", "models": {"claude": {}}},
            "google": {"name": "Google", "npm": "@ai-sdk/google", "models": {"gemini": {}}},
            "insecure": {"api": "http://example.org", "npm": "@ai-sdk/openai-compatible", "models": {"m": {}}}
        });
        let providers = parse(&data);
        assert_eq!(providers.len(), 2);
        assert_eq!(providers[0].protocol, ProtocolBackend::Messages);
        assert_eq!(providers[1].models, vec!["org/coder"]);
        assert_eq!(providers[1].url, "https://openrouter.ai/api/v1");
    }
}
