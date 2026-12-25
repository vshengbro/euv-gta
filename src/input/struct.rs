use super::*;

/// Tracks native macOS pointer lock, browser pointer delta, camera look angles, and perspective mode.
#[derive(Clone, CustomDebug, Data)]
pub struct GtaInputTracker {
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
    #[get(type(copy))]
    pub(crate) cam_yaw: f32,
    #[get(type(copy))]
    pub(crate) cam_pitch: f32,
    #[get(type(copy))]
    pub(crate) camera_mode: CameraMode,
    #[get(type(copy))]
    pub(crate) headless: bool,
    #[get(type(copy))]
    pub(crate) last_pointer_x: f32,
    #[get(type(copy))]
    pub(crate) last_pointer_y: f32,
    #[get(type(copy))]
    pub(crate) has_last_pointer: bool,
    #[get(type(copy))]
    pub(crate) sensitivity_scale: f32,
    #[get(type(copy))]
    pub(crate) invert_y: bool,
}
