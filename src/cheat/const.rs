use super::*;

/// Ordered list of all seven Cheat Trainer category tabs.
pub const ALL_CHEAT_TABS: [CheatTrainerTab; 7] = [
    CheatTrainerTab::Player,
    CheatTrainerTab::Vehicles,
    CheatTrainerTab::Weapons,
    CheatTrainerTab::World,
    CheatTrainerTab::Wanted,
    CheatTrainerTab::Teleport,
    CheatTrainerTab::PhotoMode,
];

/// Ordered list of all five Photo Mode color grading filters.
pub const ALL_PHOTO_FILTERS: [PhotoFilter; 5] = [
    PhotoFilter::Natural,
    PhotoFilter::ViceNeon,
    PhotoFilter::GoldenCinema,
    PhotoFilter::Noir,
    PhotoFilter::Vaporwave,
];

/// Maximum number of trailing uppercase ASCII characters kept in the cheat code sliding buffer.
pub const CHEAT_CODE_BUFFER_LEN: usize = 16;

/// Instant cash bonus granted by the Max Cash cheat action.
pub const CHEAT_MAX_CASH_GRANT: u32 = 250_000;

/// Simulation time scales indexed by `slow_mo_index` (`0 = 1.0x`, `1 = 0.5x`, `2 = 0.25x`).
pub const CHEAT_SLOW_MO_SCALES: [f32; 3] = [1.0, 0.5, 0.25];

/// Gravity multiplier applied when Low Gravity mode is active.
pub const CHEAT_LOW_GRAVITY_SCALE: f32 = 0.38;

/// Vertical jump velocity multiplier applied when Super Jump is active.
pub const CHEAT_SUPER_JUMP_MULTIPLIER: f32 = 2.4;

/// On-foot sprint velocity multiplier applied when Super Run is active.
pub const CHEAT_SUPER_RUN_MULTIPLIER: f32 = 2.1;

/// Default Photo Mode vertical field of view in degrees.
pub const PHOTO_DEFAULT_FOV_DEG: f32 = 55.0;

/// Minimum Photo Mode vertical field of view in degrees.
pub const PHOTO_MIN_FOV_DEG: f32 = 20.0;

/// Maximum Photo Mode vertical field of view in degrees.
pub const PHOTO_MAX_FOV_DEG: f32 = 110.0;

/// Maximum absolute Photo Mode pitch angle in radians.
pub const PHOTO_MAX_PITCH_RAD: f32 = 1.48;

/// Maximum absolute Photo Mode roll angle in radians (`45 deg`).
pub const PHOTO_MAX_ROLL_RAD: f32 = PI * 0.25;

/// Base Photo Mode free-camera translation speed in meters per second.
pub const PHOTO_MOVE_SPEED: f32 = 24.0;

/// Minimum allowed Photo Mode camera altitude in meters.
pub const PHOTO_MIN_ALTITUDE: f32 = 0.4;

/// Maximum allowed Photo Mode camera altitude in meters.
pub const PHOTO_MAX_ALTITUDE: f32 = 420.0;

/// Tab display name: Player cheats.
pub const CHEAT_TAB_PLAYER: &str = "Player";

/// Tab display name: Vehicle cheats.
pub const CHEAT_TAB_VEHICLES: &str = "Vehicles";

/// Tab display name: Weapon and cash cheats.
pub const CHEAT_TAB_WEAPONS: &str = "Weapons";

/// Tab display name: World weather and time cheats.
pub const CHEAT_TAB_WORLD: &str = "World";

/// Tab display name: Police Wanted cheats.
pub const CHEAT_TAB_WANTED: &str = "Wanted";

/// Tab display name: Instant Teleportation.
pub const CHEAT_TAB_TELEPORT: &str = "Teleport";

/// Tab display name: Free-Cam Photo Mode.
pub const CHEAT_TAB_PHOTO: &str = "Photo Mode";

/// Photo filter display name: Natural.
pub const PHOTO_FILTER_NATURAL: &str = "Natural";

