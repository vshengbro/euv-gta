/// Initial player cash balance in Vice Coast dollars.
pub const INITIAL_CASH: u32 = 25_000;

/// Initial time of day (`0.73` = iconic Vice Coast golden sunset entering neon twilight).
pub const INITIAL_TIME_OF_DAY: f32 = 0.73;

/// On-foot player walk speed in meters per second.
pub const PLAYER_WALK_SPEED: f32 = 6.2;

/// On-foot player sprint speed in meters per second.
pub const PLAYER_SPRINT_SPEED: f32 = 10.6;

/// On-foot player jump impulse velocity in meters per second.
pub const PLAYER_JUMP_SPEED: f32 = 8.4;

/// Gravity acceleration for on-foot player movement.
pub const PLAYER_GRAVITY: f32 = 22.0;

/// Interval in seconds between automatic background saves to slot 0.
pub const AUTOSAVE_INTERVAL_SECS: f32 = 60.0;

/// Respawn cooldown in seconds after collecting a world supply pickup.
pub const PICKUP_RESPAWN_SECS: f32 = 35.0;

/// Horizontal pickup collection radius in meters.
pub const PICKUP_COLLECT_RADIUS: f32 = 2.8;

pub(crate) const TOAST_WELCOME: &str = "Welcome to Vice Coast! Press F for supercar, Q for Weapon Wheel, HOME/~ for Cheat Trainer, P for Photo Mode.";
pub(crate) const TOAST_PAY_N_SPRAY: &str =
    "Pay 'n' Spray: Vehicle repaired & Wanted level cleared!";
pub(crate) const TOAST_AMMU_NATION: &str = "Ammu-Nation: Armor & all weapon ammo restocked!";
pub(crate) const TOAST_SAFEHOUSE: &str = "Safehouse: Health restored, game saved & time +6h.";
pub(crate) const TOAST_WASTED: &str = "WASTED - Respawned at Oceanview Medical Center (-$500).";
pub(crate) const TOAST_BUSTED: &str = "BUSTED - Released from Vice PD Precinct (-$750 bail).";
pub(crate) const TOAST_PARACHUTE: &str = "Parachute Deployed! Steer with WASD to glide safely.";
pub(crate) const RADIO_STATIONS: [&str; 5] = [
    "Radio OFF",
    "Flash FM (80s Synthwave)",
    "V-Rock (Classic Rock)",
    "Vice Wave (Neon Electro)",
    "Fever 105 (Funk & Soul)",
];
pub(crate) const TOAST_CMD_UNKNOWN: &str =
    "Unknown command. Try /car bike|truck|heli, /wanted 3, /tp beach|island, /god, /cheat, /save";
pub(crate) const TOAST_MISSION_FAILED: &str = "MISSION FAILED - Time expired!";
pub(crate) const PROMPT_ENTER_VEHICLE: &str = "Press [F] to Enter / Hijack Vehicle";
pub(crate) const TOAST_SAVE_OK: &str = "Game saved successfully!";
pub(crate) const TOAST_SAVE_FAIL: &str = "Save failed: storage unavailable.";
pub(crate) const TOAST_LOAD_FAIL: &str = "Save slot is empty or corrupted.";
pub(crate) const TOAST_SLOT_CLEARED: &str = "Save slot deleted.";
pub(crate) const TOAST_SETTINGS_SAVED: &str = "Settings applied & saved.";
pub(crate) const TOAST_PHOTO_ENTER: &str =
    "Photo Mode active - WASD fly, F filter, H hide HUD, ESC exit.";
pub(crate) const TOAST_PHOTO_EXIT: &str = "Exited Photo Mode.";
pub(crate) const TOAST_WAYPOINT_CLEARED: &str = "Custom GPS waypoint cleared.";
pub(crate) const TOAST_NO_WAYPOINT: &str = "No GPS waypoint or mission active. Press U to set one.";
pub(crate) const TOAST_NEED_VEHICLE: &str = "Enter a vehicle first to repair & boost.";
pub(crate) const TOAST_PICKUP_HEALTH: &str = "Medkit collected (+35 HP)";
pub(crate) const TOAST_PICKUP_ARMOR: &str = "Body Armor collected (+35 Armor)";
pub(crate) const TOAST_PICKUP_CASH: &str = "Cash Stash collected (+$1,000)";
pub(crate) const TOAST_PICKUP_NITRO: &str = "Nitrous Canister collected (100% Nitro)";
pub(crate) const TOAST_CHEAT_HEAL: &str = "CHEAT: Full Health & Armor Restored";
pub(crate) const TOAST_CHEAT_WEAPONS: &str = "CHEAT: All 12 Weapons & Full Ammo Granted";
pub(crate) const TOAST_CHEAT_CASH: &str = "CHEAT: +$250,000 Added to Wallet";
pub(crate) const TOAST_CHEAT_REPAIR: &str = "CHEAT: Vehicle Repaired & Super Boosted!";
pub(crate) const IS_NATIVE_MOBILE_OS: bool = cfg!(any(target_os = "ios", target_os = "android"));
