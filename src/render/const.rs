/// Near clip plane distance in meters.
pub const RENDER_NEAR_PLANE: f32 = 0.25;

/// Far clip plane distance in meters covering the entire Vice Coast skyline.
pub const RENDER_FAR_PLANE: f32 = 1200.0;

/// Maximum GPU local dynamic point lights packed per frame.
pub const MAX_GPU_LOCAL_LIGHTS: usize = 32;

/// Maximum draw distance for instanced city props (palms, lamps, ramps).
pub const PROP_CULL_DIST: f32 = 340.0;

pub(crate) const RENDER_ENTITY_MAT_NAME: &str = "gta_dynamic_entity";
