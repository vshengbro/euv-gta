use super::*;

/// Current wire schema version produced by [`SaveSlotData::encode`] and [`GameSettings::encode`].
pub const SAVE_SCHEMA_VERSION: u32 = 1;

/// Total number of persistent save slots (`0` = Autosave, `1..=3` = Manual slots).
pub const SAVE_SLOT_COUNT: usize = 4;

/// Ordered list of all 12 unlockable Vice Coast achievements.
pub const ALL_ACHIEVEMENTS: [AchievementId; 12] = [
    AchievementId::FirstRide,
    AchievementId::StuntMaster,
    AchievementId::HighRoller,
    AchievementId::FiveStarSurvivor,
    AchievementId::MissionVeteran,
    AchievementId::WorldExplorer,
    AchievementId::DriftKing,
    AchievementId::SkyCaptain,
    AchievementId::SeaWolf,
    AchievementId::Marksman,
    AchievementId::ArsenalMaster,
    AchievementId::PhotoArtist,
];

/// Valid 12-bit achievement bitmask covering all [`ALL_ACHIEVEMENTS`].
pub const ALL_ACHIEVEMENTS_MASK: u32 = (1_u32 << 12) - 1;

/// Valid 10-bit district discovery bitmask covering all 10 Vice Coast districts.
pub const ALL_DISTRICTS_MASK: u16 = (1_u16 << 10) - 1;

/// Ordered list of all graphics quality presets.
pub const ALL_GRAPHICS_QUALITIES: [GraphicsQuality; 4] = [
    GraphicsQuality::Low,
    GraphicsQuality::Medium,
    GraphicsQuality::High,
    GraphicsQuality::Ultra,
];

/// Ordered list of all HDR tonemapping modes.
pub const ALL_TONEMAP_MODES: [TonemapMode; 2] = [TonemapMode::AgX, TonemapMode::Aces];

/// Default gameplay vertical field of view in degrees.
pub const SETTINGS_DEFAULT_FOV_DEG: f32 = 65.0;

/// Minimum allowed gameplay vertical field of view in degrees.
pub const SETTINGS_MIN_FOV_DEG: f32 = 45.0;

/// Maximum allowed gameplay vertical field of view in degrees.
pub const SETTINGS_MAX_FOV_DEG: f32 = 110.0;

/// Default pointer look sensitivity multiplier.
pub const SETTINGS_DEFAULT_SENSITIVITY: f32 = 1.0;

/// Minimum allowed pointer look sensitivity multiplier.
pub const SETTINGS_MIN_SENSITIVITY: f32 = 0.1;

/// Maximum allowed pointer look sensitivity multiplier.
pub const SETTINGS_MAX_SENSITIVITY: f32 = 5.0;

/// Default global master volume in `[0.0, 1.0]`.
pub const SETTINGS_DEFAULT_MASTER_VOL: f32 = 0.85;

/// Default sound effects volume in `[0.0, 1.0]`.
pub const SETTINGS_DEFAULT_SFX_VOL: f32 = 0.90;

/// Default in-vehicle radio volume in `[0.0, 1.0]`.
pub const SETTINGS_DEFAULT_RADIO_VOL: f32 = 0.65;

/// Default HUD scale multiplier.
pub const SETTINGS_DEFAULT_HUD_SCALE: f32 = 1.0;

/// Minimum allowed HUD scale multiplier.
pub const SETTINGS_MIN_HUD_SCALE: f32 = 0.75;

/// Maximum allowed HUD scale multiplier.
pub const SETTINGS_MAX_HUD_SCALE: f32 = 1.5;

/// Upper bound on saved cash balance in dollars.
pub const SAVE_MAX_CASH: u32 = 999_999_999;

/// Maximum number of garage vehicles stored in a single save slot.
pub const SAVE_MAX_GARAGE_VEHICLES: usize = 32;

/// Upper bound on cumulative saved play time in seconds (`10,000` hours).
pub const SAVE_MAX_PLAY_TIME_SECS: f32 = 36_000_000.0;

/// Graphics quality label: Low.
pub const QUALITY_NAME_LOW: &str = "Low";

