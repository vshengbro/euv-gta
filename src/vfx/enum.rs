/// Visual category for a 3D world-space VFX particle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ParticleKind {
    /// Neutral light-gray billowing tire drift smoke.
    TireSmoke,
    /// Incandescent warm-amber exhaust afterburner flame.
    NitroFlame,
    /// Photographic amber-orange explosion fireball.
    ExplosionFire,
    /// Incandescent warm-gold muzzle or collision spark.
    Spark,
    /// Natural misty white-slate pressurized fire hydrant water spray.
    WaterSpray,
}
