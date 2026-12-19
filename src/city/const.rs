use super::*;

/// Half-extent of the playable Vice Coast metropolis in meters (`3072m x 3072m`).
pub const CITY_HALF_EXTENT: f32 = 1536.0;

/// Grid spacing between major urban avenues in meters.
pub const BLOCK_PITCH: f32 = 96.0;

/// Total width of each four-lane urban avenue in meters.
pub const ROAD_WIDTH: f32 = 18.0;

/// Half-width of each urban avenue.
pub const ROAD_HALF_WIDTH: f32 = ROAD_WIDTH * 0.5;

/// Sidewalk curb height above the asphalt road surface.
pub const SIDEWALK_HEIGHT: f32 = 0.18;

/// X coordinate where the Vice Beach boardwalk transitions into sandy shoreline.
pub const BEACH_START_X: f32 = 720.0;

/// X coordinate where the turquoise Atlantic ocean begins.
pub const OCEAN_START_X: f32 = 840.0;

/// Ocean water surface elevation in meters.
pub const WATER_LEVEL_Y: f32 = -0.35;

/// Player starting spawn coordinate in the heart of Downtown / Neon Strip.
pub const PLAYER_SPAWN_POS: [f32; 3] = [0.0, 0.25, 22.0];

/// District display name: Downtown Financial Core.
pub const DISTRICT_DOWNTOWN: &str = "Downtown Financial";

/// District display name: Vice Beach & Boardwalk.
pub const DISTRICT_VICE_BEACH: &str = "Vice Beach";

/// District display name: Neon Strip Entertainment Mile.
pub const DISTRICT_NEON_STRIP: &str = "Neon Strip";

/// District display name: Harbor Docks & Container Port.
pub const DISTRICT_HARBOR_DOCKS: &str = "Harbor Port";

/// District display name: Palm Hills Estates.
pub const DISTRICT_PALM_HILLS: &str = "Palm Hills";

/// District display name: Vice International Airport.
pub const DISTRICT_SUNSET_AIRPORT: &str = "Vice Intl Airport";

/// District display name: Coastal Highway & Overlook.
pub const DISTRICT_COASTAL_HIGHWAY: &str = "Coastal Highway";

/// District display name: Fort Vice Military Airbase.
pub const DISTRICT_MILITARY_BASE: &str = "Fort Vice Airbase";

/// District display name: Starfish Resort Island (connected via ocean causeway bridge).
pub const DISTRICT_STARFISH_ISLAND: &str = "Starfish Island";

/// District display name: Vinewood Heights Overlook.
pub const DISTRICT_VINEWOOD_HILLS: &str = "Vinewood Heights";

/// Service label: Pay 'n' Spray vehicle respray & repair garage.
pub const SERVICE_PAY_N_SPRAY: &str = "Pay 'n' Spray [E]";

/// Service label: Ammu-Nation weapon & armor shop.
pub const SERVICE_AMMU_NATION: &str = "Ammu-Nation [E]";

/// Service label: Downtown Helipad.
pub const SERVICE_HELIPAD: &str = "Vice Helipad";

/// Service label: Oceanview Safehouse.
pub const SERVICE_SAFEHOUSE: &str = "Safehouse [E]";

/// Service label: Mission Beacon.
pub const SERVICE_MISSION: &str = "Mission Start [M]";

/// Ordered list of selectable starting districts for the game lobby and fast-travel menu.
pub const ALL_DISTRICTS: [District; 10] = [
    District::Downtown,
    District::NeonStrip,
    District::ViceBeach,
    District::StarfishIsland,
    District::HarborDocks,
    District::PalmHills,
    District::VinewoodHills,
    District::SunsetAirport,
    District::CoastalHighway,
    District::MilitaryBase,
];

/// Spatial collision grid dimension along each horizontal axis (`48 x 48` cells).
pub(crate) const COLLIDER_GRID_DIM: usize = 48;

/// Width of each spatial collision grid cell in meters.
pub(crate) const COLLIDER_CELL_SIZE: f32 = (CITY_HALF_EXTENT * 2.0) / COLLIDER_GRID_DIM as f32;

pub(crate) const RAMP_NAME_BOARDWALK: &str = "Boardwalk Leap";
pub(crate) const RAMP_NAME_DOWNTOWN: &str = "Skyline Launch";
pub(crate) const RAMP_NAME_HARBOR: &str = "Harbor Container Jump";
pub(crate) const RAMP_NAME_AIRPORT: &str = "Runway Mega Ramp";
pub(crate) const RAMP_NAME_NEON: &str = "Neon Strip Vault";
pub(crate) const RAMP_NAME_PALMS: &str = "Palm Hills Boost";
pub(crate) const RAMP_NAME_HIGHWAY: &str = "Coastal Overpass Leap";
pub(crate) const RAMP_NAME_MILITARY: &str = "Airbase Hangar Vault";
pub(crate) const RAMP_NAME_ISLAND: &str = "Starfish Causeway Jump";
pub(crate) const RAMP_NAME_VINEWOOD: &str = "Vinewood Ridge Launch";

pub(crate) const RAMP_LENGTH: f32 = 14.0;
pub(crate) const RAMP_HALF_WIDTH: f32 = 3.6;
pub(crate) const RAMP_HEIGHT: f32 = 4.0;