/// Photo filter display name: Twilight Blue.
pub const PHOTO_FILTER_VICE_NEON: &str = "Twilight Blue";

/// Photo filter display name: Golden Hour.
pub const PHOTO_FILTER_GOLDEN_CINEMA: &str = "Golden Hour";

/// Photo filter display name: Monochrome Noir.
pub const PHOTO_FILTER_NOIR: &str = "Monochrome Noir";

/// Photo filter display name: Editorial Film.
pub const PHOTO_FILTER_VAPORWAVE: &str = "Editorial Film";

/// Complete table of 27 classic real-time GTA cheat codes `(code, action, toast_label)`.
pub const CLASSIC_CHEAT_CODES: [(&str, CheatAction, &str); 27] = [
    (
        "HESOYAM",
        CheatAction::FullHealArmor,
        "HESOYAM: Full Health & Armor",
    ),
    (
        "BAGUVIX",
        CheatAction::ToggleGodMode,
        "BAGUVIX: God Mode Toggled",
    ),
    (
        "AEZAKMI",
        CheatAction::ToggleNeverWanted,
        "AEZAKMI: Never Wanted Toggled",
    ),
    (
        "FULLCLIP",
        CheatAction::ToggleNoReload,
        "FULLCLIP: Infinite Ammo Toggled",
    ),
    (
        "UZUMYMW",
        CheatAction::GiveAllWeapons,
        "UZUMYMW: All Weapons Granted",
    ),
    ("RICHMAN", CheatAction::MaxCash, "RICHMAN: +$250,000 Cash"),
    (
        "ROCKETMAN",
        CheatAction::ToggleSuperJump,
        "ROCKETMAN: Super Jump Toggled",
    ),
    (
        "TURBO",
        CheatAction::ToggleSuperRun,
        "TURBO: Super Run Toggled",
    ),
    (
        "MOONMAN",
        CheatAction::ToggleLowGravity,
        "MOONMAN: Low Gravity Toggled",
    ),
    ("BULLET", CheatAction::CycleSlowMo, "BULLET: Slow-Mo Cycled"),
    (
        "CLEARSTARS",
        CheatAction::SetWantedStars(0),
        "CLEARSTARS: Wanted Cleared",
    ),
    (
        "MAXSTARS",
        CheatAction::SetWantedStars(5),
        "MAXSTARS: 5-Star Heat Activated",
    ),
    (
        "FIXCAR",
        CheatAction::RepairAndBoostVehicle,
        "FIXCAR: Vehicle Repaired & Boosted",
    ),
    (
        "IRONCAR",
        CheatAction::ToggleVehicleIndestructible,
        "IRONCAR: Indestructible Car Toggled",
    ),
    (
        "LAMBO",
        CheatAction::SpawnVehicle(VehicleKind::Lambo),
        "LAMBO: Supercar Spawned",
    ),
    (
        "MUSTANG",
        CheatAction::SpawnVehicle(VehicleKind::Mustang),
        "MUSTANG: Muscle Car Spawned",
    ),
    (
        "POLICE",
        CheatAction::SpawnVehicle(VehicleKind::Police),
        "POLICE: Cruiser Spawned",
    ),
    (
        "HELI",
        CheatAction::SpawnVehicle(VehicleKind::Helicopter),
        "HELI: Helicopter Spawned",
    ),
    (
        "BOAT",
        CheatAction::SpawnVehicle(VehicleKind::Speedboat),
        "BOAT: Speedboat Spawned",
    ),
    (
        "BIKE",
        CheatAction::SpawnVehicle(VehicleKind::Bike),
        "BIKE: Sport Bike Spawned",
    ),
    (
        "TRUCK",
        CheatAction::SpawnVehicle(VehicleKind::Truck),
        "TRUCK: Heavy Truck Spawned",
    ),
    (
        "SUNNY",
        CheatAction::SetWeather(WeatherKind::Clear),
        "SUNNY: Crisp Afternoon Skies",
    ),
    (
        "STORM",
        CheatAction::SetWeather(WeatherKind::Thunderstorm),
        "STORM: Atlantic Thunderstorm",
    ),
    (
        "NIGHT",
        CheatAction::SetTimeHour(22.5),
        "NIGHT: Manhattan Night Set",
    ),
    (
        "NOON",
        CheatAction::SetTimeHour(12.5),
        "NOON: High Noon Set",
    ),
    (
        "FREEZETIME",
        CheatAction::ToggleFreezeTime,
        "FREEZETIME: Clock Freeze Toggled",
    ),
    (
        "PHOTO",
        CheatAction::TogglePhotoMode,
        "PHOTO: Free-Cam Photo Mode Toggled",
    ),
];

