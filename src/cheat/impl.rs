use super::*;

/// Default state construction for [`PhotoModeState`].
impl Default for PhotoModeState {
    /// Creates an inactive Photo Mode state with default FOV and Natural filter.
    ///
    /// # Returns
    ///
    /// - `Self` - Default Photo Mode state.
    fn default() -> Self {
        Self {
            active: false,
            hide_hud: false,
            cam_pos: [0.0, 2.0, 0.0],
            cam_yaw: 0.0,
            cam_pitch: 0.0,
            cam_roll: 0.0,
            fov_deg: PHOTO_DEFAULT_FOV_DEG,
            filter: PhotoFilter::Natural,
        }
    }
}

/// Default state construction for [`CheatState`].
impl Default for CheatState {
    /// Creates a clean Cheat State with all toggle cheats disabled and trainer closed.
    ///
    /// # Returns
    ///
    /// - `Self` - Default Cheat State.
    fn default() -> Self {
        Self {
            god_mode: false,
            no_reload: false,
            super_jump: false,
            super_run: false,
            low_gravity: false,
            slow_mo_index: 0,
            freeze_time: false,
            vehicle_indestructible: false,
            never_wanted: false,
            trainer_open: false,
            trainer_tab: CheatTrainerTab::Player,
            trainer_cursor: 0,
            photo: PhotoModeState::default(),
            code_buffer: String::with_capacity(CHEAT_CODE_BUFFER_LEN),
            cheats_activated_count: 0,
            last_activated_label: String::new(),
        }
    }
}

/// Classification helpers for [`CheatAction`].
impl CheatAction {
    /// Returns whether this cheat action controls a persistent toggleable state (`[ON]` / `[OFF]`) rather than a one-shot trigger (`[RUN]`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for stateful toggle or stepped-mode cheats, `false` for one-shot actions.
    pub fn is_toggle(self) -> bool {
        matches!(
            self,
            Self::ToggleGodMode
                | Self::ToggleSuperJump
                | Self::ToggleSuperRun
                | Self::ToggleLowGravity
                | Self::CycleSlowMo
                | Self::ToggleVehicleIndestructible
                | Self::ToggleNoReload
                | Self::ToggleFreezeTime
                | Self::ToggleNeverWanted
                | Self::TogglePhotoMode
                | Self::TogglePhotoHud
        )
    }
}

/// Navigation and display helpers for [`CheatTrainerTab`].
impl CheatTrainerTab {
    /// Returns the human-readable tab header title for the Cheat Trainer UI.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Tab label.
    pub fn name(self) -> &'static str {
        match self {
            Self::Player => CHEAT_TAB_PLAYER,
            Self::Vehicles => CHEAT_TAB_VEHICLES,
            Self::Weapons => CHEAT_TAB_WEAPONS,
            Self::World => CHEAT_TAB_WORLD,
            Self::Wanted => CHEAT_TAB_WANTED,
            Self::Teleport => CHEAT_TAB_TELEPORT,
            Self::PhotoMode => CHEAT_TAB_PHOTO,
        }
    }

    /// Advances to the next trainer category tab with wrap-around.
    ///
    /// # Returns
    ///
    /// - `Self` - Next trainer tab.
    pub fn next(self) -> Self {
        match self {
            Self::Player => Self::Vehicles,
            Self::Vehicles => Self::Weapons,
            Self::Weapons => Self::World,
            Self::World => Self::Wanted,
            Self::Wanted => Self::Teleport,
            Self::Teleport => Self::PhotoMode,
            Self::PhotoMode => Self::Player,
        }
    }

    /// Moves to the previous trainer category tab with wrap-around.
    ///
    /// # Returns
    ///
    /// - `Self` - Previous trainer tab.
    pub fn prev(self) -> Self {
        match self {
            Self::Player => Self::PhotoMode,
            Self::Vehicles => Self::Player,
            Self::Weapons => Self::Vehicles,
            Self::World => Self::Weapons,
            Self::Wanted => Self::World,
            Self::Teleport => Self::Wanted,
            Self::PhotoMode => Self::Teleport,
        }
    }
}

