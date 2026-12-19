use super::*;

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
            Self::HoodCam => Self::ThirdPerson,
        }
    }
}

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
        }
    }

    /// Locks the native cursor for mouse-look gameplay.
    pub fn lock_pointer(&mut self) {
        if !self.get_headless() && !self.get_pointer_locked() {
            os_lock_cursor();
            self.set_pointer_locked(true);
        }
    }

    /// Releases the native cursor for menus or command console typing.
    pub fn unlock_pointer(&mut self) {
        if self.get_pointer_locked() {
            os_unlock_cursor();
            self.set_pointer_locked(false);
        }
    }

    /// Polls raw relative mouse movement and updates camera yaw/pitch when pointer-locked.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame `euv` input state.
    pub fn poll_look(&mut self, input: &InputState) {
        if !self.get_pointer_locked() {
            return;
        }
        let (dx, dy): (f32, f32) = os_poll_mouse_delta();
        let next_yaw: f32 = self.get_cam_yaw() - dx * MOUSE_SENSITIVITY;
        let next_pitch: f32 =
            (self.get_cam_pitch() - dy * MOUSE_SENSITIVITY).clamp(MIN_PITCH, MAX_PITCH);
        let _: &InputState = input;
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
    #[inline]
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
    #[inline]
    pub fn is_char_just_pressed(input: &InputState, lower: char) -> bool {
        key_just_ch(input, lower)
    }
}

impl Drop for GtaInputTracker {
    /// Ensures OS mouse cursor lock is released when the tracker is dropped.
    fn drop(&mut self) {
        self.unlock_pointer();
    }
}
