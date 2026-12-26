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

/// Minimum vertical field of view in degrees.
pub(crate) const RENDER_MIN_FOV_DEG: f32 = 45.0;

/// Maximum uncompensated landscape vertical field of view in degrees.
pub(crate) const RENDER_MAX_LANDSCAPE_FOV_DEG: f32 = 110.0;

/// Maximum Hor+ compensated portrait vertical field of view in degrees.
pub(crate) const RENDER_MAX_PORTRAIT_FOV_DEG: f32 = 112.0;

/// Maximum logical-to-physical render scale factor across desktop and high-DPR mobile WebGL2 targets.
pub(crate) const WEB_MAX_RENDER_SCALE: f32 = 2.0;

/// Maximum total pixel budget (2560x1600) capping WebGL2 3D render targets against GPU memory exhaustion.
pub(crate) const WEB_MAX_RENDER_PIXELS: f32 = 2560.0 * 1600.0;

/// Logical viewport area threshold below which 3x high-DPR displays receive a sharper render-scale boost.
pub(crate) const COMPACT_HIDPI_AREA_THRESHOLD: f32 = 450_000.0;

/// High-DPR scale multiplier applied on compact 3x mobile displays while staying well within pixel budgets.
pub(crate) const COMPACT_HIDPI_SCALE_BOOST: f32 = 1.334;

/// Maximum mipmap texture records streamed per WebAssembly frame to avoid single-frame GPU upload spikes.
pub(crate) const WASM_MIP_UPLOADS_PER_FRAME: usize = 60;

/// Frame index after which WebAssembly performs a one-time safe texture replay once async shader compilation finishes.
pub(crate) const WASM_MIP_REPLAY_START_FRAME: u32 = 30;

/// Default dynamic entity material name.
pub(crate) const RENDER_ENTITY_MAT_NAME: &str = "gta_dynamic_entity";
