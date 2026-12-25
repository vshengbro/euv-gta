use super::*;

/// Persistent player graphics, camera, audio, and HUD preferences.
#[derive(Clone, Copy, CustomDebug, Data, PartialEq)]
pub struct GameSettings {
    /// Active graphics quality preset.
    #[get(type(copy))]
    pub(crate) quality: GraphicsQuality,
    /// Active HDR filmic tonemapping operator.
    #[get(type(copy))]
    pub(crate) tonemap: TonemapMode,
    /// Camera vertical field of view in degrees (`45.0..=110.0`).
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
    /// Pointer look sensitivity multiplier (`0.1..=5.0`).
    #[get(type(copy))]
    pub(crate) mouse_sensitivity: f32,
    /// Whether vertical camera pitch look input is inverted.
    #[get(type(copy))]
    pub(crate) invert_y: bool,
    /// Global master audio gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) master_volume: f32,
    /// Sound effects audio gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) sfx_volume: f32,
    /// In-vehicle radio audio gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) radio_volume: f32,
    /// Global audio mute toggle.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Whether the lightweight FPS counter badge is displayed.
    #[get(type(copy))]
    pub(crate) show_fps: bool,
    /// UI HUD scale multiplier (`0.75..=1.5`).
    #[get(type(copy))]
    pub(crate) hud_scale: f32,
}

/// Complete persistent save-slot snapshot covering player state, world clock, missions, garage, and achievements.
#[derive(Clone, CustomDebug, Data)]
pub struct SaveSlotData {
    /// Wire schema version written with this snapshot (`SAVE_SCHEMA_VERSION`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Zero-based slot index (`0` = Autosave, `1..=3` = Manual slots).
    #[get(type(copy))]
    pub(crate) slot_index: u8,
    /// Unix UTC timestamp in seconds when the slot was saved.
    #[get(type(copy))]
    pub(crate) timestamp_secs: u64,
    /// Cumulative elapsed gameplay time in seconds for this save profile.
    #[get(type(copy))]
    pub(crate) play_time_secs: f32,
    /// Active playable protagonist.
    #[get(type(copy))]
    pub(crate) protagonist: Protagonist,
    /// Geographic Vice Coast district at save time.
    #[get(type(copy))]
    pub(crate) district: District,
    /// Player world position `[x, y, z]` in meters.
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    /// Player heading yaw angle in radians.
    #[get(type(copy))]
    pub(crate) player_yaw: f32,
    /// Player health hit points (`0.0..=100.0`).
    #[get(type(copy))]
    pub(crate) health: f32,
    /// Player body armor points (`0.0..=100.0`).
    #[get(type(copy))]
    pub(crate) armor: f32,
    /// Player cash balance in dollars.
    #[get(type(copy))]
    pub(crate) cash: u32,
    /// Persistent protagonist RPG skill ratings (`0.0..=100.0`).
    #[get(type(copy))]
    pub(crate) skills: PlayerSkills,
    /// Street reputation rating (`-100..=100`).
    #[get(type(copy))]
    pub(crate) reputation: i32,
    /// Total landed open-world stunt jumps.
    #[get(type(copy))]
    pub(crate) stunt_count: u32,
    /// Highest or active combat kill streak counter.
    #[get(type(copy))]
    pub(crate) kill_streak: u32,
    /// Cumulative Wasted hospital respawns.
    #[get(type(copy))]
    pub(crate) wasted_count: u32,
    /// Cumulative Busted police arrests.
    #[get(type(copy))]
    pub(crate) busted_count: u32,
    /// Diurnal world time of day in hours (`0.0..24.0`).
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    /// Active meteorological weather preset.
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    /// Selected weapon inventory slot index (`0..12`).
    #[get(type(copy))]
    pub(crate) active_weapon_slot: usize,
    /// Total completed Vice Coast missions.
    #[get(type(copy))]
    pub(crate) missions_completed: u32,
    /// Next rotating mission index in the mission queue.
    #[get(type(copy))]
    pub(crate) next_mission_idx: usize,
    /// Bitmask of discovered geographic districts (10 low bits).
    #[get(type(copy))]
    pub(crate) discovered_districts_mask: u16,
    /// Bitmask of unlocked [`AchievementId`] entries (12 low bits).
    #[get(type(copy))]
    pub(crate) achievements_mask: u32,
    /// Ordered list of saved player garage vehicle archetypes.
    pub(crate) garage_vehicles: Vec<VehicleKind>,
    /// Whether a custom GPS map waypoint is currently placed.
    #[get(type(copy))]
    pub(crate) custom_waypoint_active: bool,
    /// World `[x, z]` coordinates of the custom GPS waypoint.
    #[get(type(copy))]
    pub(crate) custom_waypoint_xz: [f32; 2],
}

/// Lightweight save-slot card metadata displayed in the Continue and Save/Load menu UI.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct SaveSlotSummary {
    /// Zero-based slot index (`0..4`).
    #[get(type(copy))]
    pub(crate) slot_index: u8,
    /// Whether this slot currently contains a valid save snapshot.
    #[get(type(copy))]
    pub(crate) occupied: bool,
    /// Unix UTC timestamp in seconds of the saved snapshot (`0` when empty).
    #[get(type(copy))]
    pub(crate) timestamp_secs: u64,
    /// Cumulative elapsed gameplay time in seconds.
    #[get(type(copy))]
    pub(crate) play_time_secs: f32,
    /// Protagonist active in the saved snapshot.
    #[get(type(copy))]
    pub(crate) protagonist: Protagonist,
    /// District where the player saved.
    #[get(type(copy))]
    pub(crate) district: District,
    /// Saved cash balance in dollars.
    #[get(type(copy))]
    pub(crate) cash: u32,
    /// Completed mission count in this slot.
    #[get(type(copy))]
    pub(crate) missions_completed: u32,
    /// Unlocked achievement count in this slot.
    #[get(type(copy))]
    pub(crate) achievements_count: u32,
}

/// Zero-sized namespace exposing CRC32 checksumming and save/settings wire codec entrypoints.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct SaveCodec;

/// In-memory key-value [`SaveBackend`] for headless execution and deterministic unit testing.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct InMemorySaveBackend {
    /// In-memory key-to-payload storage map.
    pub(crate) entries: HashMap<String, String>,
}

/// Native filesystem [`SaveBackend`] performing durable atomic `.tmp` + `rename` writes.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, CustomDebug, Data)]
pub struct DiskAtomicSaveBackend {
    /// Root directory where save slot and settings files are stored.
    pub(crate) dir: PathBuf,
}

/// Browser `window.localStorage` [`SaveBackend`] for WebAssembly builds.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, CustomDebug, Data)]
pub struct WebLocalSaveBackend {
    /// Key prefix isolating Vice Coast storage entries in `localStorage`.
    pub(crate) key_prefix: String,
}

/// Persistent save-slot, backup-rotation, and settings storage coordinator.
#[derive(CustomDebug, Data)]
pub struct SaveStorage {
    /// Platform-specific key-value storage backend.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) backend: Box<dyn SaveBackend>,
    /// Human-readable backend identifier for diagnostics.
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) backend_name: &'static str,
}
