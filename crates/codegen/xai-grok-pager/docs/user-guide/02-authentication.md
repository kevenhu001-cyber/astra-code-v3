# Configure a model provider

Astra does not require a user account. Install the CLI, enter `astra` in a
terminal, and follow the guided provider setup.

1. **Configure a provider** — choose a preset or press Ctrl+D for models.dev.
   Ctrl+E opens advanced settings for the endpoint and protocol. Paste your
   key (masked by default) and press Enter or Ctrl+S to save the connection.
   Local loopback endpoints may leave the key blank.
2. **Add models** — Astra opens the provider's available model list. Search
   and press Enter on any model to add it; enabled models have a check mark.
   Add multiple models without re-entering the API key. If discovery is
   unavailable, press Esc and type a model ID manually.
3. **Manage models later** — run `astra configure`, `/connect`, or open **Providers & models** in Settings. Choose a
   saved provider (Ctrl+P) and add more models. Press Ctrl+R to see and
   remove enabled models. Removing even the last model keeps the provider
   connection intact. Press Esc to return to saved providers and Esc again
   to leave the manager. Restart Astra after changing models in a session.

The public models.dev directory never receives API keys; live discovery uses
the configured provider endpoint. Directory fallback is explicitly unverified.
The first enabled model becomes the default, and removing the default selects
another configured model if available.

Providers and models are stored separately in `~/.astra/config.toml` with
restricted file permissions. Models share credentials via `model_provider`,
so adding or removing models does not overwrite other connections. The old
single-model wizard configuration is migrated without changing its alias.
Advanced manually configured authentication helpers remain supported through
the configuration file.

For non-interactive usage, configure the provider once interactively or
set model credentials directly:

```toml
[model_providers.my-provider]
base_url = "https://your-provider.example/v1"
api_backend = "chat_completions"
env_key = "MY_PROVIDER_API_KEY"

[models]
default = "my-model"

[model.my-model]
name = "My Model"
model = "provider-model-id"
model_provider = "my-provider"
```

Set the referenced environment variable before launching Astra.
Existing model configuration and `XAI_API_KEY` are also supported.
An old account token does not replace model provider credentials. An
administrator requirement that disables API keys cannot be overridden
through this wizard.

For more advanced settings, see [Custom models](11-custom-models.md).

