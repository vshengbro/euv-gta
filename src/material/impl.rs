use super::*;

/// Inherent implementation of [`MaterialId`].
impl MaterialId {
    /// Returns the zero-based material table index.
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based index in `0..MATERIAL_COUNT`.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Returns whether this material renders in the alpha-blended translucent pass.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for translucent river water.
    pub const fn is_translucent(self) -> bool {
        matches!(self, Self::OceanWater)
    }

    /// Returns whether this material carries an HDR emissive texture channel.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for night-lit building windows, crimson taillights, and warm 2700K luminaires.
    pub const fn is_emissive(self) -> bool {
        matches!(
            self,
            Self::GlassSkyscraper
                | Self::ArtDecoStucco
                | Self::BrickWarehouse
                | Self::MarblePlaza
                | Self::NeonPink
                | Self::NeonGold
        )
    }
}

/// Inherent implementation of [`RawPbrSet`].
impl RawPbrSet {
    /// Constructs a [`RawPbrSet`] and derives Sobel tangent-space normal and cavity AO maps from `height`.
    ///
    /// # Arguments
    ///
    /// - `Vec<u8>` - Albedo RGBA8 buffer.
    /// - `Vec<u8>` - Metallic-roughness RGBA8 buffer.
    /// - `&[f32]` - Scalar heightfield used to derive normal and AO maps.
    /// - `f32` - Sobel normal slope multiplier.
    /// - `Vec<u8>` - Emissive RGBA8 buffer.
    ///
    /// # Returns
    ///
    /// - `Self` - Complete 5-map PBR texture bundle.
    pub(crate) fn from_fields(
        albedo: Vec<u8>,
        mr: Vec<u8>,
        height: &[f32],
        normal_strength: f32,
        emissive: Vec<u8>,
    ) -> Self {
        let (normal, ao): (Vec<u8>, Vec<u8>) = build_maps_from_height(height, normal_strength);
        Self {
            albedo,
            mr,
            normal,
            ao,
            emissive,
        }
    }
}
