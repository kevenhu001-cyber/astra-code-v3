//! The provider configuration screen runs before an agent or ACP session exists.
//! Reuses the /connect modal, renderer and atomic config writer.

use anyhow::{Context, Result};
use crossterm::{
    cursor::Show,
    event::{
        self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
        Event, KeyCode, KeyEventKind, KeyModifiers,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io::{self, IsTerminal},
    time::Duration,
};

use crate::{
    theme::Theme,
    views::connect_wizard::{
        ConnectWizardState, WizardOutcome, handle_wizard_key, handle_wizard_mouse, render_wizard,
    },
};

/// Restore the terminal even if drawing, handling input, or saving fails.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stdout(),
            DisableBracketedPaste,
            DisableMouseCapture,
            LeaveAlternateScreen,
            Show
        );
    }
}

/// Returns true after saving provider settings; false if the user cancels.
pub async fn run() -> Result<bool> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        anyhow::bail!(
            "No interactive terminal. Configure a provider by running `astra configure` in a terminal or editing ~/.astra/config.toml."
        );
    }
    // Never write a user-layer key to try to circumvent an administrator pin.
    let config =
        xai_grok_shell::config::load_agent_config_disk_only().map_err(anyhow::Error::msg)?;
    if config.grok_com_config.api_key_auth_disabled()
        || matches!(
            config.grok_com_config.preferred_method,
            Some(xai_grok_login::PreferredAuthMethod::Oidc)
        )
    {
        anyhow::bail!(
            "Provider API keys are disabled by your configuration or administrator policy."
        );
    }

    enable_raw_mode().context("enable provider setup terminal")?;
    let _guard = TerminalGuard;
    execute!(
        io::stdout(),
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableBracketedPaste
    )?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    terminal.hide_cursor()?;

    let mut state = ConnectWizardState::default();
    state.enable_provider_library(None);
    state.load_catalog();
    let theme = Theme::default();
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            render_wizard(
                frame.buffer_mut(),
                area,
                &mut state,
                &theme,
                area.height < 25,
            );
        })?;
        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let outcome = match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    return Ok(false);
                }
                handle_wizard_key(&mut state, &key)
            }
            Event::Mouse(mouse) => {
                handle_wizard_mouse(&mut state, mouse.kind, mouse.column, mouse.row)
            }
            Event::Paste(text) => {
                state.paste_text(&text);
                WizardOutcome::Changed
            }
            _ => WizardOutcome::Unhandled,
        };
        match outcome {
            WizardOutcome::Closed => {
                let config = xai_grok_shell::config::load_agent_config_disk_only()
                    .map_err(anyhow::Error::msg)?;
                return Ok(xai_grok_shell::cli_models::provider_configured(&config));
            }
            WizardOutcome::Submitted(result) => {
                match xai_grok_shell::util::config::set_custom_model_config(
                    result.model_id,
                    result.display_name,
                    result.api_key,
                    result.base_url,
                    result.protocol.as_str().into(),
                    result.injects_think_tags,
                )
                .await
                {
                    Ok(()) => return Ok(true),
                    Err(error) => state.error = format!("Could not save provider: {error}"),
                }
            }
            WizardOutcome::Changed | WizardOutcome::Unhandled => {}
        }
    }
}
