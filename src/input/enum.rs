/// Player camera perspective mode cycled with `V`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CameraMode {
    /// Classic GTA third-person trailing chase camera.
    ThirdPerson,
    /// Immersive first-person on-foot / cockpit view.
    FirstPerson,
    /// Low-slung racing hood camera for high-speed driving.
    HoodCam,
    /// Sweeping low-angle dramatic cinematic action camera.
    Cinematic,
}