/// Color grading, exposure scaling, and cycling helpers for [`PhotoFilter`].
impl PhotoFilter {
    /// Returns the human-readable display name of this Photo Mode color filter.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Color filter name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Natural => PHOTO_FILTER_NATURAL,
            Self::ViceNeon => PHOTO_FILTER_VICE_NEON,
            Self::GoldenCinema => PHOTO_FILTER_GOLDEN_CINEMA,
            Self::Noir => PHOTO_FILTER_NOIR,
            Self::Vaporwave => PHOTO_FILTER_VAPORWAVE,
        }
    }

    /// Cycles to the next Photo Mode color filter with wrap-around.
    ///
    /// # Returns
    ///
    /// - `Self` - Next color filter preset.
    pub fn next(self) -> Self {
        match self {
            Self::Natural => Self::ViceNeon,
            Self::ViceNeon => Self::GoldenCinema,
            Self::GoldenCinema => Self::Noir,
            Self::Noir => Self::Vaporwave,
            Self::Vaporwave => Self::Natural,
        }
    }

    /// Applies this filter's color grading curve to an RGB triplet.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Input RGB triplet.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Color-graded RGB triplet.
    pub fn grade_rgb(self, rgb: [f32; 3]) -> [f32; 3] {
        apply_photo_filter_rgb(self, rgb)
    }

    /// Returns the photographic exposure multiplier associated with this filter.
    ///
    /// # Returns
    ///
    /// - `f32` - Exposure scale factor.
    pub fn exposure_scale(self) -> f32 {
        match self {
            Self::Natural => 1.0,
            Self::ViceNeon => 1.08,
            Self::GoldenCinema => 1.05,
            Self::Noir => 0.95,
            Self::Vaporwave => 1.10,
        }
    }
}

/// Free-camera entry, exit, reset, and kinematics for [`PhotoModeState`].
impl PhotoModeState {
    /// Activates Photo Mode positioned at the given camera pose.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Initial free-camera world position `[x, y, z]`.
    /// - `f32` - Initial camera heading yaw in radians.
    /// - `f32` - Initial camera pitch in radians.
    pub fn enter_from(&mut self, pos: [f32; 3], yaw: f32, pitch: f32) {
        let px: f32 = clamp_finite(pos[0], 0.0, -CITY_HALF_EXTENT, CITY_HALF_EXTENT);
        let py: f32 = clamp_finite(pos[1], 2.0, PHOTO_MIN_ALTITUDE, PHOTO_MAX_ALTITUDE);
        let pz: f32 = clamp_finite(pos[2], 0.0, -CITY_HALF_EXTENT, CITY_HALF_EXTENT);
        let safe_yaw: f32 = if yaw.is_finite() {
            yaw.rem_euclid(TAU)
        } else {
            0.0
        };
        let safe_pitch: f32 = clamp_finite(pitch, 0.0, -PHOTO_MAX_PITCH_RAD, PHOTO_MAX_PITCH_RAD);
        self.set_active(true);
        self.set_hide_hud(false);
        self.set_cam_pos([px, py, pz]);
        self.set_cam_yaw(safe_yaw);
        self.set_cam_pitch(safe_pitch);
        self.set_cam_roll(0.0);
        self.set_fov_deg(PHOTO_DEFAULT_FOV_DEG);
    }

    /// Deactivates Photo Mode and restores HUD visibility.
    pub fn exit(&mut self) {
        self.set_active(false);
        self.set_hide_hud(false);
    }

    /// Resets camera pitch, roll, and vertical field of view to neutral photographic defaults.
    pub fn reset_camera(&mut self) {
        self.set_cam_pitch(0.0);
        self.set_cam_roll(0.0);
        self.set_fov_deg(PHOTO_DEFAULT_FOV_DEG);
    }

