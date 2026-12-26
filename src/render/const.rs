/// Near clip plane distance in meters.
pub const RENDER_NEAR_PLANE: f32 = 0.25;

/// Far clip plane distance in meters covering the entire Manhattan skyline.
pub const RENDER_FAR_PLANE: f32 = 1200.0;

/// Maximum GPU local dynamic point lights packed per frame.
pub const MAX_GPU_LOCAL_LIGHTS: usize = 32;

/// Maximum draw distance for instanced city props (street trees, lamps, ramps).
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

/// Crisp cool-white LED vehicle headlamp linear RGB (`#DCE3EA`).
pub(crate) const HEADLIGHT_LED_RGB: [f32; 3] = [0.90, 0.95, 1.0];

/// Vehicle LED headlamp mesh emissive intensity.
pub(crate) const HEADLIGHT_LED_EMISSIVE: f32 = 2.8;

/// Nighttime vehicle LED headlight spot light intensity.
pub(crate) const HEADLIGHT_SPOT_INTENSITY: f32 = 48.0;

/// Nighttime vehicle LED headlight spot light range in meters.
pub(crate) const HEADLIGHT_SPOT_RANGE: f32 = 38.0;

/// Deep-crimson automotive taillight linear RGB.
pub(crate) const TAILLIGHT_CRIMSON_RGB: [f32; 3] = [0.88, 0.12, 0.10];

/// Idle running taillight emissive intensity.
pub(crate) const TAILLIGHT_IDLE_EMISSIVE: f32 = 1.1;

/// Active braking taillight emissive intensity.
pub(crate) const TAILLIGHT_BRAKE_EMISSIVE: f32 = 3.2;

/// Realistic NYC traffic green bulb linear RGB.
pub(crate) const TRAFFIC_SIGNAL_GREEN_RGB: [f32; 3] = [0.18, 0.78, 0.38];

/// Realistic NYC traffic red bulb linear RGB.
pub(crate) const TRAFFIC_SIGNAL_RED_RGB: [f32; 3] = [0.92, 0.16, 0.14];

/// Traffic signal bulb emissive intensity.
pub(crate) const TRAFFIC_SIGNAL_EMISSIVE: f32 = 2.2;

/// Architectural warm-amber mission beacon linear RGB (`#FFD27A`).
pub(crate) const MISSION_BEACON_RGB: [f32; 3] = [1.0, 0.82, 0.48];

/// Architectural warm-amber mission beacon emissive intensity.
pub(crate) const MISSION_BEACON_EMISSIVE: f32 = 1.35;

/// Crisp architectural ivory waypoint beacon linear RGB.
pub(crate) const WAYPOINT_BEACON_RGB: [f32; 3] = [0.95, 0.94, 0.90];

/// Crisp ivory waypoint beacon emissive intensity.
pub(crate) const WAYPOINT_BEACON_EMISSIVE: f32 = 1.25;

/// Grounded warm-amber service zone ring linear RGB (`#FFD27A`).
pub(crate) const SERVICE_RING_RGB: [f32; 3] = [1.0, 0.82, 0.48];

/// Grounded service zone ring emissive intensity.
pub(crate) const SERVICE_RING_EMISSIVE: f32 = 1.1;

/// Subtle cool silver-gray rain streak linear RGB.
pub(crate) const RAIN_STREAK_RGB: [f32; 3] = [0.76, 0.80, 0.84];

/// Subtle rain streak emissive intensity.
pub(crate) const RAIN_STREAK_EMISSIVE: f32 = 0.12;

/// Warm 2700K tungsten Manhattan streetlamp point light linear RGB.
pub(crate) const STREETLAMP_TUNGSTEN_RGB: [f32; 3] = [1.0, 0.78, 0.44];

/// Warm incandescent projectile tracer linear RGB.
pub(crate) const TRACER_WARM_RGB: [f32; 3] = [1.0, 0.84, 0.46];

/// Warm incandescent projectile tracer emissive intensity.
pub(crate) const TRACER_WARM_EMISSIVE: f32 = 2.0;
