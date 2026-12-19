use super::*;

thread_local! {
    pub(crate) static WEB_GTA_APP: RefCell<Option<App>> = const { RefCell::new(None) };
    pub(crate) static WEB_RAF_CALLBACK: WebRafCallbackSlot = const { RefCell::new(None) };
    pub(crate) static WEB_RAF_LAST_TS: Cell<f64> = const { Cell::new(0.0) };
    pub(crate) static WEB_VIEWPORT_RECT: Cell<(f64, f64, f64, f64, f32)> =
        const { Cell::new((0.0, 0.0, 1280.0, 720.0, 1.0)) };
}
