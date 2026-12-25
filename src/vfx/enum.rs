/// Visual category for a 3D world-space VFX particle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ParticleKind {
    /// White-gray billowing tire drift smoke.
    TireSmoke,
    /// Electric cyan-blue nitrous exhaust flame.
    NitroFlame,
    /// Fiery orange-red explosion fireball.
    ExplosionFire,
    /// Bright golden muzzle or collision spark.
    Spark,
    /// Cool white-cyan pressurized fire hydrant water spray.
    WaterSpray,
}
