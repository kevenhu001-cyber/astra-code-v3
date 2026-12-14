# Configure a model provider

Astra does not require a user account. Install the CLI, enter `astra` in a
terminal, and follow the guided provider setup.

1. **Provider** — select a built-in preset or press Ctrl+D to browse the
   public models.dev directory. Ctrl+E opens the advanced fields, including
   Base URL and API protocol (Chat Completions, Responses, or Messages).
2. **API key** — paste your provider's key; the value is masked by default.
   For a local loopback server, you may leave the key blank.
3. **Model** — discover models from the provider or enter a model ID
   manually. If live discovery is unsupported, the public directory can
   supply an unverified list. Press Ctrl+S to save and start Astra.

The models.dev request contains no credentials. Astra sends API keys only
to the chosen model provider, not to the model directory. Built-in presets
and manually entered endpoints are available if the directory cannot load.

Run `astra configure` to reopen the standalone terminal form. During a
session, `/connect` opens the same form; restart Astra after saving.
The chosen provider is saved atomically in `~/.astra/config.toml` with
restricted file permissions. The model is selected by default.

For non-interactive usage, configure the provider once interactively or
set model credentials directly:

```toml
[models]
default = "my-provider"

[model.my-provider]
name = "My Model"
model = "provider-model-id"
base_url = "https://your-provider.example/v1"
api_backend = "chat_completions"
env_key = "MY_PROVIDER_API_KEY"
```

Set the referenced environment variable before launching Astra.
Existing model configuration and `XAI_API_KEY` are also supported.
An old account token does not replace model provider credentials. An
administrator requirement that disables API keys cannot be overridden
through this wizard.

For more advanced settings, see [Custom models](11-custom-models.md).
