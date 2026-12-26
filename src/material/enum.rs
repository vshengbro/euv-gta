/// Dedicated 512x512 5-map PBR material identifier for Manhattan urban surfaces and vehicles.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum MaterialId {
    /// Weathered sunlit Manhattan asphalt roadway with double-yellow divider and matte lane dashes.
    AsphaltRoad = 0,
    /// Weathered urban asphalt intersection with worn matte white crosswalk bars.
    AsphaltCrosswalk = 1,
    /// Grid-scored Manhattan granite-curb concrete sidewalk slabs with expansion seams.
    SidewalkConcrete = 2,
    /// Cool steel-blue reflective curtain-wall skyscraper glass with anodized mullions and night tungsten offices.
    GlassSkyscraper = 3,
    /// Indiana limestone and warm cream Manhattan masonry tower facade with recessed window bays.
    ArtDecoStucco = 4,
    /// Authentic crimson automotive taillight lens and brick-red townhouse door accent.
    NeonPink = 5,
    /// SoHo matte slate-blue architectural storefront fascia and dark structural iron.
    NeonCyan = 6,
    /// Warm 2700K tungsten storefront display glass, headlight optics, and streetlamp luminaire.
    NeonGold = 7,
    /// Weathered Manhattan granite waterfront esplanade and SoHo Belgian-block cobblestone pavers.
    BeachSand = 8,
    /// Deep temperate slate-blue Hudson and East River water with realistic wave normals.
    OceanWater = 9,
    /// Muted Central Park temperate urban lawn turf.
    ParkGrass = 10,
    /// Temperate deciduous London plane and oak street tree trunk bark.
    PalmBark = 11,
    /// Temperate olive-sage and sunlit moss urban street tree canopy foliage.
    PalmFrond = 12,
    /// Classic Greenwich Village and SoHo brownstone and terracotta brick facade with warm night windows.
    BrickWarehouse = 13,
    /// Weathered silver-taupe Brooklyn Bridge and Hudson pier timber planks.
    WoodDock = 14,
    /// SoHo painted cast-iron off-white and light architectural granite trim.
    MarblePlaza = 15,
    /// Weathered structural bridge steel and concrete deck with subtle worn ochre edge markings.
    StuntRamp = 16,
    /// Deep grounded burgundy metallic automotive clearcoat paint.
    CarPaintCrimson = 17,
    /// Brushed metallic commuter silver automotive clearcoat paint.
    CarPaintCyan = 18,
    /// Authentic NYC medallion taxi ochre-yellow automotive clearcoat paint.
    CarPaintGold = 19,
    /// NYPD commercial white and steel-blue cruiser livery clearcoat paint.
    CarPaintPolice = 20,
    /// Dark tinted high-gloss automotive windshield and canopy glass.
    CarGlass = 21,
    /// Brushed architectural stainless and structural bridge steel alloy.
    ChromeAlloy = 22,
    /// Matte dark vulcanized automotive tire rubber with tread grooves.
    RubberTire = 23,
}
