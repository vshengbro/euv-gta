use super::*;

/// World pedestrian entity with locomotion, knockback physics, health, and AI state.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct Pedestrian {
    #[get(type(copy))]
    pub(crate) id: u32,
    #[get(type(copy))]
    pub(crate) role: PedRole,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) alive: bool,
    #[get(type(copy))]
    pub(crate) fleeing: bool,
    #[get(type(copy))]
    pub(crate) ragdoll_timer: f32,
    #[get(type(copy))]
    pub(crate) walk_phase: f32,
    #[get(type(copy))]
    pub(crate) shirt_color: [f32; 3],
    #[get(type(copy))]
    pub(crate) shoot_cooldown: f32,
}

/// Five-star GTA Wanted heat, Line-of-Sight evasion state, and police dispatch tracker.
#[derive(Clone, Copy, CustomDebug, Data, Default, New)]
pub struct WantedState {
    #[get(type(copy))]
    pub(crate) stars: u8,
    #[get(type(copy))]
    pub(crate) heat: f32,
    #[get(type(copy))]
    pub(crate) evade_timer: f32,
    #[get(type(copy))]
    pub(crate) los_visible: bool,
    #[get(type(copy))]
    pub(crate) spawn_cooldown: f32,
    #[get(type(copy))]
    pub(crate) roadblock_cooldown: f32,
    #[get(type(copy))]
    pub(crate) total_crimes: u32,
}

/// Manages Vice Coast pedestrians, officers, SWAT teams, mission hostiles, and the 5-star Wanted system.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct NpcSystem {
    pub(crate) peds: Vec<Pedestrian>,
    #[get(type(copy))]
    pub(crate) wanted: WantedState,
    #[get(type(copy))]
    pub(crate) next_id: u32,
}
