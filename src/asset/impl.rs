use super::*;

/// Inherent implementation of [`MeshAssetId`].
impl MeshAssetId {
    /// Returns the zero-based prototype table index.
    ///
    /// # Returns
    ///
    /// - `usize` - Prototype index in [`AssetMeshLibrary`].
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Inherent implementation of [`AssetMeshLibrary`].
impl AssetMeshLibrary {
    /// Builds the complete GPU-resident mesh library from Blender GLB assets, sculpted vehicles, and static city geometry.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - Generated Vice Coast metropolis world to bake into static GPU buffers.
    ///
    /// # Returns
    ///
    /// - `Self` - Resident GPU mesh library ready for zero-copy instanced Metal rendering.
    pub fn build(city: &CityWorld) -> Self {
        build_asset_mesh_library(city)
    }

    /// Returns the prototype descriptor for `asset`.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Prototype mesh identifier.
    ///
    /// # Returns
    ///
    /// - `&MeshPrototype` - Prototype quantization bounds and sub-mesh slices.
    #[inline]
    pub fn prototype(&self, asset: MeshAssetId) -> &MeshPrototype {
        &self.get_prototypes()[asset.index()]
    }
}
