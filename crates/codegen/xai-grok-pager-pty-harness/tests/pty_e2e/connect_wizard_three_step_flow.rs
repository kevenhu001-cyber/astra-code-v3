// Per-test-case module for the `pty_e2e` integration test crate.
//
// Drives the `/connect` slash command through the guided wizard: types
// `/connect`, waits for the modal, cycles the preset Down to `custom` (which
// expands the advanced rows), then Tabs Preset -> Base URL -> Protocol ->
// API key -> Model ID, submits, and asserts the connect persisted the new
// provider and independently enabled models under `~/.astra/config.toml`.
//
// Skipped by default (`#[ignore]`) like the other `pty_e2e` cases — it
// needs a built pager binary and a `models.json` writeable HOME. Run with
// `cargo test --test pty_e2e -- --ignored connect_wizard`.
#[allow(unused_imports)]
use super::common::*;
use std::time::Duration;

/// Title of the wizard (see `views::connect_wizard::render_wizard`).
/// Rendered in the modal border; only the wizard ever writes that exact
/// phrase, so it's a stable "modal is open" gate.
const WIZARD_TITLE_SENTINEL: &str = "Astra · Providers & models";

/// Total time budget for the three-step flow + persistence. The wizard
/// itself is snappy (no network), but the persistence side runs through
/// the shell config writer which can take a few hundred ms under the
/// parallel pty_e2e suite.
const WIZARD_TIMEOUT: Duration = Duration::from_secs(30);

/// Drive `/connect` through the wizard with a custom (user-typed) URL,
/// model id, and API key, then assert the result landed in
/// `~/.astra/config.toml` and that the model picker would see it.
///
/// Uses a `custom` preset so the URL field starts empty and the test
/// exercises the free-form path (the most common case for BYOK endpoints
/// outside the built-in vendor list). The non-custom preset path is
/// covered by the unit tests in `views::connect_wizard::tests` and the
/// `run()` tests in `slash::commands::connect`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn connect_wizard_three_step_flow_persists_config() {
    let content = ContentController::start().await.expect("start content");

    let binary = pager_binary().expect("resolve pager binary");
    let mut harness =
        PtyHarness::spawn_with_content(&binary, DEFAULT_ROWS, DEFAULT_COLS, &content, &[])
            .expect("spawn pager");

    harness
        .wait_for_text(WELCOME_SCREEN_SENTINEL, WELCOME_TIMEOUT)
        .expect("welcome screen");

    // Type `/connect` to open the wizard. Paced so the slash dropdown
    // opens instead of the bytes paste-coalescing (same shape as the
    // settings-modal test).
    inject_keys_paced(&mut harness, b"/connect");
    harness.inject_keys(b"\r").expect("submit /connect");

    harness
        .wait_for_text(WIZARD_TITLE_SENTINEL, WIZARD_TIMEOUT)
        .expect("wizard modal opened");

    // OpenAI is the first preset; the custom endpoint is at the end.
    // Sending Down repeatedly is harmless at the bottom of the list.
    for _ in 0..20 {
        harness.inject_keys(keys::DOWN).expect("preset down");
    }
    harness
        .wait_for_text("<Required for custom providers>", WIZARD_TIMEOUT)
        .expect("custom preset selected, URL field empty");

    // Enter the custom URL and save the provider independently. Ctrl+S
    // persists the connection even before a model has been selected.
    harness.inject_keys(b"\t").expect("focus URL");
    let url = "http://127.0.0.1:1/v1";
    inject_keys_paced(&mut harness, url.as_bytes());
    harness.inject_keys(b"\r").expect("continue to key");
    let api_key = "sk-wizard-test-0001";
    inject_keys_paced(&mut harness, api_key.as_bytes());
    harness.inject_keys(b"\r").expect("save provider");
    harness
        .wait_for_text("Manage enabled models", WIZARD_TIMEOUT)
        .expect("provider saved before model selection");
    // This endpoint cannot discover any models: manually add a model.
    let model_id = "wizard-test-model";
    inject_keys_paced(&mut harness, model_id.as_bytes());
    harness.inject_keys(b"\r").expect("add model");

    // Poll until the atomic provider configuration has been persisted.
    let config_path = content.home().join(".astra").join("config.toml");
    let deadline = std::time::Instant::now() + WIZARD_TIMEOUT;
    let mut last_config = String::from("<no config.toml yet>");
    let config = loop {
        if let Ok(c) = std::fs::read_to_string(&config_path) {
            last_config = c.clone();
            if c.contains(url)
                && c.contains(model_id)
                && c.contains(api_key)
                && c.contains("model_provider")
            {
                break c;
            }
        }
        if std::time::Instant::now() >= deadline {
            panic!(
                "config.toml never contained the submitted wizard fields\n\
                 path: {}\n\
                 last seen:\n{last_config}",
                config_path.display()
            );
        }
        harness.update(Duration::from_millis(200));
    };

    assert!(
        config.contains(model_id),
        "config.toml must reference the model id we submitted\n\
         config: {config}\nexpected model id: {model_id}",
    );
    assert!(
        config.contains(url),
        "config.toml must reference the base URL we submitted\n\
         config: {config}\nexpected URL: {url}",
    );
    assert!(
        config.contains(api_key),
        "config.toml must contain the API key we submitted\n\
         config: {config}\nexpected key: {api_key}",
    );
    // Sanity: the default model pointer moved to our new entry.
    assert!(
        config.contains("astra-model-") && config.contains("default"),
        "config.toml must pin the new model as default\nconfig: {config}",
    );

    // Reopen the saved connection and add a second model without credentials.
    harness.inject_keys(b"\x10").expect("saved providers");
    harness
        .wait_for_text("Saved providers", WIZARD_TIMEOUT)
        .expect("saved providers listed");
    harness.inject_keys(b"\r").expect("select saved provider");
    harness
        .wait_for_text("Manage enabled models", WIZARD_TIMEOUT)
        .expect("models screen");
    let second = "wizard-test-model-two";
    inject_keys_paced(&mut harness, second.as_bytes());
    harness.inject_keys(b"\r").expect("add second model");
    let deadline = std::time::Instant::now() + WIZARD_TIMEOUT;
    loop {
        if std::fs::read_to_string(&config_path).is_ok_and(|c| c.contains(second)) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "second model was not saved"
        );
        harness.update(Duration::from_millis(200));
    }
    harness.inject_keys(b"\x12").expect("enabled models");
    harness
        .wait_for_text("Enabled models", WIZARD_TIMEOUT)
        .expect("remove models screen");
    harness.inject_keys(b"\r").expect("remove first model");
    let deadline = std::time::Instant::now() + WIZARD_TIMEOUT;
    loop {
        if std::fs::read_to_string(&config_path).is_ok_and(|c| {
            !c.contains(&format!("model = \"{model_id}\""))
                && c.contains(second)
                && c.contains(api_key)
        }) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "model was not removed"
        );
        harness.update(Duration::from_millis(200));
    }
    // Smoke: the pager did not panic on the new path.
    assert!(
        !harness.contains_text("panicked"),
        "pager panicked\nscreen:\n{}",
        harness.screen_contents()
    );

    harness.quit().expect("clean quit");
}

