use super::*;

/// Physically based atmospheric sky, sun/moon lighting, fog, exposure, wetness, and SH9 IBL parameters.
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct AtmosphereParams {
    #[get(type(copy))]
    pub(crate) sun_dir: [f32; 3],
    #[get(type(copy))]
    pub(crate) sun_color: [f32; 3],
    #[get(type(copy))]
    pub(crate) sky_horizon: [f32; 3],
    #[get(type(copy))]
    pub(crate) sky_zenith: [f32; 3],
    #[get(type(copy))]
    pub(crate) ambient_strength: f32,
    #[get(type(copy))]
    pub(crate) exposure: f32,
    #[get(type(copy))]
    pub(crate) fog_density: f32,
    #[get(type(copy))]
    pub(crate) wetness: f32,
    #[get(type(copy))]
    pub(crate) lightning_flash: f32,
    #[get(type(copy))]
    pub(crate) shader_tod: f32,
    #[get(type(copy))]
    pub(crate) ibl_sh: [[f32; 4]; 9],
}
