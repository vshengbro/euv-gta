/// Complete catalog of all 27 embedded Blender 5.3.0 Khronos GLB binary assets.
pub const ALL_BLENDER_GLBS: [(&str, &[u8]); 27] = [
    ("vehicle_lambo.glb", GLB_VEHICLE_LAMBO),
    ("vehicle_mustang.glb", GLB_VEHICLE_MUSTANG),
    ("vehicle_police.glb", GLB_VEHICLE_POLICE),
    ("vehicle_sedan.glb", GLB_VEHICLE_SEDAN),
    ("vehicle_coupe.glb", GLB_VEHICLE_COUPE),
    ("vehicle_suv.glb", GLB_VEHICLE_SUV),
    ("helicopter.glb", GLB_HELICOPTER),
    ("speedboat.glb", GLB_SPEEDBOAT),
    ("palm_tree.glb", GLB_PALM_TREE),
    ("street_lamp.glb", GLB_STREET_LAMP),
    ("stunt_ramp.glb", GLB_STUNT_RAMP),
    ("building_art_deco.glb", GLB_BLDG_ART_DECO),
    ("building_chamfered.glb", GLB_BLDG_CHAMFERED),
    ("building_twisted.glb", GLB_BLDG_TWISTED),
    ("building_cantilever.glb", GLB_BLDG_CANTILEVER),
    ("building_cylindrical.glb", GLB_BLDG_CYLINDRICAL),
    ("building_boutique.glb", GLB_BLDG_BOUTIQUE),
    ("alloy_wheel.glb", GLB_ALLOY_WHEEL),
    ("character_michael.glb", GLB_CHAR_MICHAEL),
    ("character_franklin.glb", GLB_CHAR_FRANKLIN),
    ("character_trevor.glb", GLB_CHAR_TREVOR),
    ("character_police.glb", GLB_CHAR_POLICE),
    ("character_civilian.glb", GLB_CHAR_CIVILIAN),
    ("char_arm_upper.glb", GLB_CHAR_ARM_UPPER),
    ("char_arm_fore.glb", GLB_CHAR_ARM_FORE),
    ("char_leg_thigh.glb", GLB_CHAR_LEG_THIGH),
    ("char_leg_shin.glb", GLB_CHAR_LEG_SHIN),
];

/// Embedded Blender 5.3.0 GLB binary for the grand-touring coupe supercar.
pub(crate) const GLB_VEHICLE_LAMBO: &[u8] = include_bytes!("../../assets/models/vehicle_lambo.glb");

/// Embedded Blender 5.3.0 GLB binary for the modern sport muscle coupe.
pub(crate) const GLB_VEHICLE_MUSTANG: &[u8] =
    include_bytes!("../../assets/models/vehicle_mustang.glb");

/// Embedded Blender 5.3.0 GLB binary for the NYPD patrol cruiser.
pub(crate) const GLB_VEHICLE_POLICE: &[u8] =
    include_bytes!("../../assets/models/vehicle_police.glb");

/// Embedded Blender 5.3.0 GLB binary for the Manhattan taxi and commuter sedan.
pub(crate) const GLB_VEHICLE_SEDAN: &[u8] = include_bytes!("../../assets/models/vehicle_sedan.glb");

/// Embedded Blender 5.3.0 GLB binary for the metallic commuter sport coupe.
pub(crate) const GLB_VEHICLE_COUPE: &[u8] = include_bytes!("../../assets/models/vehicle_coupe.glb");

/// Embedded Blender 5.3.0 GLB binary for the urban crossover SUV.
pub(crate) const GLB_VEHICLE_SUV: &[u8] = include_bytes!("../../assets/models/vehicle_suv.glb");

/// Embedded Blender 5.3.0 GLB binary for flyable Manhattan utility helicopters.
pub(crate) const GLB_HELICOPTER: &[u8] = include_bytes!("../../assets/models/helicopter.glb");

/// Embedded Blender 5.3.0 GLB binary for Hudson harbor watercraft.
pub(crate) const GLB_SPEEDBOAT: &[u8] = include_bytes!("../../assets/models/speedboat.glb");

/// Embedded Blender 5.3.0 GLB binary for Manhattan urban street trees.
pub(crate) const GLB_PALM_TREE: &[u8] = include_bytes!("../../assets/models/palm_tree.glb");

/// Embedded Blender 5.3.0 GLB binary for avenue street lamps.
pub(crate) const GLB_STREET_LAMP: &[u8] = include_bytes!("../../assets/models/street_lamp.glb");

/// Embedded Blender 5.3.0 GLB binary for structural steel stunt ramps.
pub(crate) const GLB_STUNT_RAMP: &[u8] = include_bytes!("../../assets/models/stunt_ramp.glb");

