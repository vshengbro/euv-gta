/// Near clip plane distance in meters.
pub const RENDER_NEAR_PLANE: f32 = 0.25;

/// Far clip plane distance in meters covering the entire Vice Coast skyline.
pub const RENDER_FAR_PLANE: f32 = 1200.0;

/// Maximum GPU local dynamic point lights packed per frame.
pub const MAX_GPU_LOCAL_LIGHTS: usize = 32;

/// Maximum draw distance for instanced city props (palms, lamps, ramps).
pub const PROP_CULL_DIST: f32 = 300.0;

/// Maximum draw distance for city skyscrapers and buildings (matched to haze fog).
pub(crate) const BLDG_CULL_DIST: f32 = 950.0;

/// Maximum draw distance for destructible street props.
pub(crate) const STREET_PROP_CULL_DIST: f32 = 160.0;

/// Maximum draw distance for full vehicle chassis + 4 spinning alloy wheels.
pub(crate) const VEHICLE_WHEEL_LOD_DIST: f32 = 115.0;

/// Maximum draw distance for vehicles (chassis-only beyond wheel LOD).
pub(crate) const VEHICLE_CULL_DIST: f32 = 460.0;

/// Maximum draw distance for full 9-part articulated FK character rigs (no legless floating torso LOD).
pub(crate) const NPC_FULL_RIG_LOD_DIST: f32 = 120.0;

/// Maximum draw distance for NPCs (matched to full rig so distant characters never lose legs).
pub(crate) const NPC_CULL_DIST: f32 = 120.0;

/// Squared camera travel distance threshold triggering a local light cache refresh.
pub(crate) const LIGHT_REFRESH_DIST_SQ: f32 = 2.5 * 2.5;

/// Frame interval between periodic local light cache refreshes.
pub(crate) const LIGHT_REFRESH_INTERVAL: u8 = 8;

/// Maximum display scale factor applied to mobile phone 3D render targets.
pub(crate) const MOBILE_MAX_RENDER_SCALE: f32 = 1.0;

/// Maximum total pixel budget (960x540) for mobile phone 3D render targets.
pub(crate) const MOBILE_MAX_RENDER_PIXELS: f32 = 960.0 * 540.0;

/// Mobile local dynamic light budget (4x lighter per-pixel fragment loop than desktop).
pub(crate) const MOBILE_MAX_LOCAL_LIGHTS: usize = 8;

/// Mobile draw distance for instanced city props (palms, lamps, ramps).
pub(crate) const MOBILE_PROP_CULL_DIST: f32 = 120.0;

/// Mobile draw distance for city skyscrapers and buildings.
pub(crate) const MOBILE_BLDG_CULL_DIST: f32 = 480.0;

/// Mobile draw distance for destructible street props.
pub(crate) const MOBILE_STREET_PROP_CULL_DIST: f32 = 65.0;

/// Mobile draw distance for vehicle spinning alloy wheels.
pub(crate) const MOBILE_VEHICLE_WHEEL_LOD_DIST: f32 = 48.0;

/// Mobile draw distance for vehicles.
pub(crate) const MOBILE_VEHICLE_CULL_DIST: f32 = 200.0;

/// Mobile draw distance for full articulated NPC rigs.
pub(crate) const MOBILE_NPC_CULL_DIST: f32 = 60.0;

/// Maximum display scale factor applied to WebAssembly 3D render targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_SCALE: f32 = 1.5;

/// Maximum total pixel budget (2560x1600) for WebAssembly 3D render targets.
#[cfg(target_arch = "wasm32")]
pub(crate) const WASM_MAX_RENDER_PIXELS: f32 = 2560.0 * 1600.0;

/// Maximum display scale factor applied to native desktop 3D render targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const NATIVE_MAX_RENDER_SCALE: f32 = 2.0;

pub(crate) const RENDER_ENTITY_MAT_NAME: &str = "gta_dynamic_entity";