/// Graphics quality label: Medium.
pub const QUALITY_NAME_MEDIUM: &str = "Medium";

/// Graphics quality label: High.
pub const QUALITY_NAME_HIGH: &str = "High";

/// Graphics quality label: Ultra.
pub const QUALITY_NAME_ULTRA: &str = "Ultra";

/// Tonemap mode label: AgX Filmic.
pub const TONEMAP_NAME_AGX: &str = "AgX Filmic";

/// Tonemap mode label: ACES Cinema.
pub const TONEMAP_NAME_ACES: &str = "ACES Cinema";

/// Achievement title: First Ride.
pub const ACH_TITLE_FIRST_RIDE: &str = "First Ride";

/// Achievement description: First Ride.
pub const ACH_DESC_FIRST_RIDE: &str = "Commandeer and drive your first vehicle in Vice Coast.";

/// Achievement title: Stunt Master.
pub const ACH_TITLE_STUNT_MASTER: &str = "Stunt Master";

/// Achievement description: Stunt Master.
pub const ACH_DESC_STUNT_MASTER: &str = "Land three or more open-world stunt ramp jumps.";

/// Achievement title: High Roller.
pub const ACH_TITLE_HIGH_ROLLER: &str = "High Roller";

/// Achievement description: High Roller.
pub const ACH_DESC_HIGH_ROLLER: &str = "Hold at least $50,000 in cash on hand.";

/// Achievement title: Five-Star Survivor.
pub const ACH_TITLE_FIVE_STAR: &str = "Five-Star Survivor";

/// Achievement description: Five-Star Survivor.
pub const ACH_DESC_FIVE_STAR: &str = "Survive and evade a 5-star tactical police pursuit.";

/// Achievement title: Mission Veteran.
pub const ACH_TITLE_MISSION_VETERAN: &str = "Mission Veteran";

/// Achievement description: Mission Veteran.
pub const ACH_DESC_MISSION_VETERAN: &str = "Complete five Vice Coast open-world missions.";

/// Achievement title: World Explorer.
pub const ACH_TITLE_WORLD_EXPLORER: &str = "World Explorer";

/// Achievement description: World Explorer.
pub const ACH_DESC_WORLD_EXPLORER: &str = "Visit all ten geographic districts of Vice Coast.";

/// Achievement title: Drift King.
pub const ACH_TITLE_DRIFT_KING: &str = "Drift King";

/// Achievement description: Drift King.
pub const ACH_DESC_DRIFT_KING: &str = "Chain a high-speed street drift combo.";

/// Achievement title: Sky Captain.
pub const ACH_TITLE_SKY_CAPTAIN: &str = "Sky Captain";

/// Achievement description: Sky Captain.
pub const ACH_DESC_SKY_CAPTAIN: &str = "Pilot an attack helicopter over the Vice skyline.";

/// Achievement title: Sea Wolf.
pub const ACH_TITLE_SEA_WOLF: &str = "Sea Wolf";

/// Achievement description: Sea Wolf.
pub const ACH_DESC_SEA_WOLF: &str = "Captain a speedboat across Atlantic ocean waters.";

/// Achievement title: Marksman.
pub const ACH_TITLE_MARKSMAN: &str = "Marksman";

/// Achievement description: Marksman.
pub const ACH_DESC_MARKSMAN: &str = "Achieve a high-precision combat kill streak.";

/// Achievement title: Arsenal Master.
pub const ACH_TITLE_ARSENAL_MASTER: &str = "Arsenal Master";

/// Achievement description: Arsenal Master.
pub const ACH_DESC_ARSENAL_MASTER: &str = "Master the full 12-weapon Vice Coast arsenal.";

/// Achievement title: Photo Artist.
pub const ACH_TITLE_PHOTO_ARTIST: &str = "Photo Artist";

/// Achievement description: Photo Artist.
pub const ACH_DESC_PHOTO_ARTIST: &str = "Capture a stylized shot in Free-Cam Photo Mode.";

/// IEEE 802.3 reflected CRC32 polynomial.
pub(crate) const CRC32_IEEE_POLY: u32 = 0xEDB8_8320;

