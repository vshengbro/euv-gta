/// Named geographic district inside the 3072m x 3072m Vice Coast open world.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum District {
    /// Central glass skyscrapers, marble plazas, and financial towers.
    Downtown,
    /// Golden tropical shoreline, boardwalk, palm promenade, and Atlantic ocean.
    ViceBeach,
    /// Pastel Art Deco hotels, glowing magenta/cyan neon facades, and nightclubs.
    NeonStrip,
    /// Industrial brick warehouses, shipping containers, cranes, and marina piers.
    HarborDocks,
    /// Leafy hillside estates, boutique villas, and scenic boulevards.
    PalmHills,
    /// Dual-runway international airport with terminal, control tower, and hangars.
    SunsetAirport,
    /// Northern scenic coastal expressway, beach overlooks, and stunt ramps.
    CoastalHighway,
    /// Western fortified military airbase outpost with radar tower and helipads.
    MilitaryBase,
    /// Luxury tropical resort island connected via ocean causeway bridge.
    StarfishIsland,
    /// Scenic northern hillside villas and skyline overlook.
    VinewoodHills,
}

/// Interactive open-world city service zone type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ServiceKind {
    /// Repairs current vehicle and instantly clears Wanted stars.
    PayNSpray,
    /// Refills health, body armor, and ammunition for all weapons.
    AmmuNation,
    /// Rooftop/plaza helipad where the attack helicopter spawns.
    Helipad,
    /// Player safehouse for healing and time-skipping.
    Safehouse,
    /// Glowing mission start beacon.
    MissionStart,
}

/// Interactive knockable street prop archetype in Vice Coast.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StreetPropKind {
    /// Heavy harbor pier mooring bollard.
    Bollard,
    /// Pressurized red roadside fire hydrant that erupts in a water geyser when struck.
    Hydrant,
    /// High-visibility orange roadside traffic cone.
    TrafficCone,
    /// Explosive industrial hazard fuel barrel that detonates on impact or gunfire.
    FuelBarrel,
    /// Park or boulevard seating bench.
    Bench,
}

/// Collectible open-world floating supply crate archetype.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PickupKind {
    /// Restores player health.
    Health,
    /// Replenishes player body armor.
    Armor,
    /// Grants bonus Vice Coast cash.
    Cash,
    /// Refills vehicle nitrous boost reserve.
    Nitro,
}