/// Bare `/connect` (no args) opens the wizard on the first preset, not a
/// help message — verifies the slash-command rewrite wired the default
/// path to the modal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn connect_wizard_default_preset_openai() {
    let content = ContentController::start().await.expect("start content");

    let binary = pager_binary().expect("resolve pager binary");
    let mut harness =
        PtyHarness::spawn_with_content(&binary, DEFAULT_ROWS, DEFAULT_COLS, &content, &[])
            .expect("spawn pager");

    harness
        .wait_for_text(WELCOME_SCREEN_SENTINEL, WIZARD_TIMEOUT)
        .expect("welcome screen");

    inject_keys_paced(&mut harness, b"/connect");
    harness.inject_keys(b"\r").expect("submit /connect");

    harness
        .wait_for_text(WIZARD_TITLE_SENTINEL, WIZARD_TIMEOUT)
        .expect("wizard opened from bare /connect");

    // The OpenAI preset URL is pre-filled in the URL field. Verify it
    // rendered so we know the wizard mounted, not just the title chrome.
    harness
        .wait_for_text("https://api.openai.com/v1", WIZARD_TIMEOUT)
        .expect("OpenAI preset URL pre-filled");

    // Esc closes the wizard and returns to the prompt.
    harness.inject_keys(keys::ESC).expect("esc wizard");
    wait_for_labels_absent(&mut harness, &[WIZARD_TITLE_SENTINEL], WIZARD_TIMEOUT);

    assert!(
        !harness.contains_text("panicked"),
        "pager panicked\nscreen:\n{}",
        harness.screen_contents()
    );

    harness.quit().expect("clean quit");
}

/// An old account session is not a substitute for provider credentials.
/// Canceling onboarding must exit before invoking any account or inference API.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "PTY e2e; run with cargo test -p xai-grok-pager-pty-harness --test pty_e2e_smoke -- --ignored"]
async fn first_launch_with_legacy_oauth_still_requires_provider() {
    let content = ContentController::start().await.expect("start content");
    seed_fake_oauth(&content, "previous-astra-account");

    let binary = pager_binary().expect("resolve pager binary");
    let mut harness = PtyHarness::spawn_with_content_env_ops(
        &binary,
        DEFAULT_ROWS,
        DEFAULT_COLS,
        &content,
        &[],
        &oauth_credential_ops(),
    )
    .expect("spawn pager without provider credentials");

    harness
        .wait_for_text(WIZARD_TITLE_SENTINEL, WIZARD_TIMEOUT)
        .expect("first-run provider setup must take precedence over old account");
    harness
        .wait_for_text("Choose a provider", WIZARD_TIMEOUT)
        .expect("provider selection renders");
    assert!(!harness.contains_text(WELCOME_SCREEN_SENTINEL));

    harness.inject_keys(b"\x03").expect("cancel onboarding");
    let code = harness
        .wait_for_exit_and_drain(WIZARD_TIMEOUT, Duration::from_secs(2))
        .expect("cancel onboarding exits cleanly");
    assert_eq!(code, 0);
    assert!(
        content.requests().is_empty(),
        "no mock API should be contacted before a provider is configured"
    );
}
