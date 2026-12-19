use super::*;

/// Single 3D world-space visual effect particle.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct Particle {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) age: f32,
    #[get(type(copy))]
    pub(crate) lifetime: f32,
    #[get(type(copy))]
    pub(crate) size: f32,
    #[get(type(copy))]
    pub(crate) color: [f32; 3],
    #[get(type(copy))]
    pub(crate) kind: ParticleKind,
}

/// Manages 3D particles, dynamic explosion light flashes, and screen damage vignettes.
#[derive(Clone, CustomDebug, Data, Default)]
pub struct VfxSystem {
    pub(crate) particles: Vec<Particle>,
    #[get(type(copy))]
    pub(crate) explosion_flash: f32,
    #[get(type(copy))]
    pub(crate) explosion_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) damage_flash: f32,
    #[get(type(copy))]
    pub(crate) seed: u32,
}
