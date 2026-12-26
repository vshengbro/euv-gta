/// Named geographic district inside the 3072m x 3072m Manhattan open world.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum District {
    /// Midtown Core limestone Art Deco setbacks, reflective glass skyscrapers, and granite plazas.
    Downtown,
    /// Hudson Waterfront granite esplanade, timber piers, pavilions, and temperate riverfront.
    ViceBeach,
    /// SoHo Cast-Iron historic mid-rise lofts, brownstones, and Gothic bridge portals.
    NeonStrip,
    /// Red Hook Harbor brick warehouses, shipping containers, gantry cranes, and piers.
    HarborDocks,
    /// Upper West Side pre-war townhouses, brownstone residences, and tree-lined avenues.
    PalmHills,
    /// LaGuardia Airfield terminal, control tower, hangars, and runways.
    SunsetAirport,
    /// FDR Drive elevated riverfront expressway, steel arches, and waterfront overlooks.
    CoastalHighway,
    /// Fort Hamilton Base tactical compound with barracks and helipads.
    MilitaryBase,
    /// Governors Island civic park and plaza connected via suspension bridge causeway.
    StarfishIsland,
    /// Central Park North masonry belvedere overlook, clocktower, and parkland.
    VinewoodHills,
}

/// Interactive open-world city service zone type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ServiceKind {
    /// Repairs current vehicle and clears Wanted stars.
    PayNSpray,
    /// Refills health, body armor, and ammunition for all weapons.
    AmmuNation,
    /// Plaza helipad where the city utility helicopter spawns.
    Helipad,
    /// Player safehouse for healing and time-skipping.
    Safehouse,
    /// Active mission start marker.
    MissionStart,
}

/// Interactive knockable street prop archetype in Manhattan.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StreetPropKind {
    /// Heavy cast-iron waterfront pier mooring bollard.
    Bollard,
    /// Pressurized roadside fire hydrant that erupts in a water spray when struck.
    Hydrant,
    /// Safety orange roadwork traffic cone.
    TrafficCone,
    /// Explosive weathered industrial fuel drum that detonates on impact or gunfire.
    FuelBarrel,
    /// Weathered timber and cast-iron park seating bench.
    Bench,
}

/// Collectible open-world supply crate archetype.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PickupKind {
    /// Restores player health.
    Health,
    /// Replenishes player body armor.
    Armor,
    /// Grants bonus cash.
    Cash,
    /// Refills vehicle boost reserve.
    Nitro,
}