/// Header magic value identifying serialized save-slot payloads.
pub(crate) const SAVE_MAGIC_SLOT: &str = "EUVGTA_SAVE";

/// Header magic value identifying serialized game-settings payloads.
pub(crate) const SAVE_MAGIC_SETTINGS: &str = "EUVGTA_SETTINGS";

/// Wire key: format magic identifier.
pub(crate) const KEY_MAGIC: &str = "magic";

/// Wire key: schema version integer.
pub(crate) const KEY_SCHEMA: &str = "schema";

/// Wire key: IEEE CRC32 hexadecimal digest.
pub(crate) const KEY_CRC: &str = "crc";

/// Wire key: save slot index.
pub(crate) const KEY_SLOT: &str = "slot";

/// Wire key: save unix timestamp seconds.
pub(crate) const KEY_TIMESTAMP: &str = "timestamp";

/// Wire key: cumulative play time seconds.
pub(crate) const KEY_PLAY_TIME: &str = "play_time";

/// Wire key: protagonist enum code.
pub(crate) const KEY_PROTAGONIST: &str = "protagonist";

/// Wire key: district enum code.
pub(crate) const KEY_DISTRICT: &str = "district";

/// Wire key: player X coordinate.
pub(crate) const KEY_POS_X: &str = "pos_x";

/// Wire key: player Y coordinate.
pub(crate) const KEY_POS_Y: &str = "pos_y";

/// Wire key: player Z coordinate.
pub(crate) const KEY_POS_Z: &str = "pos_z";

/// Wire key: player heading yaw.
pub(crate) const KEY_YAW: &str = "yaw";

/// Wire key: player health.
pub(crate) const KEY_HEALTH: &str = "health";

/// Wire key: player body armor.
pub(crate) const KEY_ARMOR: &str = "armor";

/// Wire key: player cash balance.
pub(crate) const KEY_CASH: &str = "cash";

/// Wire key: protagonist stamina skill.
pub(crate) const KEY_SKILL_STAMINA: &str = "skill_stamina";

/// Wire key: protagonist driving skill.
pub(crate) const KEY_SKILL_DRIVING: &str = "skill_driving";

/// Wire key: protagonist shooting skill.
pub(crate) const KEY_SKILL_SHOOTING: &str = "skill_shooting";

/// Wire key: protagonist flying skill.
pub(crate) const KEY_SKILL_FLYING: &str = "skill_flying";

/// Wire key: protagonist strength skill.
pub(crate) const KEY_SKILL_STRENGTH: &str = "skill_strength";

/// Wire key: street reputation score.
pub(crate) const KEY_REPUTATION: &str = "reputation";

/// Wire key: landed stunt count.
pub(crate) const KEY_STUNT_COUNT: &str = "stunt_count";

/// Wire key: combat kill streak.
pub(crate) const KEY_KILL_STREAK: &str = "kill_streak";

/// Wire key: Wasted death tally.
pub(crate) const KEY_WASTED_COUNT: &str = "wasted_count";

/// Wire key: Busted arrest tally.
pub(crate) const KEY_BUSTED_COUNT: &str = "busted_count";

/// Wire key: diurnal world clock hour.
pub(crate) const KEY_TIME_OF_DAY: &str = "time_of_day";

/// Wire key: active meteorological weather code.
pub(crate) const KEY_WEATHER: &str = "weather";

/// Wire key: equipped weapon slot index.
pub(crate) const KEY_WEAPON_SLOT: &str = "weapon_slot";

/// Wire key: completed mission count.
pub(crate) const KEY_MISSIONS_COMPLETED: &str = "missions_completed";

/// Wire key: next rotating mission index.
pub(crate) const KEY_NEXT_MISSION_IDX: &str = "next_mission_idx";

/// Wire key: discovered districts bitmask.
pub(crate) const KEY_DISCOVERED_MASK: &str = "discovered_mask";

/// Wire key: unlocked achievements bitmask.
pub(crate) const KEY_ACHIEVEMENTS_MASK: &str = "achievements_mask";

/// Wire key: comma-separated garage vehicle codes.
pub(crate) const KEY_GARAGE: &str = "garage";

/// Wire key: custom GPS waypoint active flag.
pub(crate) const KEY_WAYPOINT_ACTIVE: &str = "waypoint_active";

