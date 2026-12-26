/// Prototype 3D mesh identifier inside the resident GPU mesh library.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(usize)]
pub enum MeshAssetId {
    /// Unit cube centered at origin with side length 1.0 (`[-0.5, 0.5]^3`).
    UnitBox = 0,
    /// Blender 5.3.0 modeled grand-touring V12 supercar chassis (`+Z` forward).
    LamboSupercar = 1,
    /// Blender 5.3.0 modeled modern sport muscle coupe chassis (`+Z` forward).
    MustangMuscle = 2,
    /// Blender 5.3.0 modeled NYPD patrol cruiser chassis (`+Z` forward).
    PoliceCruiser = 3,
    /// Blender 5.3.0 modeled Manhattan taxi and executive sedan chassis (`+Z` forward).
    NpcSedan = 4,
    /// Blender 5.3.0 modeled commuter sport coupe chassis (`+Z` forward).
    NpcCoupe = 5,
    /// Blender 5.3.0 modeled urban crossover SUV chassis (`+Z` forward).
    NpcSuv = 6,
    /// Blender 5.3.0 modeled flyable Manhattan utility helicopter.
    Helicopter = 7,
    /// Blender 5.3.0 modeled Hudson harbor watercraft.
    Speedboat = 8,
    /// Blender 5.3.0 modeled Manhattan street tree with temperate bark and olive-sage canopy.
    PalmTree = 9,
    /// Blender 5.3.0 modeled Manhattan avenue street lamp.
    StreetLamp = 10,
    /// Blender 5.3.0 modeled structural steel jump ramp.
    StuntRamp = 11,
    /// Blender 5.3.0 modeled stepped Indiana limestone Art Deco skyscraper tower.
    BuildingArtDeco = 12,
    /// Blender 5.3.0 modeled chamfered steel-blue curtain-wall glass skyscraper tower.
    BuildingChamfered = 13,
    /// Blender 5.3.0 modeled sculpted Midtown landmark spire tower.
    BuildingTwisted = 14,
    /// Blender 5.3.0 modeled cantilevered glass corporate headquarters tower.
    BuildingCantilever = 15,
    /// Blender 5.3.0 modeled cylindrical Midtown landmark tower.
    BuildingCylindrical = 16,
    /// Blender 5.3.0 modeled SoHo cast-iron and brownstone mid-rise loft block.
    BuildingBoutique = 17,
    /// Blender 5.3.0 modeled forged 5-twin-spoke alloy wheel with tire and rotor.
    AlloyWheel = 18,
    /// Blender 5.3.0 modeled protagonist Michael De Santa character.
    CharMichael = 19,
    /// Blender 5.3.0 modeled protagonist Franklin Clinton character.
    CharFranklin = 20,
    /// Blender 5.3.0 modeled protagonist Trevor Philips character.
    CharTrevor = 21,
    /// Blender 5.3.0 modeled NYPD uniformed patrol officer character.
    CharPolice = 22,
    /// Blender 5.3.0 modeled Manhattan street civilian character.
    CharCivilian = 23,
    /// Blender 5.3.0 modeled anatomical upper arm with spherical shoulder joint.
    CharArmUpper = 24,
    /// Blender 5.3.0 modeled anatomical forearm and sculpted hand with elbow ball joint.
    CharArmFore = 25,
    /// Blender 5.3.0 modeled anatomical upper thigh with spherical hip joint.
    CharLegThigh = 26,
    /// Blender 5.3.0 modeled anatomical calf, ankle, and leather boot with knee ball joint.
    CharLegShin = 27,
    /// Multi-part procedural sculpted urban commuter sport motorcycle chassis (`+Z` forward, 2-wheel).
    SportBike = 28,
    /// Multi-part procedural commercial white-and-slate NYC delivery hauler truck (`+Z` forward, 6-wheel).
    HeavyTruck = 29,
    /// Multi-part procedural matte dark steel NYC intersection traffic signal gantry.
    TrafficLight = 30,
    /// Multi-part procedural weathered industrial drum fuel barrel.
    FuelBarrel = 31,
    /// Multi-part procedural matte slate and amber supply pickup crate.
    PickupCrate = 32,
}
