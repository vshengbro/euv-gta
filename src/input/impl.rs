use super::*;

/// Inherent implementation of [`CameraMode`].
impl CameraMode {
    /// Cycles to the next GTA camera perspective mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Next camera mode.
    pub fn next(self) -> Self {
        match self {
            Self::ThirdPerson => Self::FirstPerson,
            Self::FirstPerson => Self::HoodCam,
            Self::HoodCam => Self::Cinematic,
            Self::Cinematic => Self::ThirdPerson,
        }
    }

    /// Returns the HUD display label for this camera mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable camera perspective name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ThirdPerson => CAM_NAME_THIRD,
            Self::FirstPerson => CAM_NAME_FIRST,
            Self::HoodCam => CAM_NAME_HOOD,
            Self::Cinematic => CAM_NAME_CINEMATIC,
        }
    }
}

/// Inherent implementation of [`GtaInputTracker`].
impl GtaInputTracker {
    /// Creates a new input tracker with third-person GTA camera defaults.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless mode (disables OS cursor lock).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized input tracker.
    pub fn create(headless: bool) -> Self {
        Self {
            pointer_locked: false,
            cam_yaw: 0.0,
            cam_pitch: -0.18,
            camera_mode: CameraMode::ThirdPerson,
            headless,
            last_pointer_x: 0.0,
            last_pointer_y: 0.0,
            has_last_pointer: false,
            sensitivity_scale: 1.0,
            invert_y: false,
        }
    }

    /// Applies persisted mouse look sensitivity multiplier and vertical inversion flag.
    ///
    /// # Arguments
    ///
    /// - `f32` - Mouse sensitivity multiplier clamped to `[0.3, 3.0]`.
    /// - `bool` - Whether vertical look pitch is inverted.
    pub fn apply_settings(&mut self, sensitivity_scale: f32, invert_y: bool) {
        self.set_sensitivity_scale(sensitivity_scale.clamp(0.3, 3.0));
        self.set_invert_y(invert_y);
    }

    /// Locks the native cursor for mouse-look gameplay.
    pub fn lock_pointer(&mut self) {
        if !self.get_headless() && !self.get_pointer_locked() {
            os_lock_cursor();
            self.set_pointer_locked(true);
            self.set_has_last_pointer(false);
        }
    }

    /// Releases the native cursor for menus or command console typing.
    pub fn unlock_pointer(&mut self) {
        if self.get_pointer_locked() {
            os_unlock_cursor();
            self.set_pointer_locked(false);
            self.set_has_last_pointer(false);
        }
    }

    /// Polls raw relative mouse movement (macOS) or canvas pointer deltas (Web/other) to update camera yaw/pitch.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame `euv` input state.
    pub fn poll_look(&mut self, input: &InputState) {
        if !self.get_pointer_locked() {
            return;
        }
        #[cfg(target_os = "macos")]
        let (dx, dy): (f32, f32) = {
            let _: &InputState = input;
            os_poll_mouse_delta()
        };
        #[cfg(not(target_os = "macos"))]
        let (dx, dy): (f32, f32) = {
            let _: (f32, f32) = os_poll_mouse_delta();
            let pos: Point = input.get_pointer_position();
            let px: f32 = pos.get_x();
            let py: f32 = pos.get_y();
            let delta: (f32, f32) = if self.get_has_last_pointer() {
                (
                    (px - self.get_last_pointer_x()).clamp(-80.0, 80.0),
                    (py - self.get_last_pointer_y()).clamp(-80.0, 80.0),
                )
            } else {
                (0.0, 0.0)
            };
            self.set_last_pointer_x(px);
            self.set_last_pointer_y(py);
            self.set_has_last_pointer(true);
            delta
        };
        let sens: f32 = MOUSE_SENSITIVITY * self.get_sensitivity_scale().clamp(0.3, 3.0);
        let y_sign: f32 = if self.get_invert_y() { -1.0 } else { 1.0 };
        let next_yaw: f32 = self.get_cam_yaw() - dx * sens;
        let next_pitch: f32 =
            (self.get_cam_pitch() - dy * sens * y_sign).clamp(MIN_PITCH, MAX_PITCH);
        self.set_cam_yaw(next_yaw);
        self.set_cam_pitch(next_pitch);
    }

    /// Checks whether a case-insensitive ASCII character key is currently held down.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    /// - `char` - Lowercase ASCII character key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if held down.
    pub fn is_char_down(input: &InputState, lower: char) -> bool {
        key_down_ch(input, lower)
    }

    /// Checks whether a case-insensitive ASCII character key was pressed this frame.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    /// - `char` - Lowercase ASCII character key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if just pressed.
    pub fn is_char_just_pressed(input: &InputState, lower: char) -> bool {
        key_just_ch(input, lower)
    }
}

/// Implements [`Drop`] for [`GtaInputTracker`].
impl Drop for GtaInputTracker {
    /// Ensures OS mouse cursor lock is released when the tracker is dropped.
    fn drop(&mut self) {
        self.unlock_pointer();
    }
}
