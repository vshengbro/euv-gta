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
