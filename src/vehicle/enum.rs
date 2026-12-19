/// Drivable, flyable, or sailable vehicle archetype in Vice Coast.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VehicleKind {
    /// Exotic V12 supercar with top speed, nitrous, and sharp drift handling.
    Lambo,
    /// Muscular V8 coupe with punchy torque and playful rear-end slide.
    Mustang,
    /// Vice PD police interceptor with red/blue emergency lightbar and siren.
    Police,
    /// Everyday urban traffic sedan.
    Sedan,
    /// Agile coastal sports coupe.
    Coupe,
    /// Heavy utility SUV with high durability.
    Suv,
    /// Full 3D flyable attack helicopter with collective pitch and spinning rotor.
    Helicopter,
    /// High-speed Atlantic ocean motorboat.
    Speedboat,
}

/// Behavioral ownership role of a spawned vehicle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum VehicleRole {
    /// Hero vehicle parked near player spawn or helipad/marina.
    PlayerSpawn,
    /// Autonomous civilian traffic cruising along city avenues.
    Traffic,
    /// Active police interceptor chasing the player under a Wanted level.
    PolicePursuit,
    /// Parked street vehicle ready to be commandeered.
    Parked,
}
