use super::*;

/// Inherent implementation of [`MeshAssetId`].
impl MeshAssetId {
    /// Returns the zero-based prototype table index.
    ///
    /// # Returns
    ///
    /// - `usize` - Prototype index in [`AssetMeshLibrary`].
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
    /// - `&CityWorld` - Generated Manhattan metropolis world to bake into static GPU buffers.
    ///
    /// # Returns
    ///
    /// - `Self` - Resident GPU mesh library ready for zero-copy instanced GPU rendering.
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
    pub fn prototype(&self, asset: MeshAssetId) -> &MeshPrototype {
        &self.get_prototypes()[asset.index()]
    }
}

/// Inherent implementation of [`MeshPrototype`].
impl MeshPrototype {
    /// Borrows the optional skeletal rig without cloning its joint palette.
    ///
    /// # Returns
    ///
    /// - `Option<&CharacterSkeletonRig>` - Imported humanoid rig, when this prototype is skinned.
    pub fn try_get_skeleton(&self) -> Option<&CharacterSkeletonRig> {
        self.skeleton.as_ref()
    }
}
