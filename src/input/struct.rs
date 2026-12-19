use super::*;

/// Tracks native macOS pointer lock, camera look angles, and perspective mode.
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
}
