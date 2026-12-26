use super::*;

/// Resolution in pixels of each synthesized seamless PBR texture map.
pub const PBR_TEX_SIZE: usize = 512;

/// Total number of dedicated 512x512 PBR materials in the Manhattan metropolis.
pub const MATERIAL_COUNT: usize = 24;

/// Ordered list of all city, nature, and automotive PBR materials.
pub const ALL_MATERIALS: [MaterialId; MATERIAL_COUNT] = [
    MaterialId::AsphaltRoad,
    MaterialId::AsphaltCrosswalk,
    MaterialId::SidewalkConcrete,
    MaterialId::GlassSkyscraper,
    MaterialId::ArtDecoStucco,
    MaterialId::NeonPink,
    MaterialId::NeonCyan,
    MaterialId::NeonGold,
    MaterialId::BeachSand,
    MaterialId::OceanWater,
    MaterialId::ParkGrass,
    MaterialId::PalmBark,
    MaterialId::PalmFrond,
    MaterialId::BrickWarehouse,
    MaterialId::WoodDock,
    MaterialId::MarblePlaza,
    MaterialId::StuntRamp,
    MaterialId::CarPaintCrimson,
    MaterialId::CarPaintCyan,
    MaterialId::CarPaintGold,
    MaterialId::CarPaintPolice,
    MaterialId::CarGlass,
    MaterialId::ChromeAlloy,
    MaterialId::RubberTire,
];

/// Material index reserved for untextured vertex-colored dynamic entities and props.
pub(crate) const ENTITY_MAT_INDEX: u32 = MATERIAL_COUNT as u32;
