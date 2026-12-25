/// Prototype 3D mesh identifier inside the resident GPU mesh library.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(usize)]
pub enum MeshAssetId {
    /// Unit cube centered at origin with side length 1.0 (`[-0.5, 0.5]^3`).
    UnitBox = 0,
    /// Blender 5.3.0 modeled Lamborghini Revuelto V12 supercar chassis (`+Z` forward).
    LamboSupercar = 1,
    /// Blender 5.3.0 modeled Ford Mustang S650 muscle coupe chassis (`+Z` forward).
    MustangMuscle = 2,
    /// Blender 5.3.0 modeled Vice PD interceptor cruiser chassis (`+Z` forward).
    PoliceCruiser = 3,
    /// Blender 5.3.0 modeled executive traffic sedan chassis (`+Z` forward).
    NpcSedan = 4,
    /// Blender 5.3.0 modeled grand-tourer sport coupe chassis (`+Z` forward).
    NpcCoupe = 5,
    /// Blender 5.3.0 modeled luxury crossover SUV chassis (`+Z` forward).
    NpcSuv = 6,
    /// Blender 5.3.0 modeled flyable city helicopter.
    Helicopter = 7,
    /// Blender 5.3.0 modeled coastal speedboat.
    Speedboat = 8,
    /// Blender 5.3.0 modeled curved coastal palm tree with coconuts and fronds.
    PalmTree = 9,
    /// Blender 5.3.0 modeled avenue street lamp.
    StreetLamp = 10,
    /// Blender 5.3.0 modeled mega stunt jump ramp.
    StuntRamp = 11,
    /// Blender 5.3.0 modeled stepped Art Deco skyscraper tower.
    BuildingArtDeco = 12,
    /// Blender 5.3.0 modeled chamfered curtain-wall glass skyscraper tower.
    BuildingChamfered = 13,
    /// Blender 5.3.0 modeled twisting aerodynamic landmark spire tower.
    BuildingTwisted = 14,
    /// Blender 5.3.0 modeled cantilevered modern tech headquarters tower.
    BuildingCantilever = 15,
    /// Blender 5.3.0 modeled cylindrical flagship luxury coastal tower.
    BuildingCylindrical = 16,
    /// Blender 5.3.0 modeled boutique mid-rise podium commercial block.
    BuildingBoutique = 17,
    /// Blender 5.3.0 modeled forged 5-twin-spoke alloy wheel with tire and rotor.
    AlloyWheel = 18,
    /// Blender 5.3.0 modeled protagonist Michael De Santa character.
    CharMichael = 19,
    /// Blender 5.3.0 modeled protagonist Franklin Clinton character.
    CharFranklin = 20,
    /// Blender 5.3.0 modeled protagonist Trevor Philips character.
    CharTrevor = 21,
    /// Blender 5.3.0 modeled Vice PD uniformed police officer character.
    CharPolice = 22,
    /// Blender 5.3.0 modeled Vice Coast street civilian character torso and head.
    CharCivilian = 23,
    /// Blender 5.3.0 modeled anatomical upper arm with spherical shoulder joint.
    CharArmUpper = 24,
    /// Blender 5.3.0 modeled anatomical forearm and sculpted hand with elbow ball joint.
    CharArmFore = 25,
    /// Blender 5.3.0 modeled anatomical upper thigh with spherical hip joint.
    CharLegThigh = 26,
    /// Blender 5.3.0 modeled anatomical calf, ankle, and leather boot with knee ball joint.
    CharLegShin = 27,
    /// Multi-part procedural sculpted sport motorcycle chassis (`+Z` forward, 2-wheel).
    SportBike = 28,
    /// Multi-part procedural armored heavy hauler truck chassis (`+Z` forward, 6-wheel).
    HeavyTruck = 29,
    /// Multi-part procedural cantilevered intersection traffic signal gantry.
    TrafficLight = 30,
    /// Multi-part procedural explosive industrial fuel barrel with hazard rings.
    FuelBarrel = 31,
    /// Multi-part procedural floating glowing world pickup crate.
    PickupCrate = 32,
}
