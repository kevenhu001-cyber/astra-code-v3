//! User-owned BYOK provider connections and their independently enabled models.
use super::mcp::user_config_path;
use super::persist::{
    atomic_write_secure_string, lock_config_writes, parse_existing_config_toml,
    read_to_string_or_empty,
};
use anyhow::{Context, Result, bail};
use toml::{Value, map::Map};

#[derive(Clone)]
pub struct SavedProvider {
    pub id: String,
    pub base_url: String,
    pub api_backend: String,
    pub api_key: String,
    pub models: Vec<String>,
}

fn table() -> Value {
    Value::Table(Map::new())
}

fn section<'a>(root: &'a mut Value, name: &str) -> Result<&'a mut Map<String, Value>> {
    root.as_table_mut()
        .context("configuration must be a table")?
        .entry(name.to_owned())
        .or_insert_with(table)
        .as_table_mut()
        .with_context(|| format!("{name} must be a table"))
}

fn field<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value.get(name).and_then(Value::as_str)
}

// Stable, compact catalog aliases. The caller checks for collisions before
// modifying any existing entry. Credentials are never part of the identifier.
fn key(prefix: &str, parts: &[&str]) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for part in parts {
        for byte in part.bytes().chain(std::iter::once(0xff)) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    format!("{prefix}-{hash:016x}")
}

fn provider_id(url: &str, backend: &str) -> String {
    key("astra-provider", &[url.trim_end_matches('/'), backend])
}

fn validate_connection(url: &str, backend: &str, api_key: &str) -> Result<()> {
    if !matches!(backend, "chat_completions" | "responses" | "messages") {
        bail!("Unsupported API protocol");
    }
    let parsed = url::Url::parse(url).context("Invalid provider URL")?;
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        bail!("Invalid provider URL");
    }
    if api_key.trim().is_empty() {
        bail!("API key is required");
    }
    Ok(())
}

fn upsert_provider(root: &mut Value, url: &str, backend: &str, api_key: &str) -> Result<String> {
    validate_connection(url, backend, api_key)?;
    let id = provider_id(url, backend);
    let providers = section(root, "model_providers")?;
    if let Some(existing) = providers.get(&id)
        && (field(existing, "base_url").map(|s| s.trim_end_matches('/'))
            != Some(url.trim_end_matches('/'))
            || field(existing, "api_backend") != Some(backend))
    {
        bail!("Provider configuration already exists");
    }
    let entry = providers
        .entry(id.clone())
        .or_insert_with(table)
        .as_table_mut()
        .context("Invalid saved provider")?;
    for (field, value) in [
        ("base_url", url),
        ("api_backend", backend),
        ("api_key", api_key),
    ] {
        entry.insert(field.to_owned(), Value::String(value.to_owned()));
    }
    Ok(id)
}

// Migrate only the old wizard's simple inline BYOK model. Preserve its alias,
// default and model-level settings, including custom display name.
fn migrate_legacy(root: &mut Value) -> Result<()> {
    let Some(legacy) = root
        .get("model")
        .and_then(|m| m.get("astra-custom"))
        .cloned()
    else {
        return Ok(());
    };
    if legacy.get("model_provider").is_some()
        || field(&legacy, "model").is_none()
        || [
            "env_key",
            "auth_provider",
            "api_base_url",
            "auth_scheme",
            "mtls_cert_dir",
            "extra_headers",
            "env_http_headers",
            "query_params",
        ]
        .iter()
        .any(|f| legacy.get(*f).is_some())
    {
        return Ok(());
    }
    let (Some(url), Some(api_key), Some(backend)) = (
        field(&legacy, "base_url"),
        field(&legacy, "api_key"),
        field(&legacy, "api_backend"),
    ) else {
        return Ok(());
    };
    if validate_connection(url, backend, api_key).is_err() {
        return Ok(());
    }
    // If the provider has already been saved, do not replace its current key.
    let id = provider_id(url, backend);
    if root
        .get("model_providers")
        .and_then(|p| p.get(&id))
        .is_none()
    {
        upsert_provider(root, url, backend, api_key)?;
    } else if root
        .get("model_providers")
        .and_then(|p| p.get(&id))
        .is_some_and(|p| {
            field(p, "api_key") != Some(api_key)
                || field(p, "base_url").map(|s| s.trim_end_matches('/'))
                    != Some(url.trim_end_matches('/'))
                || field(p, "api_backend") != Some(backend)
        })
    {
        // A separately configured credential must not silently replace this one.
        return Ok(());
    }
    let entry = section(root, "model")?
        .get_mut("astra-custom")
        .and_then(Value::as_table_mut)
        .context("Invalid legacy model")?;
    for field in ["base_url", "api_backend", "api_key"] {
        entry.remove(field);
    }
    entry.insert("model_provider".into(), Value::String(id));
    Ok(())
}

