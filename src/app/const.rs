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