    /// Computes the unit forward look direction vector from the current camera yaw and pitch.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Normalized world-space forward direction `[fx, fy, fz]`.
    pub fn forward_vec(&self) -> [f32; 3] {
        let yaw: f32 = self.get_cam_yaw();
        let pitch: f32 = self.get_cam_pitch();
        let cp: f32 = pitch.cos();
        [yaw.sin() * cp, pitch.sin(), yaw.cos() * cp]
    }

    /// Advances free-camera translation, orientation, roll, and zoom for a frame.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `[f32; 3]` - Movement axes `[forward, right, up]` each in `-1.0..=1.0`.
    /// - `[f32; 3]` - Rotation deltas `[yaw_delta, pitch_delta, roll_delta]` in radians.
    /// - `f32` - Field of view zoom delta in degrees.
    pub fn step_camera(
        &mut self,
        dt: f32,
        move_axes: [f32; 3],
        rot_deltas: [f32; 3],
        fov_delta: f32,
    ) {
        let safe_dt: f32 = clamp_finite(dt, 0.0, 0.0, 0.25);
        let dyaw: f32 = clamp_finite(rot_deltas[0], 0.0, -PI, PI);
        let dpitch: f32 = clamp_finite(rot_deltas[1], 0.0, -PI, PI);
        let droll: f32 = clamp_finite(rot_deltas[2], 0.0, -PI, PI);
        let dfov: f32 = clamp_finite(fov_delta, 0.0, -45.0, 45.0);
        let next_yaw: f32 = (self.get_cam_yaw() + dyaw).rem_euclid(TAU);
        let next_pitch: f32 = clamp_finite(
            self.get_cam_pitch() + dpitch,
            0.0,
            -PHOTO_MAX_PITCH_RAD,
            PHOTO_MAX_PITCH_RAD,
        );
        let next_roll: f32 = clamp_finite(
            self.get_cam_roll() + droll,
            0.0,
            -PHOTO_MAX_ROLL_RAD,
            PHOTO_MAX_ROLL_RAD,
        );
        let next_fov: f32 = clamp_finite(
            self.get_fov_deg() + dfov,
            PHOTO_DEFAULT_FOV_DEG,
            PHOTO_MIN_FOV_DEG,
            PHOTO_MAX_FOV_DEG,
        );
        self.set_cam_yaw(next_yaw);
        self.set_cam_pitch(next_pitch);
        self.set_cam_roll(next_roll);
        self.set_fov_deg(next_fov);
        let fwd_axis: f32 = clamp_finite(move_axes[0], 0.0, -2.0, 2.0);
        let right_axis: f32 = clamp_finite(move_axes[1], 0.0, -2.0, 2.0);
        let up_axis: f32 = clamp_finite(move_axes[2], 0.0, -2.0, 2.0);
        let fwd: [f32; 3] = self.forward_vec();
        let rx: f32 = next_yaw.cos();
        let rz: f32 = -next_yaw.sin();
        let step: f32 = PHOTO_MOVE_SPEED * safe_dt;
        let cur: [f32; 3] = self.get_cam_pos();
        let nx: f32 = clamp_finite(
            cur[0] + (fwd[0] * fwd_axis + rx * right_axis) * step,
            cur[0],
            -CITY_HALF_EXTENT,
            CITY_HALF_EXTENT,
        );
        let ny: f32 = clamp_finite(
            cur[1] + (fwd[1] * fwd_axis + up_axis) * step,
            cur[1],
            PHOTO_MIN_ALTITUDE,
            PHOTO_MAX_ALTITUDE,
        );
        let nz: f32 = clamp_finite(
            cur[2] + (fwd[2] * fwd_axis + rz * right_axis) * step,
            cur[2],
            -CITY_HALF_EXTENT,
            CITY_HALF_EXTENT,
        );
        self.set_cam_pos([nx, ny, nz]);
    }
}