/// Embedded Blender 5.3.0 GLB binary for the stepped Indiana limestone Art Deco tower.
pub(crate) const GLB_BLDG_ART_DECO: &[u8] =
    include_bytes!("../../assets/models/building_art_deco.glb");

/// Embedded Blender 5.3.0 GLB binary for the chamfered steel-blue glass skyscraper tower.
pub(crate) const GLB_BLDG_CHAMFERED: &[u8] =
    include_bytes!("../../assets/models/building_chamfered.glb");

/// Embedded Blender 5.3.0 GLB binary for the sculpted Midtown spire tower.
pub(crate) const GLB_BLDG_TWISTED: &[u8] =
    include_bytes!("../../assets/models/building_twisted.glb");

/// Embedded Blender 5.3.0 GLB binary for the cantilevered Hudson Yards glass tower.
pub(crate) const GLB_BLDG_CANTILEVER: &[u8] =
    include_bytes!("../../assets/models/building_cantilever.glb");

/// Embedded Blender 5.3.0 GLB binary for the cylindrical Midtown landmark tower.
pub(crate) const GLB_BLDG_CYLINDRICAL: &[u8] =
    include_bytes!("../../assets/models/building_cylindrical.glb");

/// Embedded Blender 5.3.0 GLB binary for the SoHo cast-iron and brownstone mid-rise loft block.
pub(crate) const GLB_BLDG_BOUTIQUE: &[u8] =
    include_bytes!("../../assets/models/building_boutique.glb");

/// Embedded Blender 5.3.0 GLB binary for the forged 5-twin-spoke alloy wheel.
pub(crate) const GLB_ALLOY_WHEEL: &[u8] = include_bytes!("../../assets/models/alloy_wheel.glb");

/// Embedded Blender 5.3.0 GLB binary for protagonist Michael De Santa character.
pub(crate) const GLB_CHAR_MICHAEL: &[u8] =
    include_bytes!("../../assets/models/character_michael.glb");

/// Embedded Blender 5.3.0 GLB binary for protagonist Franklin Clinton character.
pub(crate) const GLB_CHAR_FRANKLIN: &[u8] =
    include_bytes!("../../assets/models/character_franklin.glb");

/// Embedded Blender 5.3.0 GLB binary for protagonist Trevor Philips character.
pub(crate) const GLB_CHAR_TREVOR: &[u8] =
    include_bytes!("../../assets/models/character_trevor.glb");

/// Embedded Blender 5.3.0 GLB binary for NYPD patrol officer character.
pub(crate) const GLB_CHAR_POLICE: &[u8] =
    include_bytes!("../../assets/models/character_police.glb");

/// Embedded Blender 5.3.0 GLB binary for Manhattan street civilian character.
pub(crate) const GLB_CHAR_CIVILIAN: &[u8] =
    include_bytes!("../../assets/models/character_civilian.glb");

/// Embedded Blender 5.3.0 GLB binary for anatomical upper arm segment.
pub(crate) const GLB_CHAR_ARM_UPPER: &[u8] =
    include_bytes!("../../assets/models/char_arm_upper.glb");

/// Embedded Blender 5.3.0 GLB binary for anatomical forearm and hand segment.
pub(crate) const GLB_CHAR_ARM_FORE: &[u8] = include_bytes!("../../assets/models/char_arm_fore.glb");

/// Embedded Blender 5.3.0 GLB binary for anatomical upper thigh segment.
pub(crate) const GLB_CHAR_LEG_THIGH: &[u8] =
    include_bytes!("../../assets/models/char_leg_thigh.glb");

/// Embedded Blender 5.3.0 GLB binary for anatomical shin and boot segment.
pub(crate) const GLB_CHAR_LEG_SHIN: &[u8] = include_bytes!("../../assets/models/char_leg_shin.glb");

/// Blender material prefix for skyscraper glass curtain walls.
pub(crate) const MAT_NAME_GLASS_SKYSCRAPER: &str = "Mat_GlassSkyscraper";

/// Blender material prefix for Indiana limestone and Manhattan masonry facades.
pub(crate) const MAT_NAME_ART_DECO_STUCCO: &str = "Mat_ArtDecoStucco";

/// Blender material prefix for SoHo cast-iron off-white and architectural granite trim.
pub(crate) const MAT_NAME_MARBLE_PLAZA: &str = "Mat_MarblePlaza";

/// Blender material prefix for architectural concrete.
pub(crate) const MAT_NAME_SIDEWALK_CONCRETE: &str = "Mat_SidewalkConcrete";