/// Ordered display labels for the 12 iconic Manhattan fast-travel landmarks (`TeleportLandmark(0..12)`).
pub const CHEAT_LANDMARK_NAMES: [&str; 12] = [
    "Midtown Fountain Plaza",
    "FDR Elevated Overpass",
    "Brooklyn Bridge Portal",
    "Hudson Waterfront Pier",
    "Harbor Point Lighthouse",
    "Governors Island Plaza",
    "Red Hook Container Docks",
    "Upper West Townhouses",
    "Central Park Belvedere",
    "LaGuardia Terminal",
    "FDR River Vista",
    "Fort Hamilton Base",
];

/// Trainer label: Toggle God Mode.
pub(crate) const ITEM_GOD_MODE: &str = "God Mode (Invincible)";

/// Trainer label: Full Health and Armor.
pub(crate) const ITEM_FULL_HEAL_ARMOR: &str = "Full Health & Body Armor";

/// Trainer label: Super Jump.
pub(crate) const ITEM_SUPER_JUMP: &str = "Super Jump (2.4x)";

/// Trainer label: Super Run.
pub(crate) const ITEM_SUPER_RUN: &str = "Super Run (2.1x)";

/// Trainer label: Low Gravity.
pub(crate) const ITEM_LOW_GRAVITY: &str = "Moon Low Gravity";

/// Trainer label: Slow-Motion Cycle.
pub(crate) const ITEM_SLOW_MO: &str = "Cycle Slow-Motion (1x / 0.5x / 0.25x)";

/// Trainer label: Reset All Cheats.
pub(crate) const ITEM_RESET_ALL: &str = "Reset All Active Cheats";

/// Trainer label: Spawn Supercar.
pub(crate) const ITEM_SPAWN_LAMBO: &str = "Spawn Supercar (Lambo)";

/// Trainer label: Spawn Muscle Car.
pub(crate) const ITEM_SPAWN_MUSTANG: &str = "Spawn Muscle Car (Mustang)";

/// Trainer label: Spawn Police Cruiser.
pub(crate) const ITEM_SPAWN_POLICE: &str = "Spawn NYPD Interceptor";

/// Trainer label: Spawn Sport Bike.
pub(crate) const ITEM_SPAWN_BIKE: &str = "Spawn Urban Moto";

/// Trainer label: Spawn Heavy Truck.
pub(crate) const ITEM_SPAWN_TRUCK: &str = "Spawn Freight Hauler";

/// Trainer label: Spawn Attack Helicopter.
pub(crate) const ITEM_SPAWN_HELI: &str = "Spawn Air Chopper";

/// Trainer label: Spawn Speedboat.
pub(crate) const ITEM_SPAWN_BOAT: &str = "Spawn Hudson Speedboat";

/// Trainer label: Spawn Sedan.
pub(crate) const ITEM_SPAWN_SEDAN: &str = "Spawn NYC Medallion Cab";

/// Trainer label: Spawn Coupe.
pub(crate) const ITEM_SPAWN_COUPE: &str = "Spawn Midtown Coupe";

/// Trainer label: Spawn SUV.
pub(crate) const ITEM_SPAWN_SUV: &str = "Spawn Executive SUV";