/// Wire key: custom GPS waypoint X coordinate.
pub(crate) const KEY_WAYPOINT_X: &str = "waypoint_x";

/// Wire key: custom GPS waypoint Z coordinate.
pub(crate) const KEY_WAYPOINT_Z: &str = "waypoint_z";

/// Wire key: graphics quality preset code.
pub(crate) const KEY_SET_QUALITY: &str = "quality";

/// Wire key: tonemap mode code.
pub(crate) const KEY_SET_TONEMAP: &str = "tonemap";

/// Wire key: gameplay camera FOV in degrees.
pub(crate) const KEY_SET_FOV: &str = "fov_deg";

/// Wire key: mouse look sensitivity multiplier.
pub(crate) const KEY_SET_SENSITIVITY: &str = "mouse_sensitivity";

/// Wire key: invert Y-axis flag.
pub(crate) const KEY_SET_INVERT_Y: &str = "invert_y";

/// Wire key: global master volume.
pub(crate) const KEY_SET_MASTER_VOL: &str = "master_volume";

/// Wire key: SFX volume.
pub(crate) const KEY_SET_SFX_VOL: &str = "sfx_volume";

/// Wire key: radio volume.
pub(crate) const KEY_SET_RADIO_VOL: &str = "radio_volume";

/// Wire key: global mute flag.
pub(crate) const KEY_SET_MUTED: &str = "muted";

/// Wire key: FPS overlay toggle flag.
pub(crate) const KEY_SET_SHOW_FPS: &str = "show_fps";

/// Wire key: HUD scale multiplier.
pub(crate) const KEY_SET_HUD_SCALE: &str = "hud_scale";

/// Storage key for primary persisted game settings.
pub(crate) const STORAGE_KEY_SETTINGS: &str = "settings.cfg";

/// Storage key for backup persisted game settings.
pub(crate) const STORAGE_KEY_SETTINGS_BAK: &str = "settings.cfg.bak";

/// Backend diagnostic label: in-memory storage.
pub(crate) const BACKEND_NAME_MEMORY: &str = "in_memory";

/// Backend diagnostic label: atomic native filesystem storage.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const BACKEND_NAME_DISK: &str = "disk_atomic";

/// Backend diagnostic label: browser `localStorage`.
#[cfg(target_arch = "wasm32")]
pub(crate) const BACKEND_NAME_WEB: &str = "web_local_storage";

/// Backend diagnostic label: custom user-supplied backend.
pub(crate) const BACKEND_NAME_CUSTOM: &str = "custom";

/// Browser `localStorage` key prefix for Vice Coast persistence.
#[cfg(target_arch = "wasm32")]
pub(crate) const WEB_STORAGE_KEY_PREFIX: &str = "euv_gta_v1_";

/// Application save folder name under the OS user-data directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SAVE_APP_DIR_NAME: &str = "euv-gta";

/// Relative fallback save directory when OS user-data env vars are unavailable.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SAVE_FALLBACK_DIR: &str = ".euv-gta-saves";

/// Environment variable name: POSIX user home directory.
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "windows")))]
pub(crate) const ENV_HOME: &str = "HOME";

/// Environment variable name: XDG user data home directory.
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "macos"),
    not(target_os = "windows")
))]
pub(crate) const ENV_XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// Environment variable name: Windows roaming AppData directory.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const ENV_APPDATA: &str = "APPDATA";

/// macOS `Library` parent folder under `HOME`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const MACOS_LIBRARY_DIR: &str = "Library";

/// macOS `Application Support` folder under `Library`.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const MACOS_APP_SUPPORT_DIR: &str = "Application Support";

/// Linux `.local` parent folder under `HOME`.
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "macos"),
    not(target_os = "windows")
))]
pub(crate) const LINUX_LOCAL_DIR: &str = ".local";

/// Linux `share` folder under `.local`.
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "macos"),
    not(target_os = "windows")
))]
pub(crate) const LINUX_SHARE_DIR: &str = "share";

/// Fallback filename used when a storage key sanitizes to empty.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const DISK_FALLBACK_KEY: &str = "default.sav";
