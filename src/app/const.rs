/// Window title displayed in macOS title bar and Mission Control.
pub const APP_WINDOW_TITLE: &str = "EuvGTA: Vice Coast";

/// Default desktop window width in logical points.
pub const APP_WINDOW_WIDTH: u32 = 1440;

/// Default desktop window height in logical points.
pub const APP_WINDOW_HEIGHT: u32 = 900;

/// Minimum resizable window width in logical points.
pub const APP_MIN_WIDTH: u32 = 960;

/// Minimum resizable window height in logical points.
pub const APP_MIN_HEIGHT: u32 = 600;

/// Fixed simulation timestep in seconds (`120 Hz` physics).
pub const FIXED_STEP_SECS: f32 = 1.0 / 120.0;

/// CLI flag enabling headless verification mode.
pub const HEADLESS_FLAG: &str = "--headless";

/// CLI flag writing a software-rendered verification PNG screenshot on headless exit.
pub const SCREENSHOT_FLAG: &str = "--screenshot";

/// CLI flag launching directly into active gameplay for automated screenshot capture.
pub const AUTOPLAY_FLAG: &str = "--autoplay";

/// CLI flag opening the Cheat Trainer overlay immediately for automated visual verification.
pub const SHOW_TRAINER_FLAG: &str = "--show-trainer";

/// CLI flag opening the Settings overlay immediately for automated visual verification.
pub const SHOW_SETTINGS_FLAG: &str = "--show-settings";

/// DOM keyboard code string for F1.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_F1: &str = "F1";

/// DOM keyboard code string for Backquote.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_BACKQUOTE: &str = "Backquote";

/// DOM keyboard code string for Home.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_HOME: &str = "Home";

/// DOM keyboard code string for End.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_END: &str = "End";

/// DOM keyboard code string for PageUp.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_PAGE_UP: &str = "PageUp";

/// DOM keyboard code string for PageDown.
#[cfg(target_arch = "wasm32")]
pub(crate) const DOM_KEY_PAGE_DOWN: &str = "PageDown";