/// Trainer label: Repair and Boost Vehicle.
pub(crate) const ITEM_REPAIR_BOOST: &str = "Repair & Nitro Boost Vehicle";

/// Trainer label: Indestructible Vehicle.
pub(crate) const ITEM_VEHICLE_INDESTRUCTIBLE: &str = "Indestructible Vehicle";

/// Trainer label: Give All Weapons.
pub(crate) const ITEM_GIVE_ALL_WEAPONS: &str = "Give All 12 Weapons & Full Ammo";

/// Trainer label: Infinite Ammo / No Reload.
pub(crate) const ITEM_NO_RELOAD: &str = "Infinite Ammo / No Reload";

/// Trainer label: Grant Max Cash.
pub(crate) const ITEM_MAX_CASH: &str = "Grant +$250,000 Cash";

/// Trainer label: Weather Clear.
pub(crate) const ITEM_WEATHER_CLEAR: &str = "Weather: Crisp Afternoon";

/// Trainer label: Weather Cloudy.
pub(crate) const ITEM_WEATHER_CLOUDY: &str = "Weather: Overcast Sky";

/// Trainer label: Weather Sunset Haze.
pub(crate) const ITEM_WEATHER_HAZE: &str = "Weather: Golden Hour";

/// Trainer label: Weather Rain.
pub(crate) const ITEM_WEATHER_RAIN: &str = "Weather: City Rain";

/// Trainer label: Weather Thunderstorm.
pub(crate) const ITEM_WEATHER_STORM: &str = "Weather: Thunderstorm";

/// Trainer label: Weather Fog.
pub(crate) const ITEM_WEATHER_FOG: &str = "Weather: Harbor Fog";

/// Trainer label: Time Sunrise.
pub(crate) const ITEM_TIME_SUNRISE: &str = "Time: Dawn (06:30)";

/// Trainer label: Time Noon.
pub(crate) const ITEM_TIME_NOON: &str = "Time: Midday (12:30)";

/// Trainer label: Time Golden Hour.
pub(crate) const ITEM_TIME_GOLDEN: &str = "Time: Golden Hour (18:00)";

/// Trainer label: Time Midnight.
pub(crate) const ITEM_TIME_NIGHT: &str = "Time: Manhattan Night (22:30)";

/// Trainer label: Freeze Time of Day.
pub(crate) const ITEM_FREEZE_TIME: &str = "Freeze Time of Day";

/// Trainer label: Clear Wanted.
pub(crate) const ITEM_WANTED_CLEAR: &str = "Clear Wanted Level (0 Stars)";

/// Trainer label: Set Wanted 1 Star.
pub(crate) const ITEM_WANTED_ONE: &str = "Set Wanted: 1 Star";

/// Trainer label: Set Wanted 3 Stars.
pub(crate) const ITEM_WANTED_THREE: &str = "Set Wanted: 3 Stars";

/// Trainer label: Set Wanted 5 Stars.
pub(crate) const ITEM_WANTED_FIVE: &str = "Set Wanted: 5 Stars (SWAT)";

/// Trainer label: Never Wanted.
pub(crate) const ITEM_NEVER_WANTED: &str = "Never Wanted (No Police Heat)";

/// Trainer label: Teleport to Custom Waypoint.
pub(crate) const ITEM_TELEPORT_WAYPOINT: &str = "Teleport to Map Waypoint";

/// Trainer label: Toggle Photo Mode.
pub(crate) const ITEM_PHOTO_TOGGLE: &str = "Toggle Free-Cam Photo Mode";

/// Trainer label: Cycle Photo Filter.
pub(crate) const ITEM_PHOTO_FILTER: &str = "Cycle Photo Color Filter";

/// Trainer label: Toggle Photo HUD.
pub(crate) const ITEM_PHOTO_HUD: &str = "Hide HUD in Photo Mode";

/// Trainer label: Reset Photo Camera.
pub(crate) const ITEM_PHOTO_RESET: &str = "Reset Free-Cam Roll & FOV";

