use super::*;

/// Complete live Vice Coast GTA open-world scene implementing `euv::GameScene`.
#[derive(CustomDebug, Data)]
pub struct ViceScene {
    pub(crate) city: Arc<CityWorld>,
    pub(crate) street_props: Vec<StreetProp>,
    pub(crate) pickups: Vec<WorldPickup>,
    pub(crate) vehicles: VehicleSystem,
    pub(crate) npcs: NpcSystem,
    pub(crate) combat: CombatSystem,
    pub(crate) missions: MissionManager,
    pub(crate) vfx: VfxSystem,
    pub(crate) input_tracker: GtaInputTracker,
    pub(crate) audio: AudioEngine,
    pub(crate) cheats: CheatState,
    #[get(type(copy))]
    pub(crate) settings: GameSettings,
    pub(crate) storage: SaveStorage,
    #[get(type(copy))]
    pub(crate) save_summaries: [SaveSlotSummary; SAVE_SLOT_COUNT],
    pub(crate) garage_vehicles: Vec<VehicleKind>,
    pub(crate) renderer: Option<GpuCityRenderer>,
    #[get(type(copy))]
    pub(crate) phase: GamePhase,
    #[get(type(copy))]
    pub(crate) active_modal: MenuModal,
    #[get(type(copy))]
    pub(crate) settings_cursor: usize,
    #[get(type(copy))]
    pub(crate) save_cursor: usize,
    #[get(type(copy))]
    pub(crate) overlay_timer: f32,
    #[get(type(copy))]
    pub(crate) start_district: District,
    #[get(type(copy))]
    pub(crate) profile: PlayerProfile,
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) player_vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) player_yaw: f32,
    #[get(type(copy))]
    pub(crate) player_health: f32,
    #[get(type(copy))]
    pub(crate) player_armor: f32,
    #[get(type(copy))]
    pub(crate) cash: u32,
    #[get(type(copy))]
    pub(crate) active_vehicle: Option<usize>,
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) lightning_flash: f32,
    #[get(type(copy))]
    pub(crate) lightning_timer: f32,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) play_time_secs: f32,
    #[get(type(copy))]
    pub(crate) autosave_timer: f32,
    #[get(type(copy))]
    pub(crate) fps_smooth: f32,
    #[get(type(copy))]
    pub(crate) radio_on: bool,
    #[get(type(copy))]
    pub(crate) radio_station: u8,
    #[get(type(copy))]
    pub(crate) radio_timer: f32,
    #[get(type(copy))]
    pub(crate) cam_look_cooldown: f32,
    #[get(type(copy))]
    pub(crate) parachuting: bool,
    #[get(type(copy))]
    pub(crate) siren_timer: f32,
    #[get(type(copy))]
    pub(crate) gunfire_timer: f32,
    #[get(type(copy))]
    pub(crate) hit_stop_timer: f32,
    #[get(type(copy))]
    pub(crate) screen_shake: f32,
    #[get(type(copy))]
    pub(crate) fov_kick: f32,
    #[get(type(copy))]
    pub(crate) show_debug: bool,
    #[get(type(copy))]
    pub(crate) console_open: bool,
    pub(crate) console_text: String,
    pub(crate) toast_text: String,
    #[get(type(copy))]
    pub(crate) toast_timer: f32,
    pub(crate) achievement_banner: String,
    #[get(type(copy))]
    pub(crate) achievement_timer: f32,
    #[get(type(copy))]
    pub(crate) discovered_districts_mask: u16,
    #[get(type(copy))]
    pub(crate) achievements_mask: u32,
    #[get(type(copy))]
    pub(crate) weapons_fired_mask: u16,
    #[get(type(copy))]
    pub(crate) peak_wanted_stars: u8,
    #[get(type(copy))]
    pub(crate) custom_waypoint: Option<[f32; 2]>,
    #[get(type(copy))]
    pub(crate) waypoint_landmark_cursor: usize,
    pub(crate) gps_route_cache: Vec<[f32; 2]>,
    #[get(type(copy))]
    pub(crate) last_stats: RenderStats,
    #[get(type(copy))]
    pub(crate) last_vp: [f32; 2],
    pub(crate) safe_area_signal: Option<Signal<SafeAreaInsets>>,
    #[get(type(copy))]
    pub(crate) touch_move_active: bool,
    #[get(type(copy))]
    pub(crate) touch_move_origin: [f32; 2],
    #[get(type(copy))]
    pub(crate) touch_move_vec: [f32; 2],
    #[get(type(copy))]
    pub(crate) touch_look_active: bool,
    #[get(type(copy))]
    pub(crate) touch_look_last: [f32; 2],
    #[get(type(copy))]
    pub(crate) touch_fire_down: bool,
    #[get(type(copy))]
    pub(crate) touch_brake_down: bool,
}
