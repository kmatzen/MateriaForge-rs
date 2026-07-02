// Non-interactive / headless support.
//
// MateriaForge is normally driven through arrow-key menus (`dialoguer`), which
// require a real interactive TTY. That makes it impossible to drive over SSH,
// from CI, or from an automated deploy. This module adds an opt-in headless
// mode that answers every prompt with a safe default (optionally overridden by
// environment variables) instead of blocking on user input.
//
// Enable it with either:
//   * the `--headless` / `-y` / `--yes` flag, or
//   * `MF_NONINTERACTIVE=1` (also accepts `true` / `yes`).
//
// Related overrides (only consulted in headless mode):
//   * `MF_INSTALL_DIR`   base directory to install the mod loader into
//   * `MF_RUNNER`        Proton runner name to use (else highest available)
//   * `MF_STEAM_SHORTCUT` set to 1/true/yes to add a Steam shortcut (needs a
//                         running Steam client; skipped by default headless)

use anyhow::Result;
use dialoguer::{theme::ColorfulTheme, Select};
use std::sync::LazyLock;

fn env_is_truthy(name: &str) -> bool {
    std::env::var(name)
        .map(|v| {
            let v = v.trim();
            v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes")
        })
        .unwrap_or(false)
}

/// Whether MateriaForge should run without any interactive prompts.
pub static NONINTERACTIVE: LazyLock<bool> = LazyLock::new(|| {
    env_is_truthy("MF_NONINTERACTIVE")
        || std::env::args().any(|a| a == "--headless" || a == "-y" || a == "--yes")
});

/// Present a Select prompt and return the chosen index.
///
/// In headless mode this logs and returns `default` without touching the
/// terminal, so callers can share one code path for both modes.
pub fn select<S: ToString>(prompt: &str, items: &[S], default: usize) -> Result<usize> {
    if *NONINTERACTIVE {
        let chosen = items
            .get(default)
            .map(ToString::to_string)
            .unwrap_or_default();
        log::info!("[non-interactive] {prompt} -> {chosen}");
        return Ok(default);
    }

    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    Ok(Select::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(default)
        .items(&items)
        .interact()?)
}

/// Truthiness of an arbitrary `MF_*` override (only meaningful in headless mode).
pub fn override_enabled(name: &str) -> bool {
    env_is_truthy(name)
}
