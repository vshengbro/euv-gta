use super::*;

/// Persistent GTA5-style RPG skill ratings (`0.0..=100.0`) that level up through gameplay.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct PlayerSkills {
    #[get(type(copy))]
    pub(crate) stamina: f32,
    #[get(type(copy))]
    pub(crate) driving: f32,
    #[get(type(copy))]
    pub(crate) shooting: f32,
    #[get(type(copy))]
    pub(crate) flying: f32,
    #[get(type(copy))]
    pub(crate) strength: f32,
}

/// Complete player character state, special ability meter, behavioral flow combos, and social reputation.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct PlayerProfile {
    #[get(type(copy))]
    pub(crate) protagonist: Protagonist,
    #[get(type(copy))]
    pub(crate) stamina: f32,
    #[get(type(copy))]
    pub(crate) special_meter: f32,
    #[get(type(copy))]
    pub(crate) special_active: bool,
    #[get(type(copy))]
    pub(crate) skills: PlayerSkills,
    #[get(type(copy))]
    pub(crate) kill_streak: u32,
    #[get(type(copy))]
    pub(crate) combo_count: u32,
    #[get(type(copy))]
    pub(crate) combo_timer: f32,
    #[get(type(copy))]
    pub(crate) reputation: i32,
    #[get(type(copy))]
    pub(crate) stunt_count: u32,
    #[get(type(copy))]
    pub(crate) drift_combo_cash: i32,
    #[get(type(copy))]
    pub(crate) hitmarker_timer: f32,
    #[get(type(copy))]
    pub(crate) hitmarker_crit: bool,
    #[get(type(copy))]
    pub(crate) damage_flash: f32,
    #[get(type(copy))]
    pub(crate) busted_progress: f32,
    #[get(type(copy))]
    pub(crate) wasted_count: u32,
    #[get(type(copy))]
    pub(crate) busted_count: u32,
    #[get(type(copy))]
    pub(crate) walk_cycle: f32,
}
