use super::*;

/// Single material sub-mesh slice inside the packed GPU vertex/index buffer.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct PackedSubMesh {
    #[get(type(copy))]
    pub(crate) material_index: u32,
    #[get(type(copy))]
    pub(crate) is_translucent: bool,
    #[get(type(copy))]
    pub(crate) base_vertex: u32,
    #[get(type(copy))]
    pub(crate) index_start: u32,
    #[get(type(copy))]
    pub(crate) index_count: u32,
}

/// Quantization bounds and sub-mesh slices for one prototype 3D asset.
#[derive(Clone, CustomDebug, Getter, New)]
pub struct MeshPrototype {
    #[get(type(copy))]
    pub(crate) bounds_min: [f32; 3],
    #[get(type(copy))]
    pub(crate) bounds_extent: [f32; 3],
    pub(crate) slices: Vec<PackedSubMesh>,
    #[get(type(copy))]
    pub(crate) triangle_count: usize,
    /// Optional glTF humanoid skin rig used for GPU skeletal animation.
    #[get(skip)]
    pub(crate) skeleton: Option<CharacterSkeletonRig>,
}

/// Resident GPU mesh library holding all static city geometry and Blender 5.3.0 GLB assets.
#[derive(Clone, CustomDebug, Getter)]
pub struct AssetMeshLibrary {
    pub(crate) prototypes: Vec<MeshPrototype>,
    pub(crate) extra_materials: Vec<GpuMaterialData3D>,
    pub(crate) static_slices: Vec<PackedSubMesh>,
    #[get(type(copy))]
    pub(crate) static_bounds_min: [f32; 3],
    #[get(type(copy))]
    pub(crate) static_bounds_extent: [f32; 3],
    #[get(type(copy))]
    pub(crate) static_triangles: usize,
    pub(crate) gpu_buffer: Arc<GpuPbrMeshBuffer>,
}
