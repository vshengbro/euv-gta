use super::*;

/// Retained `requestAnimationFrame` callback slot for the browser loop.
pub(crate) type WebRafCallbackSlot = RefCell<Option<Closure<dyn FnMut(f64)>>>;
