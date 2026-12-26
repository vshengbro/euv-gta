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

/// CSS selector targeting the mounted `euv` canvas element.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_SELECTOR_CANVAS: &str = "canvas";

/// Browser `window.visualViewport` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_VISUAL_VIEWPORT: &str = "visualViewport";

/// Browser `visualViewport.scale` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_SCALE: &str = "scale";

/// Browser `visualViewport.width` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_WIDTH: &str = "width";

/// Browser `visualViewport.height` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_HEIGHT: &str = "height";

/// Browser `window.screen` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_SCREEN: &str = "screen";

/// Browser `screen.orientation` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PROP_ORIENTATION: &str = "orientation";

/// DOM `PointerEvent.pointerType` value for touch input.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PTR_TYPE_TOUCH: &str = "touch";

/// DOM `PointerEvent.pointerType` value for stylus input.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PTR_TYPE_PEN: &str = "pen";

/// DOM `pointermove` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_POINTER_MOVE: &str = "pointermove";

/// DOM `pointerdown` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_POINTER_DOWN: &str = "pointerdown";

/// DOM `pointerup` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_POINTER_UP: &str = "pointerup";

/// DOM `pointercancel` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_POINTER_CANCEL: &str = "pointercancel";

/// DOM `lostpointercapture` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_LOST_POINTER_CAPTURE: &str = "lostpointercapture";

/// DOM `contextmenu` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_CONTEXT_MENU: &str = "contextmenu";

/// DOM `wheel` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_WHEEL: &str = "wheel";

/// DOM `keydown` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_KEY_DOWN: &str = "keydown";

/// DOM `keyup` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_KEY_UP: &str = "keyup";

/// DOM `resize` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_RESIZE: &str = "resize";

/// DOM `scroll` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_SCROLL: &str = "scroll";

/// DOM `orientationchange` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_ORIENTATION_CHANGE: &str = "orientationchange";

/// DOM `change` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_CHANGE: &str = "change";

/// DOM `blur` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_BLUR: &str = "blur";

/// DOM `focus` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_FOCUS: &str = "focus";

/// DOM `pageshow` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_PAGE_SHOW: &str = "pageshow";

/// DOM `visibilitychange` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_VISIBILITY_CHANGE: &str = "visibilitychange";

/// DOM `webglcontextlost` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_GL_CONTEXT_LOST: &str = "webglcontextlost";

/// DOM `webglcontextrestored` event name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_EVENT_GL_CONTEXT_RESTORED: &str = "webglcontextrestored";

/// CSS `width` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_PROP_WIDTH: &str = "width";

/// CSS `height` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_PROP_HEIGHT: &str = "height";

/// CSS `display` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_PROP_DISPLAY: &str = "display";

/// CSS `block` display keyword.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_VAL_BLOCK: &str = "block";

/// CSS `touch-action` property name.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_PROP_TOUCH_ACTION: &str = "touch-action";

/// CSS `none` keyword.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_CSS_VAL_NONE: &str = "none";

/// Pinch-zoom scale threshold above which `visualViewport` dimensions are ignored for layout sizing.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_PINCH_ZOOM_THRESHOLD: f64 = 1.01;

/// Minimum logical viewport width or height accepted on WebAssembly.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_MIN_VIEWPORT_DIM: u32 = 64;
