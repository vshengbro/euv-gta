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

pub(crate) const TOAST_WELCOME: &str =
    "Welcome to Vice Coast! Press F near the supercar, X for Special Ability, or M for a mission.";
pub(crate) const TOAST_PAY_N_SPRAY: &str =
    "Pay 'n' Spray: Vehicle repaired & Wanted level cleared!";
pub(crate) const TOAST_AMMU_NATION: &str = "Ammu-Nation: Armor & all weapon ammo restocked!";
pub(crate) const TOAST_SAFEHOUSE: &str = "Safehouse: Health restored & time advanced 6 hours.";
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
    "Unknown command. Try /car heli, /wanted 3, /time night, /tp beach";
pub(crate) const TOAST_MISSION_FAILED: &str = "MISSION FAILED - Time expired!";
pub(crate) const PROMPT_ENTER_VEHICLE: &str = "Press [F] to Enter / Hijack Vehicle";
