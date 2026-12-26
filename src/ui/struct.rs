use super::*;

/// Immutable per-frame HUD and menu snapshot rendered over the 3D PBR viewport.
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
    pub(crate) safe_bottom: f32,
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
    pub(crate) radio_station_name: &'static str,
    #[get(type(copy))]
    pub(crate) camera_mode: CameraMode,
    #[get(type(copy))]
    pub(crate) fps: f32,
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
    #[get(type(copy))]
    pub(crate) active_modal: MenuModal,
    #[get(type(copy))]
    pub(crate) settings: GameSettings,
    #[get(type(copy))]
    pub(crate) settings_cursor: usize,
    #[get(type(copy))]
    pub(crate) save_cursor: usize,
    #[get(type(copy))]
    pub(crate) save_summaries: [SaveSlotSummary; SAVE_SLOT_COUNT],
    #[get(type(copy))]
    pub(crate) has_continue_save: bool,
    #[get(type(copy))]
    pub(crate) trainer_open: bool,
    #[get(type(copy))]
    pub(crate) trainer_tab: CheatTrainerTab,
    #[get(type(copy))]
    pub(crate) trainer_cursor: usize,
    #[get(type(copy))]
    pub(crate) active_cheats_count: usize,
    pub(crate) trainer_items: Vec<CheatTrainerItem>,
    #[get(type(copy))]
    pub(crate) photo: PhotoModeState,
    #[get(type(copy))]
    pub(crate) achievements_mask: u32,
    #[get(type(copy))]
    pub(crate) discovered_districts_mask: u16,
    #[get(type(copy))]
    pub(crate) show_debug: bool,
    #[get(type(copy))]
    pub(crate) console_open: bool,
    pub(crate) console_text: String,
    pub(crate) toast_text: String,
    pub(crate) achievement_banner: String,
    pub(crate) prompt_text: String,
    #[get(type(copy))]
    pub(crate) active_vehicle: Option<usize>,
    #[get(type(copy))]
    pub(crate) active_mission: Option<ActiveMission>,
    #[get(type(copy))]
    pub(crate) custom_waypoint: Option<[f32; 2]>,
    pub(crate) gps_route: Vec<[f32; 2]>,
    pub(crate) pickups: Vec<WorldPickup>,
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

/// Shared responsive geometry for the Main Title Lobby card and interactive buttons.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct LobbyLayout {
    #[get(type(copy))]
    pub(crate) card_rect: Rect,
    #[get(type(copy))]
    pub(crate) title_pos: [f32; 2],
    #[get(type(copy))]
    pub(crate) title_size: f32,
    #[get(type(copy))]
    pub(crate) subtitle_pos: [f32; 2],
    #[get(type(copy))]
    pub(crate) subtitle_size: f32,
    #[get(type(copy))]
    pub(crate) continue_rect: Option<Rect>,
    #[get(type(copy))]
    pub(crate) play_rect: Rect,
    #[get(type(copy))]
    pub(crate) protagonist_rect: Rect,
    #[get(type(copy))]
    pub(crate) district_rect: Rect,
    #[get(type(copy))]
    pub(crate) weather_rect: Rect,
    #[get(type(copy))]
    pub(crate) sub_rects: [Rect; 3],
    #[get(type(copy))]
    pub(crate) footer_rect: Rect,
    #[get(type(copy))]
    pub(crate) compact_height: bool,
    #[get(type(copy))]
    pub(crate) side_by_side_selectors: bool,
}

/// Shared non-overlapping responsive geometry for all gameplay HUD panels and touch controls.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct GameplayHudLayout {
    #[get(type(copy))]
    pub(crate) pause_rect: Rect,
    #[get(type(copy))]
    pub(crate) fps_rect: Rect,
    #[get(type(copy))]
    pub(crate) status_rect: Rect,
    #[get(type(copy))]
    pub(crate) toast_bounds: Rect,
    #[get(type(copy))]
    pub(crate) mission_bounds: Rect,
    #[get(type(copy))]
    pub(crate) minimap_rect: Rect,
    #[get(type(copy))]
    pub(crate) vitals_rect: Rect,
    #[get(type(copy))]
    pub(crate) joystick_center: [f32; 2],
    #[get(type(copy))]
    pub(crate) joystick_radius: f32,
    #[get(type(copy))]
    pub(crate) joystick_bounds: Rect,
    #[get(type(copy))]
    pub(crate) btn_fire_rect: Rect,
    #[get(type(copy))]
    pub(crate) btn_car_rect: Rect,
    #[get(type(copy))]
    pub(crate) btn_jump_rect: Rect,
    #[get(type(copy))]
    pub(crate) speedo_rect: Rect,
    #[get(type(copy))]
    pub(crate) compact_status: bool,
    #[get(type(copy))]
    pub(crate) compact_fps: bool,
}

/// Stateless 2D overlay renderer for the Vice Coast GTA Lobby, Menus, Cheat Trainer, Photo Mode, and HUD.
#[derive(Clone, Copy, CustomDebug, Default)]
pub struct GtaHudRenderer;
