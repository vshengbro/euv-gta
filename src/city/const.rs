use super::*;

/// Half-extent of the playable Manhattan metropolis in meters (`3072m x 3072m`).
pub const CITY_HALF_EXTENT: f32 = 1536.0;

/// Spatial render chunk grid dimension along each horizontal axis (`16 x 16 = 256` chunks).
pub const CITY_CHUNK_DIM: usize = 16;

/// Width and depth of each spatial render chunk in meters (`192m x 192m`).
pub const CITY_CHUNK_SIZE: f32 = (CITY_HALF_EXTENT * 2.0) / CITY_CHUNK_DIM as f32;

/// Full intersection traffic signal cycle duration in seconds (`7s NS + 1s yellow + 7s EW + 1s yellow`).
pub const TRAFFIC_SIGNAL_CYCLE_SECS: f32 = 16.0;

/// Active green phase duration per axis inside the traffic signal cycle in seconds.
pub const TRAFFIC_SIGNAL_GREEN_SECS: f32 = 7.0;

/// Grid spacing between major urban avenues in meters.
pub const BLOCK_PITCH: f32 = 96.0;

/// Total width of each four-lane urban avenue in meters.
pub const ROAD_WIDTH: f32 = 18.0;

/// Half-width of each urban avenue.
pub const ROAD_HALF_WIDTH: f32 = ROAD_WIDTH * 0.5;

/// Sidewalk curb height above the asphalt road surface.
pub const SIDEWALK_HEIGHT: f32 = 0.18;

/// X coordinate where the Hudson Waterfront esplanade transitions into cobblestone seawall shoreline.
pub const BEACH_START_X: f32 = 720.0;

/// X coordinate where the deep slate-blue Hudson River begins.
pub const OCEAN_START_X: f32 = 840.0;

/// River water surface elevation in meters.
pub const WATER_LEVEL_Y: f32 = -0.35;

/// Player starting spawn coordinate in the heart of Midtown Core.
pub const PLAYER_SPAWN_POS: [f32; 3] = [0.0, 0.25, 22.0];

/// District display name: Midtown Core financial and skyscraper canyon.
pub const DISTRICT_DOWNTOWN: &str = "Midtown Core";

/// District display name: Hudson Waterfront granite esplanade and piers.
pub const DISTRICT_VICE_BEACH: &str = "Hudson Waterfront";

/// District display name: SoHo Cast-Iron historic loft and brownstone district.
pub const DISTRICT_NEON_STRIP: &str = "SoHo Cast-Iron";

/// District display name: Red Hook Harbor industrial container port.
pub const DISTRICT_HARBOR_DOCKS: &str = "Red Hook Harbor";

/// District display name: Upper West Side brownstone and townhouse district.
pub const DISTRICT_PALM_HILLS: &str = "Upper West Side";

/// District display name: LaGuardia Airfield terminal and runways.
pub const DISTRICT_SUNSET_AIRPORT: &str = "LaGuardia Airfield";

/// District display name: FDR Drive riverfront expressway and elevated overpass.
pub const DISTRICT_COASTAL_HIGHWAY: &str = "FDR Drive";

/// District display name: Fort Hamilton Base tactical outpost.
pub const DISTRICT_MILITARY_BASE: &str = "Fort Hamilton Base";

/// District display name: Governors Island park and plaza connected via suspension bridge.
pub const DISTRICT_STARFISH_ISLAND: &str = "Governors Island";

/// District display name: Central Park North belvedere and parkland overlook.
pub const DISTRICT_VINEWOOD_HILLS: &str = "Central Park North";

/// Service label: Vehicle repair and respray garage.
pub const SERVICE_PAY_N_SPRAY: &str = "Auto Repair Garage [E]";

/// Service label: Tactical armory weapon and armor supply.
pub const SERVICE_AMMU_NATION: &str = "Tactical Armory [E]";

/// Service label: Midtown Manhattan Helipad.
pub const SERVICE_HELIPAD: &str = "Manhattan Helipad";

/// Service label: Urban safehouse.
pub const SERVICE_SAFEHOUSE: &str = "Safehouse [E]";

/// Service label: Mission start marker.
pub const SERVICE_MISSION: &str = "Mission Start [M]";

/// Landmark display name: Midtown Fountain Plaza.
pub const LANDMARK_DOWNTOWN_FOUNTAIN: &str = "Midtown Fountain Plaza";

/// Landmark display name: FDR Elevated Overpass.
pub const LANDMARK_HIGHWAY_OVERPASS: &str = "FDR Elevated Overpass";

/// Landmark display name: Brooklyn Bridge Gothic Granite Portal.
pub const LANDMARK_NEON_ARCHWAY: &str = "Brooklyn Bridge Portal";

/// Landmark display name: Hudson Waterfront Timber Pier.
pub const LANDMARK_BEACH_PIER: &str = "Hudson Waterfront Pier";

/// Landmark display name: Harbor Point Stone Lighthouse.
pub const LANDMARK_OCEAN_LIGHTHOUSE: &str = "Harbor Point Lighthouse";

/// Landmark display name: Governors Island Plaza.
pub const LANDMARK_STARFISH_VILLA: &str = "Governors Island Plaza";

