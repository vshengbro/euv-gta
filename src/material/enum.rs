/// Dedicated 512x512 5-map PBR material identifier for Vice Coast surfaces and vehicles.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MaterialId {
    /// Four-lane urban asphalt roadway with double-yellow center divider and lane dashes.
    AsphaltRoad = 0,
    /// Urban asphalt intersection with crisp white zebra crosswalk bars.
    AsphaltCrosswalk = 1,
    /// Architectural concrete sidewalk pavers with micro-grain and expansion seams.
    SidewalkConcrete = 2,
    /// Mirror-reflective glass curtain-wall skyscraper facade with lit interior office grid.
    GlassSkyscraper = 3,
    /// Tropical pastel Art Deco stucco tower facade with architectural ribs.
    ArtDecoStucco = 4,
    /// Intense HDR emissive Vice Magenta neon architectural accent panel.
    NeonPink = 5,
    /// Intense HDR emissive Electric Cyan neon architectural accent panel.
    NeonCyan = 6,
    /// Warm HDR emissive Sunset Gold signage and street-lamp emitter.
    NeonGold = 7,
    /// Sunlit tropical beach sand with gentle wind-blown ripples.
    BeachSand = 8,
    /// Translucent deep turquoise ocean water with wave normals and high clearcoat reflection.
    OceanWater = 9,
    /// Lush manicured coastal park lawn.
    ParkGrass = 10,
    /// Ringed fibrous tropical palm tree trunk bark.
    PalmBark = 11,
    /// Sun-dappled tropical palm frond foliage.
    PalmFrond = 12,
    /// Weathered red-brown industrial harbor brick warehouse wall.
    BrickWarehouse = 13,
    /// Sun-bleached harbor pier timber planks.
    WoodDock = 14,
    /// Polished reflective downtown marble plaza stone.
    MarblePlaza = 15,
    /// High-visibility yellow and black metallic chevron stunt ramp deck.
    StuntRamp = 16,
    /// Deep metallic Rosso Corsa automotive clearcoat paint.
    CarPaintCrimson = 17,
    /// Electric Miami Turquoise metallic automotive clearcoat paint.
    CarPaintCyan = 18,
    /// Sunburst Metallic Gold supercar clearcoat paint.
    CarPaintGold = 19,
    /// Vice PD black-and-white interceptor clearcoat livery.
    CarPaintPolice = 20,
    /// Dark tinted high-gloss automotive windshield and canopy glass.
    CarGlass = 21,
    /// Mirror-polished forged alloy rims, exhaust tips, and chrome trim.
    ChromeAlloy = 22,
    /// Matte vulcanized performance tire rubber with tread grooves.
    RubberTire = 23,
}