fn saved_providers(root: &Value) -> Vec<SavedProvider> {
    let Some(providers) = root.get("model_providers").and_then(Value::as_table) else {
        return vec![];
    };
    providers
        .iter()
        .filter_map(|(id, provider)| {
            let base_url = field(provider, "base_url")?;
            let backend = field(provider, "api_backend").unwrap_or("chat_completions");
            let api_key = field(provider, "api_key")?;
            validate_connection(base_url, backend, api_key).ok()?;
            // Discovery uses static API keys; don't misrepresent specialized auth/headers.
            if [
                "auth",
                "auth_provider",
                "env_key",
                "extra_headers",
                "env_http_headers",
                "query_params",
                "api_base_url",
            ]
            .iter()
            .any(|f| provider.get(*f).is_some())
            {
                return None;
            }
            let mut models: Vec<String> = root
                .get("model")
                .and_then(Value::as_table)
                .into_iter()
                .flat_map(|m| m.values())
                .filter(|m| field(m, "model_provider") == Some(id.as_str()))
                .filter_map(|m| field(m, "model").map(str::to_owned))
                .collect();
            models.sort();
            models.dedup();
            Some(SavedProvider {
                id: id.clone(),
                base_url: base_url.into(),
                api_backend: backend.into(),
                api_key: api_key.into(),
                models,
            })
        })
        .collect()
}

fn add_model(root: &mut Value, provider: &str, model: &str, name: &str, think: bool) -> Result<()> {
    if model.trim().is_empty() {
        bail!("Model ID is required");
    }
    if !saved_providers(root).iter().any(|p| p.id == provider) {
        bail!("Provider is no longer configured");
    }
    let models = section(root, "model")?;
    if models
        .values()
        .any(|m| field(m, "model_provider") == Some(provider) && field(m, "model") == Some(model))
    {
        return Ok(());
    }
    let previous_default = models.keys().cloned().collect::<Vec<_>>();
    let alias = key("astra-model", &[provider, model]);
    if models.contains_key(&alias) {
        bail!("Model configuration already exists");
    }
    let mut entry = Map::new();
    for (k, v) in [
        ("model_provider", provider),
        ("model", model),
        ("name", name),
    ] {
        entry.insert(k.into(), Value::String(v.into()));
    }
    entry.insert(
        "injects_think_tags_in_content".into(),
        Value::Boolean(think),
    );
    models.insert(alias.clone(), Value::Table(entry));
    let settings = section(root, "models")?;
    if settings
        .get("default")
        .and_then(Value::as_str)
        .is_none_or(|id| !previous_default.iter().any(|key| key == id))
    {
        settings.insert("default".into(), Value::String(alias));
    }
    Ok(())
}

fn remove_model(root: &mut Value, provider: &str, model: &str) -> Result<()> {
    let connected: Vec<String> = saved_providers(root).into_iter().map(|p| p.id).collect();
    let models = section(root, "model")?;
    let aliases: Vec<String> = models
        .iter()
        .filter(|(_, m)| {
            field(m, "model_provider") == Some(provider) && field(m, "model") == Some(model)
        })
        .map(|(key, _)| key.clone())
        .collect();
    for alias in &aliases {
        models.remove(alias);
    }
    // If the default was removed, select another connected user model; with
    // no remaining connected model, clear the default and keep the provider.
    let next = models
        .iter()
        .find(|(_, m)| {
            field(m, "model_provider").is_some_and(|id| connected.iter().any(|p| p == id))
                || field(m, "api_key").is_some_and(|key| !key.trim().is_empty())
                || m.get("env_key").is_some()
        })
        .map(|(id, _)| id.clone());
    let settings = section(root, "models")?;
    if settings
        .get("default")
        .and_then(Value::as_str)
        .is_some_and(|id| aliases.iter().any(|a| a == id))
    {
        settings.remove("default");
        if let Some(next) = next {
            settings.insert("default".into(), Value::String(next));
        }
    }
    Ok(())
}

fn read_root() -> Result<Value> {
    let source = read_to_string_or_empty(&user_config_path())?;
    // Never include parser excerpts (which can contain credentials) in errors.
    parse_existing_config_toml(&source)
        .map_err(|_| anyhow::anyhow!("Invalid config.toml; fix its syntax before retrying"))
}

pub fn list_saved_providers() -> Result<Vec<SavedProvider>> {
    let mut root = read_root()?;
    migrate_legacy(&mut root)?;
    Ok(saved_providers(&root))
}