/// Blender material prefix for Greenwich Village and SoHo brownstone brick walls.
pub(crate) const MAT_NAME_BRICK_WAREHOUSE: &str = "Mat_BrickWarehouse";

/// Blender material prefix for weathered asphalt road and roof trim.
pub(crate) const MAT_NAME_ASPHALT_ROAD: &str = "Mat_AsphaltRoad";

/// Blender material prefix for brushed stainless and structural bridge steel.
pub(crate) const MAT_NAME_CHROME_ALLOY: &str = "Mat_ChromeAlloy";

/// Blender material prefix for matte vulcanized rubber tires and trim.
pub(crate) const MAT_NAME_RUBBER_TIRE: &str = "Mat_RubberTire";

/// Blender material prefix for tinted automotive windshield glass.
pub(crate) const MAT_NAME_CAR_GLASS: &str = "Mat_CarGlass";

/// Blender material prefix for deep burgundy metallic clearcoat car paint.
pub(crate) const MAT_NAME_CAR_PAINT_CRIMSON: &str = "Mat_CarPaintCrimson";

/// Blender material prefix for brushed metallic commuter silver car paint.
pub(crate) const MAT_NAME_CAR_PAINT_CYAN: &str = "Mat_CarPaintCyan";

/// Blender material prefix for NYC medallion taxi ochre-yellow car paint.
pub(crate) const MAT_NAME_CAR_PAINT_GOLD: &str = "Mat_CarPaintGold";

/// Blender material prefix for NYPD commercial white and steel-blue patrol livery.
pub(crate) const MAT_NAME_CAR_PAINT_POLICE: &str = "Mat_CarPaintPolice";

/// Blender material prefix for crimson automotive taillights and brick-red accents.
pub(crate) const MAT_NAME_NEON_PINK: &str = "Mat_NeonPink";

/// Blender material prefix for matte slate-blue storefront fascia and dark structural iron.
pub(crate) const MAT_NAME_NEON_CYAN: &str = "Mat_NeonCyan";

/// Blender material prefix for warm 2700K tungsten headlights and streetlamp luminaires.
pub(crate) const MAT_NAME_NEON_GOLD: &str = "Mat_NeonGold";

/// Blender material prefix for temperate urban street tree trunk bark.
pub(crate) const MAT_NAME_PALM_BARK: &str = "Mat_PalmBark";

/// Blender material prefix for temperate olive-sage urban street tree foliage.
pub(crate) const MAT_NAME_PALM_FROND: &str = "Mat_PalmFrond";

/// Blender material prefix for weathered bridge steel and concrete ramp decking.
pub(crate) const MAT_NAME_STUNT_RAMP: &str = "Mat_StuntRamp";

/// Blender character jacket material prefix for contemporary NYC cloth retuning.
pub(crate) const MAT_PREFIX_CHAR_JACKET: &str = "Char_Jacket";

/// Blender character shirt material prefix for contemporary NYC cloth retuning.
pub(crate) const MAT_PREFIX_CHAR_SHIRT: &str = "Char_Shirt";

/// Blender character trousers material prefix for contemporary NYC cloth retuning.
pub(crate) const MAT_PREFIX_CHAR_PANTS: &str = "Char_Pants";

/// Blender character footwear material prefix for contemporary NYC retuning.
pub(crate) const MAT_PREFIX_CHAR_SHOES: &str = "Char_Shoes";

/// Blender character skin material prefix for natural daylight roughness retuning.
pub(crate) const MAT_PREFIX_CHAR_SKIN: &str = "Char_Skin";

/// Blender character hair material prefix for natural matte roughness retuning.
pub(crate) const MAT_PREFIX_CHAR_HAIR: &str = "Char_Hair";

/// Blender character metallic hardware prefix for brushed steel and brass retuning.
pub(crate) const MAT_PREFIX_CHAR_METAL: &str = "Char_Metal";

/// Blender limb upper-sleeve material prefix.
pub(crate) const MAT_PREFIX_LIMB_SLEEVE: &str = "Limb_Sleeve";

/// Blender limb forearm-cuff material prefix.
pub(crate) const MAT_PREFIX_LIMB_CUFF: &str = "Limb_Cuff";

/// Blender limb thigh-pants material prefix.
pub(crate) const MAT_PREFIX_LIMB_PANTS: &str = "Limb_Pants";

/// Blender limb shin-pants material prefix.
pub(crate) const MAT_PREFIX_LIMB_SHIN_PANTS: &str = "Limb_ShinPants";

/// Blender limb boot material prefix.
pub(crate) const MAT_PREFIX_LIMB_BOOT: &str = "Limb_Boot";

/// Blender limb exposed skin material prefix.
pub(crate) const MAT_PREFIX_LIMB_SKIN: &str = "Limb_Skin";
