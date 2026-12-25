use super::*;

/// Single selectable action row displayed inside the interactive Cheat Trainer panel.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct CheatTrainerItem {
    /// Human-readable row caption displayed in the trainer UI.
    #[get(type(copy))]
    pub(crate) label: &'static str,
    /// Cheat action executed when the player confirms this row.
    #[get(type(copy))]
    pub(crate) action: CheatAction,
    /// Whether the underlying toggle cheat is currently enabled.
    #[get(type(copy))]
    pub(crate) active: bool,
}

/// Free-camera Photo Mode pose, field of view, HUD visibility, and color filter state.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct PhotoModeState {
    /// Whether Free-Cam Photo Mode is currently active.
    #[get(type(copy))]
    pub(crate) active: bool,
    /// Whether HUD chrome is hidden for clean screenshots in Photo Mode.
    #[get(type(copy))]
    pub(crate) hide_hud: bool,
    /// World-space free camera eye coordinates `[x, y, z]`.
    #[get(type(copy))]
    pub(crate) cam_pos: [f32; 3],
    /// Camera horizontal heading yaw angle in radians.
    #[get(type(copy))]
    pub(crate) cam_yaw: f32,
    /// Camera vertical pitch angle in radians.
    #[get(type(copy))]
    pub(crate) cam_pitch: f32,
    /// Camera Dutch-tilt roll angle in radians.
    #[get(type(copy))]
    pub(crate) cam_roll: f32,
    /// Camera vertical field of view in degrees.
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
    /// Active post-process color grading preset.
    #[get(type(copy))]
    pub(crate) filter: PhotoFilter,
}

/// Complete built-in GTA Cheat Trainer, real-time classic cheat code detector, and Photo Mode state.
#[derive(Clone, CustomDebug, Data)]
pub struct CheatState {
    /// Whether the player is immune to incoming damage.
    #[get(type(copy))]
    pub(crate) god_mode: bool,
    /// Whether weapons fire without consuming magazine ammo or reloading.
    #[get(type(copy))]
    pub(crate) no_reload: bool,
    /// Whether on-foot jumping uses the super jump impulse multiplier.
    #[get(type(copy))]
    pub(crate) super_jump: bool,
    /// Whether on-foot sprinting uses the super run speed multiplier.
    #[get(type(copy))]
    pub(crate) super_run: bool,
    /// Whether world gravity is scaled down to moon gravity.
    #[get(type(copy))]
    pub(crate) low_gravity: bool,
    /// Active slow-motion step index (`0 = 1.0x`, `1 = 0.5x`, `2 = 0.25x`).
    #[get(type(copy))]
    pub(crate) slow_mo_index: u8,
    /// Whether the diurnal day/night clock is frozen.
    #[get(type(copy))]
    pub(crate) freeze_time: bool,
    /// Whether the player's current vehicle ignores collision and weapon damage.
    #[get(type(copy))]
    pub(crate) vehicle_indestructible: bool,
    /// Whether the player is permanently prevented from gaining Wanted stars.
    #[get(type(copy))]
    pub(crate) never_wanted: bool,
    /// Whether the interactive Cheat Trainer UI overlay is open.
    #[get(type(copy))]
    pub(crate) trainer_open: bool,
    /// Currently selected Cheat Trainer category tab.
    #[get(type(copy))]
    pub(crate) trainer_tab: CheatTrainerTab,
    /// Zero-based highlighted row index within the active trainer tab.
    #[get(type(copy))]
    pub(crate) trainer_cursor: usize,
    /// Embedded Free-Cam Photo Mode controller state.
    #[get(type(copy))]
    pub(crate) photo: PhotoModeState,
    /// Sliding buffer of the last 16 uppercase ASCII letters typed for classic cheat detection.
    pub(crate) code_buffer: String,
    /// Total number of cheat activations recorded during the session.
    #[get(type(copy))]
    pub(crate) cheats_activated_count: u32,
    /// Display caption of the most recently triggered cheat action.
    pub(crate) last_activated_label: String,
}
