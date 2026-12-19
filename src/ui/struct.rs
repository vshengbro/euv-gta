use super::*;

/// Immutable per-frame HUD and menu snapshot rendered over the 3D Metal PBR viewport.
#[derive(Clone, CustomDebug, Getter)]
pub struct HudSnapshot {
    #[get(type(copy))]
    pub(crate) phase: GamePhase,
    #[get(type(copy))]
    pub(crate) vp_w: f32,
    #[get(type(copy))]
    pub(crate) vp_h: f32,
    #[get(type(copy))]
    pub(crate) safe_top: f32,
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) player_yaw: f32,
    #[get(type(copy))]
    pub(crate) health: f32,
    #[get(type(copy))]
    pub(crate) armor: f32,
    #[get(type(copy))]
    pub(crate) profile: PlayerProfile,
    #[get(type(copy))]
    pub(crate) cash: u32,
    #[get(type(copy))]
    pub(crate) wanted: WantedState,
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) start_district: District,
    #[get(type(copy))]
    pub(crate) district_name: &'static str,
    #[get(type(copy))]
    pub(crate) fps: f32,
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
    #[get(type(copy))]
    pub(crate) show_help: bool,
    #[get(type(copy))]
    pub(crate) show_debug: bool,
    #[get(type(copy))]
    pub(crate) console_open: bool,
    pub(crate) console_text: String,
    pub(crate) toast_text: String,
    pub(crate) prompt_text: String,
    #[get(type(copy))]
    pub(crate) active_vehicle: Option<usize>,
    #[get(type(copy))]
    pub(crate) active_mission: Option<ActiveMission>,
    #[get(type(copy))]
    pub(crate) stats: RenderStats,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) damage_flash: f32,
    #[get(type(copy))]
    pub(crate) touch_active: bool,
    #[get(type(copy))]
    pub(crate) touch_move_active: bool,
    #[get(type(copy))]
    pub(crate) touch_move_origin: [f32; 2],
    #[get(type(copy))]
    pub(crate) touch_move_vec: [f32; 2],
}

/// Stateless 2D overlay renderer for the Vice Coast GTA Lobby, Pause Menu, and HUD.
#[derive(Clone, Copy, CustomDebug, Default)]
pub struct GtaHudRenderer;
