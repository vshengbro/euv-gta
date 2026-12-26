use super::*;

/// Composite instancing batch key grouping identical mesh slices, materials, and PSO variants.
#[derive(Clone, Copy, CustomDebug, Eq, Getter, Hash, New, PartialEq)]
pub(crate) struct InstanceBatchKey {
    #[get(type(copy))]
    pub(crate) base_vertex: u32,
    #[get(type(copy))]
    pub(crate) index_start: u32,
    #[get(type(copy))]
    pub(crate) index_count: u32,
    #[get(type(copy))]
    pub(crate) material_index: u32,
    #[get(type(copy))]
    pub(crate) pso_variant: u8,
    #[get(type(copy))]
    pub(crate) lod_level: u8,
    #[get(type(copy))]
    pub(crate) translucent: bool,
}

/// Mutable render destinations shared by all character draw submissions in one frame.
#[derive(New)]
pub(crate) struct CharacterFrameBuffers<'a> {
    pub(crate) bone_matrices: &'a mut Vec<[f32; 16]>,
    pub(crate) instances: &'a mut Vec<GpuPbrInstance3D>,
    pub(crate) batches: &'a mut Vec<GpuPbrDrawBatch>,
    pub(crate) tri_count: &'a mut usize,
}

/// Camera pose and projection parameters for rendering a Manhattan world frame.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct CameraParams {
    #[get(type(copy))]
    pub(crate) eye: [f32; 3],
    #[get(type(copy))]
    pub(crate) forward: [f32; 3],
    #[get(type(copy))]
    pub(crate) fov_deg: f32,
}

/// Per-frame scene render snapshot passed to [`GpuCityRenderer::submit`].
#[derive(Clone, Copy, CustomDebug, Getter)]
pub struct CityRenderParams {
    #[get(type(copy))]
    pub(crate) vp_w: f32,
    #[get(type(copy))]
    pub(crate) vp_h: f32,
    #[get(type(copy))]
    pub(crate) camera: CameraParams,
    #[get(type(copy))]
    pub(crate) camera_roll: f32,
    #[get(type(copy))]
    pub(crate) time_of_day: f32,
    #[get(type(copy))]
    pub(crate) weather: WeatherKind,
    #[get(type(copy))]
    pub(crate) lightning_flash: f32,
    #[get(type(copy))]
    pub(crate) anim_time: f32,
    #[get(type(copy))]
    pub(crate) player_pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) player_yaw: f32,
    #[get(type(copy))]
    pub(crate) player_walk_cycle: f32,
    #[get(type(copy))]
    pub(crate) player_protagonist: Protagonist,
    #[get(type(copy))]
    pub(crate) draw_player_body: bool,
    #[get(type(copy))]
    pub(crate) active_mission: Option<ActiveMission>,
    #[get(type(copy))]
    pub(crate) custom_waypoint: Option<[f32; 2]>,
    #[get(type(copy))]
    pub(crate) quality: GraphicsQuality,
    #[get(type(copy))]
    pub(crate) tonemap: TonemapMode,
    #[get(type(copy))]
    pub(crate) photo_filter: PhotoFilter,
}

/// Telemetry returned after submitting a hardware Metal PBR pass.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct RenderStats {
    #[get(type(copy))]
    pub(crate) triangles: usize,
    #[get(type(copy))]
    pub(crate) draw_batches: usize,
    #[get(type(copy))]
    pub(crate) instances: usize,
    #[get(type(copy))]
    pub(crate) local_lights: usize,
}

/// Zero-copy hardware PBR renderer with chunked frustum culling and GPU instancing for Manhattan.
#[derive(Clone, CustomDebug, Data)]
pub struct GpuCityRenderer {
    pub(crate) assets: AssetMeshLibrary,
    pub(crate) base_materials: Vec<GpuMaterialData3D>,
    pub(crate) pending_mip_uploads: Vec<GpuTextureMipUpload>,
    #[get(type(copy))]
    pub(crate) prev_view_proj: [f32; 16],
    #[get(type(copy))]
    pub(crate) last_view_proj: [f32; 16],
    /// Reusable per-frame solid-color material deduplication cache.
    pub(crate) color_cache: HashMap<(u8, u8, u8, u8), u32>,
    /// Reusable per-frame GPU instancing bucket table eliminating draw-call explosion and heap churn.
    pub(crate) inst_buckets: HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>,
    /// Reusable sorted batch-key scratch buffer.
    pub(crate) inst_key_order: Vec<InstanceBatchKey>,
    /// Cached nearest local lights reused across frames.
    pub(crate) cached_lights: Vec<GpuPackedLocalLight>,
    /// Camera eye position at the last local light cache refresh.
    #[get(type(copy))]
    pub(crate) cached_lights_eye: [f32; 3],
    /// Night-state flag used at the last local light cache refresh.
    #[get(type(copy))]
    pub(crate) cached_lights_night: bool,
    /// Whether `cached_lights` contains valid packed lights for reuse.
    #[get(type(copy))]
    pub(crate) cached_lights_valid: bool,
    /// Remaining frames until the next periodic local light refresh.
    #[get(type(copy))]
    pub(crate) light_refresh_cd: u8,
    /// Monotonic GPU materials revision stamp for steady-state upload skipping.
    #[get(type(copy))]
    pub(crate) materials_revision: u64,
    /// Monotonic GPU lights revision stamp for steady-state upload skipping.
    #[get(type(copy))]
    pub(crate) lights_revision: u64,
    /// Streaming cursor into `pending_mip_uploads` on WebAssembly targets.
    #[get(type(copy))]
    pub(crate) wasm_upload_cursor: usize,
    /// Current WebAssembly mip streaming pass (`0` initial, `1` post-compile replay, `2` finished).
    #[get(type(copy))]
    pub(crate) wasm_upload_pass: u8,
    /// Submitted WebAssembly frame counter used to schedule post-compile texture replay.
    #[get(type(copy))]
    pub(crate) wasm_frame_count: u32,
}

/// Read-only bundle of world subsystems passed to [`GpuCityRenderer::submit`].
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct RenderWorldView<'a> {
    #[get(type(copy))]
    pub(crate) city: &'a CityWorld,
    #[get(type(copy))]
    pub(crate) vehicles: &'a VehicleSystem,
    #[get(type(copy))]
    pub(crate) npcs: &'a NpcSystem,
    #[get(type(copy))]
    pub(crate) combat: &'a CombatSystem,
    #[get(type(copy))]
    pub(crate) vfx: &'a VfxSystem,
    #[get(type(copy))]
    pub(crate) street_props: &'a [StreetProp],
    #[get(type(copy))]
    pub(crate) pickups: &'a [WorldPickup],
}
