use super::*;

/// Per-frame player vehicle control inputs.
#[derive(Clone, Copy, CustomDebug, Data, Default, New)]
pub struct DriveInput {
    #[get(type(copy))]
    pub(crate) throttle: f32,
    #[get(type(copy))]
    pub(crate) steer: f32,
    #[get(type(copy))]
    pub(crate) handbrake: bool,
    #[get(type(copy))]
    pub(crate) nitro: bool,
    #[get(type(copy))]
    pub(crate) ascend: f32,
}

/// Simulation options passed into [`VehicleSystem::step_all_with_config`].
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct VehicleStepConfig {
    #[get(type(copy))]
    pub(crate) sim_time: f32,
    #[get(type(copy))]
    pub(crate) gravity_scale: f32,
    #[get(type(copy))]
    pub(crate) player_indestructible: bool,
    #[get(type(copy))]
    pub(crate) active_idx: Option<usize>,
    #[get(type(copy))]
    pub(crate) wanted_stars: u8,
}

/// Significant gameplay events emitted during a vehicle physics tick.
#[derive(Clone, Copy, CustomDebug, Data, Default)]
pub struct VehicleStepEvents {
    #[get(type(copy))]
    pub(crate) crashed: bool,
    #[get(type(copy))]
    pub(crate) exploded: bool,
    #[get(type(copy))]
    pub(crate) stunt_air_time: f32,
    #[get(type(copy))]
    pub(crate) stunt_distance: f32,
    #[get(type(copy))]
    pub(crate) stunt_completed: bool,
    #[get(type(copy))]
    pub(crate) nitro_active: bool,
    #[get(type(copy))]
    pub(crate) drifting_active: bool,
    #[get(type(copy))]
    pub(crate) collision_impact: f32,
}

/// Complete kinematic, wheel animation, suspension, and damage state of a single world vehicle.
#[derive(Clone, CustomDebug, Data)]
pub struct Vehicle {
    #[get(type(copy))]
    pub(crate) id: u32,
    #[get(type(copy))]
    pub(crate) kind: VehicleKind,
    #[get(type(copy))]
    pub(crate) role: VehicleRole,
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) yaw: f32,
    #[get(type(copy))]
    pub(crate) pitch: f32,
    #[get(type(copy))]
    pub(crate) roll: f32,
    #[get(type(copy))]
    pub(crate) speed: f32,
    #[get(type(copy))]
    pub(crate) wheel_spin: f32,
    #[get(type(copy))]
    pub(crate) wheel_steer: f32,
    #[get(type(copy))]
    pub(crate) suspension_offset: f32,
    #[get(type(copy))]
    pub(crate) braking: bool,
    #[get(type(copy))]
    pub(crate) reversing: bool,
    #[get(type(copy))]
    pub(crate) on_fire: bool,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) max_health: f32,
    #[get(type(copy))]
    pub(crate) nitro: f32,
    #[get(type(copy))]
    pub(crate) drifting: bool,
    #[get(type(copy))]
    pub(crate) siren_on: bool,
    #[get(type(copy))]
    pub(crate) siren_phase: f32,
    #[get(type(copy))]
    pub(crate) rotor_angle: f32,
    #[get(type(copy))]
    pub(crate) lane_index: usize,
    #[get(type(copy))]
    pub(crate) destroyed: bool,
    #[get(type(copy))]
    pub(crate) air_time: f32,
    #[get(type(copy))]
    pub(crate) launch_pos: [f32; 3],
}

/// Manages all drivable, traffic, police, aerial, and marine vehicles in Vice Coast.
#[derive(Clone, CustomDebug, Data)]
pub struct VehicleSystem {
    pub(crate) vehicles: Vec<Vehicle>,
    #[get(type(copy))]
    pub(crate) next_id: u32,
}