/// Activation toast: God Mode enabled.
pub(crate) const STATUS_GOD_MODE_ON: &str = "God Mode: ON";

/// Activation toast: God Mode disabled.
pub(crate) const STATUS_GOD_MODE_OFF: &str = "God Mode: OFF";

/// Activation toast: No Reload enabled.
pub(crate) const STATUS_NO_RELOAD_ON: &str = "Infinite Ammo / No Reload: ON";

/// Activation toast: No Reload disabled.
pub(crate) const STATUS_NO_RELOAD_OFF: &str = "Infinite Ammo / No Reload: OFF";

/// Activation toast: Super Jump enabled.
pub(crate) const STATUS_SUPER_JUMP_ON: &str = "Super Jump: ON";

/// Activation toast: Super Jump disabled.
pub(crate) const STATUS_SUPER_JUMP_OFF: &str = "Super Jump: OFF";

/// Activation toast: Super Run enabled.
pub(crate) const STATUS_SUPER_RUN_ON: &str = "Super Run: ON";

/// Activation toast: Super Run disabled.
pub(crate) const STATUS_SUPER_RUN_OFF: &str = "Super Run: OFF";

/// Activation toast: Low Gravity enabled.
pub(crate) const STATUS_LOW_GRAVITY_ON: &str = "Low Gravity: ON";

/// Activation toast: Low Gravity disabled.
pub(crate) const STATUS_LOW_GRAVITY_OFF: &str = "Low Gravity: OFF";

/// Activation toast: Slow-Mo 1.0x normal speed.
pub(crate) const STATUS_SLOW_MO_NORMAL: &str = "Slow-Mo: 1.0x (Normal)";

/// Activation toast: Slow-Mo 0.5x half speed.
pub(crate) const STATUS_SLOW_MO_HALF: &str = "Slow-Mo: 0.5x (Bullet Time)";

/// Activation toast: Slow-Mo 0.25x quarter speed.
pub(crate) const STATUS_SLOW_MO_QUARTER: &str = "Slow-Mo: 0.25x (Ultra Slow)";

/// Activation toast: Freeze Time enabled.
pub(crate) const STATUS_FREEZE_TIME_ON: &str = "Time Freeze: ON";

/// Activation toast: Freeze Time disabled.
pub(crate) const STATUS_FREEZE_TIME_OFF: &str = "Time Freeze: OFF";

/// Activation toast: Indestructible Vehicle enabled.
pub(crate) const STATUS_VEHICLE_IRON_ON: &str = "Indestructible Vehicle: ON";

/// Activation toast: Indestructible Vehicle disabled.
pub(crate) const STATUS_VEHICLE_IRON_OFF: &str = "Indestructible Vehicle: OFF";

/// Activation toast: Never Wanted enabled.
pub(crate) const STATUS_NEVER_WANTED_ON: &str = "Never Wanted: ON";

/// Activation toast: Never Wanted disabled.
pub(crate) const STATUS_NEVER_WANTED_OFF: &str = "Never Wanted: OFF";

/// Activation toast: Photo Mode enabled.
pub(crate) const STATUS_PHOTO_ON: &str = "Photo Mode: ON";

/// Activation toast: Photo Mode disabled.
pub(crate) const STATUS_PHOTO_OFF: &str = "Photo Mode: OFF";

/// Activation toast: Photo HUD hidden.
pub(crate) const STATUS_PHOTO_HUD_HIDDEN: &str = "Photo HUD: Hidden";

/// Activation toast: Photo HUD visible.
pub(crate) const STATUS_PHOTO_HUD_VISIBLE: &str = "Photo HUD: Visible";

/// Activation toast: Photo camera reset.
pub(crate) const STATUS_PHOTO_RESET: &str = "Photo Camera Reset";

/// Activation toast: All cheats reset.
pub(crate) const STATUS_RESET_ALL: &str = "All Cheats Reset";
