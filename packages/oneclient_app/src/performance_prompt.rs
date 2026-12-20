//! Vision Client performance-mode picker shown on every launch.
//! The last chosen mode is preselected (primary button) and persisted in
//! launcher settings; core merges that mode's preset into `options.txt`.

use oneclient_core::settings::PerformanceMode;
use oneclient_events::{Choice, Prompt};

use crate::hooks::Actions;

pub const PERFORMANCE_CHOICE_ULTRA: &str = "performance.ultra";
pub const PERFORMANCE_CHOICE_PERFORMANCE: &str = "performance.performance";
pub const PERFORMANCE_CHOICE_QUALITY: &str = "performance.quality";

fn choice_id(mode: PerformanceMode) -> &'static str {
    match mode {
        PerformanceMode::UltraPerformance => PERFORMANCE_CHOICE_ULTRA,
        PerformanceMode::Performance => PERFORMANCE_CHOICE_PERFORMANCE,
        PerformanceMode::Quality => PERFORMANCE_CHOICE_QUALITY,
    }
}

fn mode_prompt(current: PerformanceMode) -> Prompt<PerformanceMode> {
    let body = PerformanceMode::ALL
        .iter()
        .map(|mode| format!("{} — {}", mode.label(), mode.description()))
        .collect::<Vec<_>>()
        .join("\n");
    let mut prompt = Prompt::new("Choose performance mode", body);
    for mode in PerformanceMode::ALL {
        let label = if mode == current {
            format!("{} (last used)", mode.label())
        } else {
            mode.label().to_string()
        };
        let choice = if mode == current {
            Choice::primary(choice_id(mode), label)
        } else {
            Choice::new(choice_id(mode), label)
        };
        prompt = prompt.option(choice, mode);
    }
    prompt.dismiss("Cancel")
}

/// Asks which performance mode to launch with. Returns `false` when the
/// player cancels (launch should stop). Invite joins skip the picker and
/// keep the saved mode so joining is never delayed.
pub async fn choose_before_launch(actions: &Actions, ask: bool) -> bool {
    if !ask {
        return true;
    }
    let current = actions.performance_mode();
    match actions.events().ask(mode_prompt(current)).await {
        Ok(Some(chosen)) => {
            actions.set_performance_mode(chosen.value);
            true
        }
        Ok(None) => false,
        Err(err) => {
            tracing::warn!(error = %err, "performance mode picker failed, launching with saved mode");
            true
        }
    }
}
