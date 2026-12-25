/// Render quality preset controlling draw distance, local light budget, rain density, and scale cap.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GraphicsQuality {
    /// Reduced draw distance and light count targeting integrated GPUs and low-power mobile devices.
    Low,
    /// Balanced draw distance and precipitation density for mainstream hardware.
    Medium,
    /// Full Vice Coast visual fidelity with crisp high-DPI scaling.
    #[default]
    High,
    /// Maximum draw distance, 32 dynamic GPU lights, and full native Retina/4K scale.
    Ultra,
}

/// Filmic HDR tonemapping operator applied by the PBR render pass.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TonemapMode {
    /// Neutral AgX filmic curve preserving saturated neon highlights without hue shift.
    #[default]
    AgX,
    /// High-contrast ACES filmic approximation with deep cinematic shadows.
    Aces,
}

/// Unlockable Vice Coast Steam-ready gameplay achievement identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AchievementId {
    /// Commandeer or drive your first vehicle through Vice Coast.
    FirstRide,
    /// Land three or more open-world stunt ramp jumps.
    StuntMaster,
    /// Accumulate at least $50,000 in street cash.
    HighRoller,
    /// Survive and escape a 5-star tactical police pursuit.
    FiveStarSurvivor,
    /// Complete five open-world missions.
    MissionVeteran,
    /// Discover all ten geographic districts of Vice Coast.
    WorldExplorer,
    /// Chain a high-value street drift combo.
    DriftKing,
    /// Pilot an attack helicopter above the skyline.
    SkyCaptain,
    /// Pilot a speedboat across open Atlantic ocean waters.
    SeaWolf,
    /// Score a multi-target combat streak with firearm precision.
    Marksman,
    /// Equip and fire across the full 12-weapon GTA arsenal.
    ArsenalMaster,
    /// Capture a stylized scene inside Free-Cam Photo Mode.
    PhotoArtist,
}

/// Error returned while reading, decoding, migrating, or writing persistent save payloads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SaveLoadError {
    /// Requested save slot or settings key does not exist in storage.
    NotFound,
    /// Payload IEEE CRC32 checksum did not match the stored digest.
    CorruptedChecksum,
    /// Payload declares a future schema version newer than supported by this build.
    UnsupportedSchema(u32),
    /// Payload syntax, magic header, or required field values are malformed.
    MalformedPayload,
    /// Underlying filesystem or browser storage backend reported an I/O error.
    IoFailure,
}
