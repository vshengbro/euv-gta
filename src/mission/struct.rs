use super::*;

/// Currently active Vice Coast mission state with waypoint and timer.
#[derive(Clone, Copy, CustomDebug, Data)]
pub struct ActiveMission {
    #[get(type(copy))]
    pub(crate) kind: MissionKind,
    #[get(type(copy))]
    pub(crate) title: &'static str,
    #[get(type(copy))]
    pub(crate) objective: &'static str,
    #[get(type(copy))]
    pub(crate) target_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) checkpoints_done: u32,
    #[get(type(copy))]
    pub(crate) checkpoints_total: u32,
    #[get(type(copy))]
    pub(crate) time_left: f32,
    #[get(type(copy))]
    pub(crate) reward_cash: u32,
}

/// Outcome returned when stepping the active mission for a frame.
#[derive(Clone, Copy, CustomDebug, Data, Default, New)]
pub struct MissionTickOutcome {
    #[get(type(copy))]
    pub(crate) checkpoint_hit: bool,
    #[get(type(copy))]
    pub(crate) completed_reward: u32,
    #[get(type(copy))]
    pub(crate) failed: bool,
}

/// Tracks active mission progression, completed missions, and stunt jump tally.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct MissionManager {
    #[get(type(copy))]
    pub(crate) active: Option<ActiveMission>,
    #[get(type(copy))]
    pub(crate) completed_count: u32,
    #[get(type(copy))]
    pub(crate) stunts_completed: u32,
    #[get(type(copy))]
    pub(crate) next_mission_idx: usize,
}