async fn edit<T>(f: impl FnOnce(&mut Value) -> Result<T>) -> Result<T> {
    let _guard = lock_config_writes().await?;
    let config = crate::config::load_agent_config_disk_only()
        .map_err(|_| anyhow::anyhow!("Could not load effective provider policy"))?;
    if config.grok_com_config.api_key_auth_disabled()
        || matches!(
            config.grok_com_config.preferred_method,
            Some(xai_grok_login::PreferredAuthMethod::Oidc)
        )
    {
        bail!("Provider API keys are disabled by configuration or administrator policy");
    }
    let mut root = read_root()?;
    migrate_legacy(&mut root)?;
    let result = f(&mut root)?;
    atomic_write_secure_string(&user_config_path(), &toml::to_string_pretty(&root)?)?;
    Ok(result)
}

pub async fn save_provider(url: String, backend: String, api_key: String) -> Result<String> {
    edit(|root| upsert_provider(root, &url, &backend, &api_key)).await
}

pub async fn add_provider_model(
    provider: String,
    model: String,
    name: String,
    think: bool,
) -> Result<()> {
    edit(|root| add_model(root, &provider, &model, &name, think)).await
}

pub async fn remove_provider_model(provider: String, model: String) -> Result<()> {
    edit(|root| remove_model(root, &provider, &model)).await
}

pub async fn connect_provider_model(
    url: String,
    backend: String,
    api_key: String,
    model: String,
    name: String,
    think: bool,
) -> Result<()> {
    edit(|root| {
        let provider = upsert_provider(root, &url, &backend, &api_key)?;
        add_model(root, &provider, &model, &name, think)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_connections_and_models() {
        let mut root = table();
        let provider = upsert_provider(
            &mut root,
            "https://openrouter.ai/api/v1",
            "chat_completions",
            "test-key",
        )
        .unwrap();
        assert!(saved_providers(&root)[0].models.is_empty());
        add_model(&mut root, &provider, "vendor/a", "A", false).unwrap();
        add_model(&mut root, &provider, "vendor/b", "B", false).unwrap();
        add_model(&mut root, &provider, "vendor/a", "A", false).unwrap();
        assert_eq!(saved_providers(&root)[0].models, ["vendor/a", "vendor/b"]);
        let other = upsert_provider(
            &mut root,
            "https://other.example/v1",
            "chat_completions",
            "other-key",
        )
        .unwrap();
        add_model(&mut root, &other, "vendor/a", "Other A", false).unwrap();
        remove_model(&mut root, &provider, "vendor/a").unwrap();
        let default = field(root.get("models").unwrap(), "default").unwrap();
        assert!(root["model"].get(default).is_some());
        remove_model(&mut root, &provider, "vendor/b").unwrap();
        let saved = saved_providers(&root);
        let p = saved.iter().find(|p| p.id == provider).unwrap();
        assert_eq!(p.api_key, "test-key");
        assert!(p.models.is_empty());
        assert_eq!(
            saved.iter().find(|p| p.id == other).unwrap().models,
            ["vendor/a"]
        );
        add_model(&mut root, &provider, "vendor/new", "New", false).unwrap();
        assert!(
            root["model"]
                .as_table()
                .unwrap()
                .values()
                .all(|m| m.get("api_key").is_none())
        );
    }
    #[test]
    fn last_model_removal_retains_provider_and_allows_adding_again() {
        let mut root = table();
        let provider =
            upsert_provider(&mut root, "https://example.com/v1", "responses", "test-key").unwrap();
        add_model(&mut root, &provider, "first", "First", false).unwrap();
        remove_model(&mut root, &provider, "first").unwrap();
        assert!(root["models"].get("default").is_none());
        assert!(saved_providers(&root)[0].models.is_empty());
        assert_eq!(saved_providers(&root)[0].api_key, "test-key");
        add_model(&mut root, &provider, "second", "Second", false).unwrap();
        assert!(root["models"].get("default").is_some());
    }

    #[test]
    fn legacy_migration_preserves_alias_and_default() {
        let mut root: Value = toml::from_str(
            r#"
            [models]
            default = "astra-custom"
            [model.astra-custom]
            model = "vendor/old"
            name = "Old"
            api_key = "old-key"
            base_url = "https://openrouter.ai/api/v1"
            api_backend = "chat_completions"
            injects_think_tags_in_content = true
        "#,
        )
        .unwrap();
        migrate_legacy(&mut root).unwrap();
        migrate_legacy(&mut root).unwrap();
        let saved = saved_providers(&root);
        assert_eq!(saved[0].models, ["vendor/old"]);
        assert_eq!(field(&root["models"], "default"), Some("astra-custom"));
        assert_eq!(
            root["model"]["astra-custom"]["injects_think_tags_in_content"].as_bool(),
            Some(true)
        );
        assert!(root["model"]["astra-custom"].get("api_key").is_none());
    }
}