/// Interactive Trainer navigation, classic cheat code detection, and flag state management for [`CheatState`].
impl CheatState {
    /// Returns the active simulation time scale (`1.0`, `0.5`, or `0.25`).
    ///
    /// # Returns
    ///
    /// - `f32` - Simulation time multiplier.
    pub fn slow_mo_scale(&self) -> f32 {
        let idx: usize = usize::from(self.get_slow_mo_index()).min(CHEAT_SLOW_MO_SCALES.len() - 1);
        CHEAT_SLOW_MO_SCALES[idx]
    }

    /// Returns the active gravity multiplier (`0.38` when Low Gravity is enabled, otherwise `1.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Gravity scale factor.
    pub fn gravity_scale(&self) -> f32 {
        if self.get_low_gravity() {
            CHEAT_LOW_GRAVITY_SCALE
        } else {
            1.0
        }
    }

    /// Returns the active player jump velocity multiplier (`2.4` when Super Jump is enabled, otherwise `1.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Jump impulse multiplier.
    pub fn jump_multiplier(&self) -> f32 {
        if self.get_super_jump() {
            CHEAT_SUPER_JUMP_MULTIPLIER
        } else {
            1.0
        }
    }

    /// Returns the active player sprint velocity multiplier (`2.1` when Super Run is enabled, otherwise `1.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - On-foot sprint multiplier.
    pub fn run_multiplier(&self) -> f32 {
        if self.get_super_run() {
            CHEAT_SUPER_RUN_MULTIPLIER
        } else {
            1.0
        }
    }

    /// Counts how many persistent toggle cheats are currently enabled.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of active toggle cheats.
    pub fn active_cheat_count(&self) -> usize {
        let mut count: usize = 0;
        if self.get_god_mode() {
            count += 1;
        }
        if self.get_no_reload() {
            count += 1;
        }
        if self.get_super_jump() {
            count += 1;
        }
        if self.get_super_run() {
            count += 1;
        }
        if self.get_low_gravity() {
            count += 1;
        }
        if self.get_slow_mo_index() > 0 {
            count += 1;
        }
        if self.get_freeze_time() {
            count += 1;
        }
        if self.get_vehicle_indestructible() {
            count += 1;
        }
        if self.get_never_wanted() {
            count += 1;
        }
        if self.get_photo().get_active() {
            count += 1;
        }
        count
    }