/// Landmark display name: Red Hook Container Docks.
pub const LANDMARK_HARBOR_GANTRY: &str = "Red Hook Container Docks";

/// Landmark display name: Upper West Townhouses.
pub const LANDMARK_PALM_ESTATES: &str = "Upper West Townhouses";

/// Landmark display name: Central Park Belvedere Pavilion.
pub const LANDMARK_VINEWOOD_SIGN: &str = "Central Park Belvedere";

/// Landmark display name: LaGuardia Terminal.
pub const LANDMARK_AIRPORT_TERMINAL: &str = "LaGuardia Terminal";

/// Landmark display name: FDR Riverfront Vista.
pub const LANDMARK_COASTAL_VISTA: &str = "FDR Riverfront Vista";

/// Landmark display name: Fort Hamilton Base.
pub const LANDMARK_FORT_VICE: &str = "Fort Hamilton Base";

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

/// Twelve iconic named Manhattan landmarks spanning all ten open-world districts.
pub const ALL_LANDMARKS: [Landmark; 12] = [
    Landmark {
        name: LANDMARK_DOWNTOWN_FOUNTAIN,
        district: District::Downtown,
        pos: [64.0, 0.45, 44.0],
    },
    Landmark {
        name: LANDMARK_HIGHWAY_OVERPASS,
        district: District::CoastalHighway,
        pos: [120.0, 6.25, -768.0],
    },
    Landmark {
        name: LANDMARK_NEON_ARCHWAY,
        district: District::NeonStrip,
        pos: [384.0, 0.25, 0.0],
    },
    Landmark {
        name: LANDMARK_BEACH_PIER,
        district: District::ViceBeach,
        pos: [712.0, 0.35, 240.0],
    },
    Landmark {
        name: LANDMARK_OCEAN_LIGHTHOUSE,
        district: District::ViceBeach,
        pos: [940.0, 0.45, 240.0],
    },
    Landmark {
        name: LANDMARK_STARFISH_VILLA,
        district: District::StarfishIsland,
        pos: [1180.0, 0.36, 0.0],
    },
    Landmark {
        name: LANDMARK_HARBOR_GANTRY,
        district: District::HarborDocks,
        pos: [480.0, 0.25, 576.0],
    },
    Landmark {
        name: LANDMARK_PALM_ESTATES,
        district: District::PalmHills,
        pos: [-384.0, 0.25, -480.0],
    },
    Landmark {
        name: LANDMARK_VINEWOOD_SIGN,
        district: District::VinewoodHills,
        pos: [-192.0, 0.25, -960.0],
    },
    Landmark {
        name: LANDMARK_AIRPORT_TERMINAL,
        district: District::SunsetAirport,
        pos: [-520.0, 0.25, 560.0],
    },
    Landmark {
        name: LANDMARK_COASTAL_VISTA,
        district: District::CoastalHighway,
        pos: [480.0, 0.25, -768.0],
    },
    Landmark {
        name: LANDMARK_FORT_VICE,
        district: District::MilitaryBase,
        pos: [-1040.0, 0.25, -192.0],
    },
];

/// Spatial collision grid dimension along each horizontal axis (`48 x 48` cells).
pub(crate) const COLLIDER_GRID_DIM: usize = 48;

/// Width of each spatial collision grid cell in meters.
pub(crate) const COLLIDER_CELL_SIZE: f32 = (CITY_HALF_EXTENT * 2.0) / COLLIDER_GRID_DIM as f32;
pub(crate) const RAMP_NAME_BOARDWALK: &str = "Hudson Pier Leap";
pub(crate) const RAMP_NAME_DOWNTOWN: &str = "Midtown Skyline Launch";
pub(crate) const RAMP_NAME_HARBOR: &str = "Red Hook Container Jump";
pub(crate) const RAMP_NAME_AIRPORT: &str = "LaGuardia Runway Ramp";
pub(crate) const RAMP_NAME_NEON: &str = "SoHo Avenue Vault";
pub(crate) const RAMP_NAME_PALMS: &str = "Upper West Boost";
pub(crate) const RAMP_NAME_HIGHWAY: &str = "FDR Overpass Leap";
pub(crate) const RAMP_NAME_MILITARY: &str = "Fort Hamilton Vault";
pub(crate) const RAMP_NAME_ISLAND: &str = "Governors Bridge Jump";
pub(crate) const RAMP_NAME_VINEWOOD: &str = "Belvedere Ridge Launch";
pub(crate) const RAMP_LENGTH: f32 = 14.0;
pub(crate) const RAMP_HALF_WIDTH: f32 = 3.6;
pub(crate) const RAMP_HEIGHT: f32 = 4.0;
pub(crate) const OVERPASS_Z: f32 = -768.0;
pub(crate) const OVERPASS_DECK_Y: f32 = 6.2;
pub(crate) const OVERPASS_X_MIN: f32 = -120.0;
pub(crate) const OVERPASS_X_MAX: f32 = 360.0;
pub(crate) const OVERPASS_RAMP_LEN: f32 = 60.0;
pub(crate) const OVERPASS_HALF_WIDTH: f32 = 10.0;
pub(crate) const PIER_Z_COORDS: [f32; 4] = [-540.0, -240.0, 240.0, 580.0];