    /// Appends a typed character to the 16-character sliding buffer and detects classic GTA cheat codes.
    ///
    /// # Arguments
    ///
    /// - `char` - Newly typed keyboard character.
    ///
    /// # Returns
    ///
    /// - `Option<(CheatAction, &'static str)>` - Matched cheat action and toast caption, if a code completed.
    pub fn push_code_char(&mut self, ch: char) -> Option<(CheatAction, &'static str)> {
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        let upper: char = ch.to_ascii_uppercase();
        self.get_mut_code_buffer().push(upper);
        let len: usize = self.get_code_buffer().len();
        if len > CHEAT_CODE_BUFFER_LEN {
            let excess: usize = len - CHEAT_CODE_BUFFER_LEN;
            let _: String = self.get_mut_code_buffer().drain(..excess).collect();
        }
        let matched: Option<(CheatAction, &'static str)> =
            match_classic_cheat_code(self.get_code_buffer().as_str());
        if let Some((action, label)) = matched {
            self.get_mut_code_buffer().clear();
            self.set_last_activated_label(label.to_string());
            return Some((action, label));
        }
        None
    }

    /// Toggles the interactive Cheat Trainer UI panel open or closed.
    pub fn toggle_trainer(&mut self) {
        let next: bool = !self.get_trainer_open();
        self.set_trainer_open(next);
    }

    /// Switches the Cheat Trainer to the next category tab and resets the cursor to row 0.
    pub fn next_tab(&mut self) {
        let next: CheatTrainerTab = self.get_trainer_tab().next();
        self.set_trainer_tab(next);
        self.set_trainer_cursor(0);
    }

    /// Switches the Cheat Trainer to the previous category tab and resets the cursor to row 0.
    pub fn prev_tab(&mut self) {
        let prev: CheatTrainerTab = self.get_trainer_tab().prev();
        self.set_trainer_tab(prev);
        self.set_trainer_cursor(0);
    }

    /// Selects a specific Cheat Trainer category tab and resets the cursor to row 0.
    ///
    /// # Arguments
    ///
    /// - `CheatTrainerTab` - Target category tab.
    pub fn select_tab(&mut self, tab: CheatTrainerTab) {
        self.set_trainer_tab(tab);
        self.set_trainer_cursor(0);
    }

    /// Moves the highlighted trainer row cursor by `delta` with wrap-around across the active tab.
    ///
    /// # Arguments
    ///
    /// - `i32` - Signed row offset (positive moves down, negative moves up).
    pub fn move_cursor(&mut self, delta: i32) {
        let count: usize = self.current_tab_items().len();
        if count == 0 {
            self.set_trainer_cursor(0);
            return;
        }
        let count_i64: i64 = count as i64;
        let cur: i64 = (self.get_trainer_cursor() % count) as i64;
        let next: usize = (cur + i64::from(delta)).rem_euclid(count_i64) as usize;
        self.set_trainer_cursor(next);
    }

    /// Builds the ordered list of selectable items for the active Cheat Trainer tab.
    ///
    /// # Returns
    ///
    /// - `Vec<CheatTrainerItem>` - Trainer rows with current active-state flags.
    pub fn current_tab_items(&self) -> Vec<CheatTrainerItem> {
        build_trainer_tab_items(self)
    }

    /// Returns the [`CheatAction`] currently highlighted by the Cheat Trainer cursor.
    ///
    /// # Returns
    ///
    /// - `Option<CheatAction>` - Highlighted action, or `None` if the tab has no rows.
    pub fn selected_action(&self) -> Option<CheatAction> {
        let items: Vec<CheatTrainerItem> = self.current_tab_items();
        if items.is_empty() {
            return None;
        }
        let idx: usize = self.get_trainer_cursor().min(items.len() - 1);
        Some(items[idx].get_action())
    }

    /// Records a cheat activation in telemetry and updates the last-activated HUD caption.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable activation message.
    pub fn record_activation(&mut self, label: &str) {
        let next_count: u32 = self.get_cheats_activated_count().saturating_add(1);
        self.set_cheats_activated_count(next_count);
        self.set_last_activated_label(label.to_string());
    }

    /// Applies any toggle, photo-mode, or reset [`CheatAction`] owned by [`CheatState`].
    ///
    /// World-side actions (such as spawning vehicles, healing, setting weather, or teleporting)
    /// return `None` so the scene layer executes their side effects.
    ///
    /// # Arguments
    ///
    /// - `CheatAction` - Cheat action to inspect and apply.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Status caption when handled internally, or `None` for world-side actions.
    pub fn apply_flag_action(&mut self, action: CheatAction) -> Option<&'static str> {
        let status: &'static str = match action {
            CheatAction::ToggleGodMode => {
                let next: bool = !self.get_god_mode();
                self.set_god_mode(next);
                if next {
                    STATUS_GOD_MODE_ON
                } else {
                    STATUS_GOD_MODE_OFF
                }
            }
            CheatAction::ToggleNoReload => {
                let next: bool = !self.get_no_reload();
                self.set_no_reload(next);
                if next {
                    STATUS_NO_RELOAD_ON
                } else {
                    STATUS_NO_RELOAD_OFF
                }
            }
            CheatAction::ToggleSuperJump => {
                let next: bool = !self.get_super_jump();
                self.set_super_jump(next);
                if next {
                    STATUS_SUPER_JUMP_ON
                } else {
                    STATUS_SUPER_JUMP_OFF
                }
            }
            CheatAction::ToggleSuperRun => {
                let next: bool = !self.get_super_run();
                self.set_super_run(next);
                if next {
                    STATUS_SUPER_RUN_ON
                } else {
                    STATUS_SUPER_RUN_OFF
                }
            }
            CheatAction::ToggleLowGravity => {
                let next: bool = !self.get_low_gravity();
                self.set_low_gravity(next);
                if next {
                    STATUS_LOW_GRAVITY_ON
                } else {
                    STATUS_LOW_GRAVITY_OFF
                }
            }
            CheatAction::CycleSlowMo => {
                let next: u8 = (self.get_slow_mo_index() + 1) % (CHEAT_SLOW_MO_SCALES.len() as u8);
                self.set_slow_mo_index(next);
                match next {
                    1 => STATUS_SLOW_MO_HALF,
                    2 => STATUS_SLOW_MO_QUARTER,
                    _ => STATUS_SLOW_MO_NORMAL,
                }
            }
            CheatAction::ToggleFreezeTime => {
                let next: bool = !self.get_freeze_time();
                self.set_freeze_time(next);
                if next {
                    STATUS_FREEZE_TIME_ON
                } else {
                    STATUS_FREEZE_TIME_OFF
                }
            }
            CheatAction::ToggleVehicleIndestructible => {
                let next: bool = !self.get_vehicle_indestructible();
                self.set_vehicle_indestructible(next);
                if next {
                    STATUS_VEHICLE_IRON_ON
                } else {
                    STATUS_VEHICLE_IRON_OFF
                }
            }
            CheatAction::ToggleNeverWanted => {
                let next: bool = !self.get_never_wanted();
                self.set_never_wanted(next);
                if next {
                    STATUS_NEVER_WANTED_ON
                } else {
                    STATUS_NEVER_WANTED_OFF
                }
            }
            CheatAction::TogglePhotoMode => {
                let next: bool = !self.get_photo().get_active();
                self.get_mut_photo().set_active(next);
                if !next {
                    self.get_mut_photo().set_hide_hud(false);
                }
                if next {
                    STATUS_PHOTO_ON
                } else {
                    STATUS_PHOTO_OFF
                }
            }
            CheatAction::CyclePhotoFilter => {
                let next: PhotoFilter = self.get_photo().get_filter().next();
                self.get_mut_photo().set_filter(next);
                next.name()
            }
            CheatAction::TogglePhotoHud => {
                let next: bool = !self.get_photo().get_hide_hud();
                self.get_mut_photo().set_hide_hud(next);
                if next {
                    STATUS_PHOTO_HUD_HIDDEN
                } else {
                    STATUS_PHOTO_HUD_VISIBLE
                }
            }
            CheatAction::ResetPhotoCamera => {
                self.get_mut_photo().reset_camera();
                STATUS_PHOTO_RESET
            }
            CheatAction::ResetAllCheats => {
                self.reset_all();
                STATUS_RESET_ALL
            }
            _ => return None,
        };
        self.record_activation(status);
        Some(status)
    }

    /// Resets every toggle cheat, slow-motion scale, and Photo Mode flag back to defaults.
    pub fn reset_all(&mut self) {
        self.set_god_mode(false);
        self.set_no_reload(false);
        self.set_super_jump(false);
        self.set_super_run(false);
        self.set_low_gravity(false);
        self.set_slow_mo_index(0);
        self.set_freeze_time(false);
        self.set_vehicle_indestructible(false);
        self.set_never_wanted(false);
        self.get_mut_photo().exit();
        self.get_mut_photo().reset_camera();
        self.get_mut_photo().set_filter(PhotoFilter::Natural);
        self.get_mut_code_buffer().clear();
    }
}
