use super::*;

/// Inherent implementation of [`InstanceBatchKey`].
impl InstanceBatchKey {
    /// Computes a deterministic 64-bit GPU state sort key grouping opaque before alpha-blended draws.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic batch sort key.
    pub(crate) fn sort_key(self) -> u64 {
        let alpha_bit: u64 = if self.get_translucent() {
            1_u64 << 60
        } else {
            0
        };
        let pso_bits: u64 = (self.get_pso_variant() as u64) << 56;
        let mat_bits: u64 = (self.get_material_index() as u64) << 28;
        let mesh_bits: u64 = (self.get_index_start() as u64) & 0x0FFF_FFFF;
        let hi_bits: u64 = alpha_bit | pso_bits;
        let lo_bits: u64 = mat_bits | mesh_bits;
        hi_bits | lo_bits
    }
}

/// Inherent implementation of [`GpuCityRenderer`].
impl GpuCityRenderer {
    /// Synthesizes all 24 512x512 seamless PBR materials and loads all 27 Blender 5.3.0 GLB + 5 procedural assets.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - Generated 3072m Manhattan city world.
    /// - `bool` - When `true`, skips expensive 512x512 CPU texture synthesis for headless tests.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render hardware PBR city renderer.
    pub fn create(city: &CityWorld, headless: bool) -> Self {
        let (mut materials, pending_mip_uploads): (
            Vec<GpuMaterialData3D>,
            Vec<GpuTextureMipUpload>,
        ) = build_all_pbr_assets(headless);
        let mut entity_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        entity_mat.set_name(RENDER_ENTITY_MAT_NAME.to_string());
        entity_mat.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
        entity_mat.set_metallic_factor(0.12);
        entity_mat.set_roughness_factor(0.42);
        entity_mat.set_alpha_mode(AlphaMode3D::Opaque);
        materials.push(entity_mat.to_gpu_data());
        let assets: AssetMeshLibrary = AssetMeshLibrary::build(city);
        materials.extend(assets.get_extra_materials().iter().copied());
        Self {
            assets,
            base_materials: materials,
            pending_mip_uploads,
            prev_view_proj: identity_mat4(),
            last_view_proj: identity_mat4(),
            color_cache: HashMap::with_capacity(96),
            inst_buckets: HashMap::with_capacity(128),
            inst_key_order: Vec::with_capacity(128),
            cached_lights: Vec::with_capacity(MAX_GPU_LOCAL_LIGHTS),
            cached_lights_eye: [0.0; 3],
            cached_lights_night: false,
            cached_lights_valid: false,
            light_refresh_cd: 0,
            materials_revision: 1,
            lights_revision: 1,
            wasm_upload_cursor: 0,
            wasm_upload_pass: 0,
            wasm_frame_count: 0,
        }
    }

    /// Computes Hor+ compensated vertical FOV in degrees for the active viewport aspect ratio.
    ///
    /// # Arguments
    ///
    /// - `f32` - Requested landscape vertical field of view in degrees.
    /// - `f32` - Active viewport aspect ratio (`width / height`).
    ///
    /// # Returns
    ///
    /// - `f32` - Effective vertical field of view in degrees.
    pub fn effective_fov_deg(base_fov_deg: f32, aspect: f32) -> f32 {
        compute_effective_fov_deg(base_fov_deg, aspect)
    }

    /// Computes physical 3D render target dimensions for the viewport, DPR, and quality preset.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width in points.
    /// - `f32` - Logical viewport height in points.
    /// - `f32` - Display scale factor.
    /// - `GraphicsQuality` - Active graphics quality preset.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Target physical `(width, height)` in pixels.
    pub fn render_target_dims(
        vp_w: f32,
        vp_h: f32,
        scale: f32,
        quality: GraphicsQuality,
    ) -> (u32, u32) {
        resolve_render_target_dims(vp_w, vp_h, scale, quality)
    }

    /// Streams pending PBR mip uploads in bounded per-frame batches with a post-compile replay pass for WebGL2.
    ///
    /// # Returns
    ///
    /// - `Vec<GpuTextureMipUpload>` - Bounded mip upload slice for the current frame.
    pub fn step_staggered_mip_uploads(&mut self) -> Vec<GpuTextureMipUpload> {
        let frame_idx: u32 = self.get_wasm_frame_count();
        self.set_wasm_frame_count(frame_idx.saturating_add(1));
        let total: usize = self.get_pending_mip_uploads().len();
        if total == 0 || self.get_wasm_upload_pass() >= 2 {
            return Vec::new();
        }
        let pass: u8 = self.get_wasm_upload_pass();
        if pass == 1 && frame_idx < WASM_MIP_REPLAY_START_FRAME {
            return Vec::new();
        }
        let cursor: usize = self.get_wasm_upload_cursor();
        let end: usize = (cursor + WASM_MIP_UPLOADS_PER_FRAME).min(total);
        let batch: Vec<GpuTextureMipUpload> = self.get_pending_mip_uploads()[cursor..end].to_vec();
        if end >= total {
            let next_pass: u8 = pass.saturating_add(1);
            self.set_wasm_upload_pass(next_pass);
            self.set_wasm_upload_cursor(0);
            if next_pass >= 2 {
                self.get_mut_pending_mip_uploads().clear();
                self.get_mut_pending_mip_uploads().shrink_to_fit();
            }
        } else {
            self.set_wasm_upload_cursor(end);
        }
        batch
    }

    /// Queues a prototype mesh instance into instancing buckets so identical mesh slices merge into one GPU draw batch.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Resident mesh prototype.
    /// - `[f32; 16]` - Column-major 4x4 world transform.
    /// - `u8` - Geometric LOD tier (`0..=2`).
    /// - `&mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>` - Frame instancing buckets.
    /// - `&mut usize` - Running triangle count accumulator.
    fn queue_prototype(
        &self,
        id: MeshAssetId,
        model: [f32; 16],
        lod_level: u8,
        buckets: &mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>,
        tri_count: &mut usize,
    ) {
        let proto: &MeshPrototype = self.get_assets().prototype(id);
        let bmin: [f32; 3] = proto.get_bounds_min();
        let bext: [f32; 3] = proto.get_bounds_extent();
        let inst: GpuPbrInstance3D = GpuPbrInstance3D::new(
            model,
            [bmin[0], bmin[1], bmin[2], 0.0],
            [bext[0], bext[1], bext[2], 0.0],
            [0, 0, u32::from(lod_level), 0],
        );
        *tri_count += proto.get_triangle_count();
        for slice in proto.get_slices() {
            let translucent: bool = slice.get_is_translucent();
            let pso: u8 = if translucent {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_OPAQUE
            };
            let key: InstanceBatchKey = InstanceBatchKey::new(
                slice.get_base_vertex(),
                slice.get_index_start(),
                slice.get_index_count(),
                slice.get_material_index(),
                pso,
                lod_level,
                translucent,
            );
            buckets.entry(key).or_default().push(inst);
        }
    }

    /// Queues a colored unit box instance into the instancing bucket for its material index.
    ///
    /// # Arguments
    ///
    /// - `[f32; 16]` - World transform matrix.
    /// - `u32` - Material index.
    /// - `bool` - Whether alpha-blended translucency sorting is required.
    /// - `&mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>` - Frame instancing buckets.
    /// - `&mut usize` - Running triangle count accumulator.
    fn queue_box(
        &self,
        model: [f32; 16],
        mat_idx: u32,
        translucent: bool,
        buckets: &mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>,
        tri_count: &mut usize,
    ) {
        let proto: &MeshPrototype = self.get_assets().prototype(MeshAssetId::UnitBox);
        let bmin: [f32; 3] = proto.get_bounds_min();
        let bext: [f32; 3] = proto.get_bounds_extent();
        *tri_count += 12;
        if let Some(slice) = proto.get_slices().first() {
            let pso: u8 = if translucent {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_OPAQUE
            };
            let key: InstanceBatchKey = InstanceBatchKey::new(
                slice.get_base_vertex(),
                slice.get_index_start(),
                slice.get_index_count(),
                mat_idx,
                pso,
                0,
                translucent,
            );
            let inst: GpuPbrInstance3D = GpuPbrInstance3D::new(
                model,
                [bmin[0], bmin[1], bmin[2], 0.0],
                [bext[0], bext[1], bext[2], 0.0],
                [0, 0, 0, 0],
            );
            buckets.entry(key).or_default().push(inst);
        }
    }

    /// Emits a prototype using the GPU skinning pipeline and an offset into the frame bone palette.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Resident skinned character prototype.
    /// - `[f32; 16]` - Character root transform.
    /// - `u32` - First bone matrix in the frame palette.
    /// - `&mut Vec<GpuPbrInstance3D>` - Frame instances.
    /// - `&mut Vec<GpuPbrDrawBatch>` - Frame draw batches.
    /// - `&mut usize` - Running triangle count.
    fn emit_skinned_prototype(
        &self,
        id: MeshAssetId,
        model: [f32; 16],
        bone_offset: u32,
        instances: &mut Vec<GpuPbrInstance3D>,
        batches: &mut Vec<GpuPbrDrawBatch>,
        tri_count: &mut usize,
    ) {
        let proto: &MeshPrototype = self.get_assets().prototype(id);
        let bmin: [f32; 3] = proto.get_bounds_min();
        let bext: [f32; 3] = proto.get_bounds_extent();
        let instance_idx: u32 = instances.len() as u32;
        instances.push(GpuPbrInstance3D::new(
            model,
            [bmin[0], bmin[1], bmin[2], 0.0],
            [bext[0], bext[1], bext[2], 0.0],
            [0, bone_offset, 0, PBR_INST_FLAG_SKINNED],
        ));
        *tri_count += proto.get_triangle_count();
        for slice in proto.get_slices() {
            let mut batch: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
            batch.set_index_start(slice.get_index_start());
            batch.set_index_count(slice.get_index_count());
            batch.set_base_vertex(slice.get_base_vertex());
            batch.set_instance_start(instance_idx);
            batch.set_instance_count(1);
            batch.set_material_index(slice.get_material_index());
            let pso: u8 = if slice.get_is_translucent() {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_SKINNED
            };
            batch.set_pso_variant(pso);
            batch.set_sort_key(((pso as u64) << 56) | slice.get_material_index() as u64);
            batch.set_lod_level(0);
            batches.push(batch);
        }
    }

    /// Resolves or inserts a deduplicated solid-color PBR material for dynamic props, vehicle lamps, and VFX.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuMaterialData3D>` - Frame material buffer.
    /// - `&mut HashMap<(u8, u8, u8, u8), u32>` - Deduplication cache.
    /// - `[f32; 3]` - Linear RGB color.
    /// - `f32` - Emissive glow intensity.
    ///
    /// # Returns
    ///
    /// - `u32` - Assigned material index.
    fn resolve_color_mat(
        materials: &mut Vec<GpuMaterialData3D>,
        cache: &mut HashMap<(u8, u8, u8, u8), u32>,
        rgb: [f32; 3],
        emissive: f32,
    ) -> u32 {
        let key: (u8, u8, u8, u8) = (
            (rgb[0].clamp(0.0, 1.0) * 255.0) as u8,
            (rgb[1].clamp(0.0, 1.0) * 255.0) as u8,
            (rgb[2].clamp(0.0, 1.0) * 255.0) as u8,
            (emissive.clamp(0.0, 4.0) * 60.0) as u8,
        );
        if let Some(&idx) = cache.get(&key) {
            return idx;
        }
        let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        mat.set_base_color_factor([rgb[0], rgb[1], rgb[2], 1.0]);
        mat.set_metallic_factor(0.08);
        mat.set_roughness_factor(0.45);
        if emissive > 0.05 {
            mat.set_emissive_factor([rgb[0] * emissive, rgb[1] * emissive, rgb[2] * emissive]);
        }
        mat.set_alpha_mode(AlphaMode3D::Opaque);
        let idx: u32 = materials.len() as u32;
        materials.push(mat.to_gpu_data());
        let _: Option<u32> = cache.insert(key, idx);
        idx
    }

    /// Submits a zero-copy GPU-instanced, chunk-culled PBR pass for the entire 3072m Manhattan world.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active `euv` frame render context.
    /// - `RenderWorldView<'_>` - Read-only references to city, vehicles, NPCs, combat, VFX, props, and pickups.
    /// - `CityRenderParams` - Frame viewport, camera, weather, time, quality preset, and photo-mode state.
    ///
    /// # Returns
    ///
    /// - `RenderStats` - Frame draw-batch, instance, triangle, and light telemetry.
    pub fn submit(
        &mut self,
        ctx: &mut GameRenderContext<'_>,
        world: RenderWorldView<'_>,
        params: CityRenderParams,
    ) -> RenderStats {
        let city: &CityWorld = world.get_city();
        let vehicles: &VehicleSystem = world.get_vehicles();
        let npcs: &NpcSystem = world.get_npcs();
        let combat: &CombatSystem = world.get_combat();
        let vfx: &VfxSystem = world.get_vfx();
        let cam: CameraParams = params.get_camera();
        let eye: [f32; 3] = cam.get_eye();
        let scale: f32 = ctx.scale_factor();
        let vp_w: f32 = params.get_vp_w();
        let vp_h: f32 = params.get_vp_h();
        let quality: GraphicsQuality = params.get_quality();
        let (target_w, target_h): (u32, u32) =
            resolve_render_target_dims(vp_w, vp_h, scale, quality);
        let aspect: f32 = (target_w as f32 / target_h.max(1) as f32).max(0.1);
        let eff_fov_deg: f32 = Self::effective_fov_deg(cam.get_fov_deg(), aspect);
        let view_proj: [f32; 16] = build_view_proj(
            eye,
            cam.get_forward(),
            params.get_camera_roll(),
            aspect,
            eff_fov_deg.to_radians(),
            RENDER_NEAR_PLANE,
            2400.0,
        );
        let planes: [[f32; 4]; 6] = extract_frustum_planes(&view_proj);
        let prev_vp: [f32; 16] = self.get_prev_view_proj();
        self.set_prev_view_proj(view_proj);
        self.set_last_view_proj(view_proj);
        let atmo: AtmosphereParams = compute_atmosphere(
            params.get_time_of_day(),
            params.get_weather(),
            params.get_lightning_flash(),
        );
        let filter: PhotoFilter = params.get_photo_filter();
        let night_glow: f32 = compute_night_glow(params.get_time_of_day());
        let is_night: bool = night_glow > 0.15;
        let ldx: f32 = eye[0] - self.get_cached_lights_eye()[0];
        let ldy: f32 = eye[1] - self.get_cached_lights_eye()[1];
        let ldz: f32 = eye[2] - self.get_cached_lights_eye()[2];
        let light_dist_sq: f32 = ldx * ldx + ldy * ldy + ldz * ldz;
        let light_cd: u8 = self.get_light_refresh_cd().saturating_sub(1);
        self.set_light_refresh_cd(light_cd);
        let transient_flash: bool =
            vfx.get_explosion_flash() > 0.01 || combat.get_muzzle_flash() > 0.01;
        let refresh_lights: bool = !self.get_cached_lights_valid()
            || transient_flash
            || is_night != self.get_cached_lights_night()
            || light_dist_sq > LIGHT_REFRESH_DIST_SQ
            || light_cd == 0;
        let light_cap: usize = quality.max_local_lights();
        if refresh_lights {
            let fresh_lights: Vec<GpuPackedLocalLight> = collect_city_local_lights(
                world,
                eye,
                params.get_player_pos(),
                params.get_time_of_day(),
                light_cap,
            );
            self.set_cached_lights(fresh_lights);
            self.set_cached_lights_eye(eye);
            self.set_cached_lights_night(is_night);
            self.set_cached_lights_valid(true);
            self.set_light_refresh_cd(LIGHT_REFRESH_INTERVAL);
            self.set_lights_revision(self.get_lights_revision().wrapping_add(1));
        }
        let light_count: usize = self.get_cached_lights().len();
        let mut pbr: Box<GpuPbrScenePass> = GameRenderContext::take_recycled_pbr_scene_pass();
        pbr.set_target_width(target_w);
        pbr.set_target_height(target_h);
        pbr.set_view_proj(view_proj);
        pbr.set_prev_view_proj(prev_vp);
        pbr.set_camera_pos_exposure([
            eye[0],
            eye[1],
            eye[2],
            atmo.get_exposure() * filter.exposure_scale(),
        ]);
        let sun_dir: [f32; 3] = atmo.get_sun_dir();
        pbr.set_sun_dir_fog([sun_dir[0], sun_dir[1], sun_dir[2], atmo.get_fog_density()]);
        let sun_col: [f32; 3] = filter.grade_rgb(atmo.get_sun_color());
        pbr.set_sun_color_ambient([
            sun_col[0],
            sun_col[1],
            sun_col[2],
            atmo.get_ambient_strength(),
        ]);
        let sky_h: [f32; 3] = filter.grade_rgb(atmo.get_sky_horizon());
        pbr.set_sky_horizon_tod([sky_h[0], sky_h[1], sky_h[2], atmo.get_shader_tod()]);
        let sky_z: [f32; 3] = filter.grade_rgb(atmo.get_sky_zenith());
        pbr.set_sky_zenith_agx([
            sky_z[0],
            sky_z[1],
            sky_z[2],
            params.get_tonemap().agx_uniform_flag(),
        ]);
        pbr.set_ibl_sh(atmo.get_ibl_sh());
        pbr.get_mut_local_lights().clear();
        pbr.get_mut_local_lights()
            .extend_from_slice(self.get_cached_lights());
        pbr.set_debug_view_mode(0);
        #[cfg(target_arch = "wasm32")]
        {
            if EuvGtaApp::take_gl_context_restored() {
                let (_, rebuilt_uploads): (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) =
                    build_all_pbr_assets(false);
                self.set_pending_mip_uploads(rebuilt_uploads);
                self.set_wasm_upload_cursor(0);
                self.set_wasm_upload_pass(0);
                self.set_wasm_frame_count(0);
            }
            let uploads: Vec<GpuTextureMipUpload> = self.step_staggered_mip_uploads();
            if !uploads.is_empty() {
                pbr.set_texture_uploads(uploads);
            } else {
                pbr.get_mut_texture_uploads().clear();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if !self.get_pending_mip_uploads().is_empty() {
                let uploads: Vec<GpuTextureMipUpload> = take(self.get_mut_pending_mip_uploads());
                pbr.set_texture_uploads(uploads);
            } else {
                pbr.get_mut_texture_uploads().clear();
            }
        }
        let mut frame_materials: Vec<GpuMaterialData3D> = take(pbr.get_mut_materials());
        frame_materials.clear();
        frame_materials.extend_from_slice(self.get_base_materials());
        let window_scale: f32 = 0.04 + 0.96 * night_glow;
        for mat_id in [
            MaterialId::GlassSkyscraper,
            MaterialId::ArtDecoStucco,
            MaterialId::BrickWarehouse,
            MaterialId::MarblePlaza,
        ] {
            if let Some(m) = frame_materials.get_mut(mat_id.index()) {
                let mut em: [f32; 4] = m.get_emissive_alpha_cutoff();
                em[0] *= window_scale;
                em[1] *= window_scale;
                em[2] *= window_scale;
                m.set_emissive_alpha_cutoff(em);
            }
        }
        let lamp_scale: f32 = 0.10 + 0.90 * night_glow;
        if let Some(m) = frame_materials.get_mut(MaterialId::NeonGold.index()) {
            let mut em: [f32; 4] = m.get_emissive_alpha_cutoff();
            em[0] *= lamp_scale;
            em[1] *= lamp_scale;
            em[2] *= lamp_scale;
            m.set_emissive_alpha_cutoff(em);
        }
        let wetness: f32 = atmo.get_wetness();
        for mat_id in [
            MaterialId::AsphaltRoad,
            MaterialId::AsphaltCrosswalk,
            MaterialId::SidewalkConcrete,
        ] {
            if let Some(m) = frame_materials.get_mut(mat_id.index()) {
                if wetness > 0.05 {
                    let mut p0: [f32; 4] = m.get_pbr_ior_specular();
                    p0[1] = (p0[1] * (1.0 - wetness * 0.78)).max(0.10);
                    m.set_pbr_ior_specular(p0);
                    let mut sc: [f32; 4] = m.get_specular_color_clearcoat();
                    sc[3] = (sc[3] + wetness * 0.85).min(1.0);
                    m.set_specular_color_clearcoat(sc);
                    let mut cc: [f32; 4] = m.get_clearcoat_normal_occ_trans();
                    cc[0] = 0.06;
                    m.set_clearcoat_normal_occ_trans(cc);
                } else {
                    let mut sc: [f32; 4] = m.get_specular_color_clearcoat();
                    sc[3] = 0.0;
                    m.set_specular_color_clearcoat(sc);
                }
            }
        }
        let mut color_cache: HashMap<(u8, u8, u8, u8), u32> = take(self.get_mut_color_cache());
        color_cache.clear();
        let mut inst_buckets: HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>> =
            take(self.get_mut_inst_buckets());
        for bucket in inst_buckets.values_mut() {
            bucket.clear();
        }
        let mut key_order: Vec<InstanceBatchKey> = take(self.get_mut_inst_key_order());
        key_order.clear();
        let mut frame_instances: Vec<GpuPbrInstance3D> = take(pbr.get_mut_instances());
        frame_instances.clear();
        let mut frame_batches: Vec<GpuPbrDrawBatch> = take(pbr.get_mut_draw_batches());
        frame_batches.clear();
        let mut frame_bone_matrices: Vec<[f32; 16]> = take(pbr.get_mut_bone_matrices());
        frame_bone_matrices.clear();
        let mut tri_count: usize = self.get_assets().get_static_triangles();
        let smin: [f32; 3] = self.get_assets().get_static_bounds_min();
        let sext: [f32; 3] = self.get_assets().get_static_bounds_extent();
        frame_instances.push(GpuPbrInstance3D::new(
            identity_mat4(),
            [smin[0], smin[1], smin[2], 0.0],
            [sext[0], sext[1], sext[2], 0.0],
            [0, 0, 0, 0],
        ));
        for slice in self.get_assets().get_static_slices() {
            let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
            b.set_index_start(slice.get_index_start());
            b.set_index_count(slice.get_index_count());
            b.set_base_vertex(slice.get_base_vertex());
            b.set_instance_start(0);
            b.set_instance_count(1);
            b.set_material_index(slice.get_material_index());
            b.set_pso_variant(if slice.get_is_translucent() {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_OPAQUE
            });
            b.set_sort_key(if slice.get_is_translucent() {
                (1_u64 << 60) | slice.get_material_index() as u64
            } else {
                slice.get_material_index() as u64
            });
            b.set_lod_level(0);
            frame_batches.push(b);
        }
        let dist_scale: f32 = quality.draw_distance_scale();
        let bldg_cull: f32 = BLDG_CULL_DIST * dist_scale;
        let prop_cull: f32 = PROP_CULL_DIST * dist_scale;
        let bldg_cull_sq: f32 = bldg_cull * bldg_cull;
        let prop_cull_sq: f32 = prop_cull * prop_cull;
        let (cx0, cx1, cz0, cz1): (usize, usize, usize, usize) =
            city.query_chunks_in_radius(eye[0], eye[2], bldg_cull);
        let buildings_slice: &[BuildingInstance] = city.get_buildings().as_slice();
        let props_slice: &[PropInstance] = city.get_props().as_slice();
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                let Some(chunk) = city.chunk_at(cx, cz) else {
                    continue;
                };
                if !aabb_in_frustum(chunk.get_bounds_min(), chunk.get_bounds_max(), &planes) {
                    continue;
                }
                for &bi in chunk.get_building_indices() {
                    let bldg: BuildingInstance = buildings_slice[bi];
                    let bp: [f32; 3] = bldg.get_pos();
                    let d2: f32 = (bp[0] - eye[0]).powi(2) + (bp[2] - eye[2]).powi(2);
                    if d2 > bldg_cull_sq {
                        continue;
                    }
                    let bs: [f32; 3] = bldg.get_scale();
                    let radius: f32 = (bs[0].max(bs[2]) * 0.85 + bs[1] * 0.65).max(32.0);
                    let center: [f32; 3] = [bp[0], bp[1] + bs[1] * 0.5, bp[2]];
                    if !sphere_in_frustum(center, radius, &planes) {
                        continue;
                    }
                    let lod: u8 = if d2 > 420.0 * 420.0 { 1 } else { 0 };
                    let model: [f32; 16] = trs_mat4(bp, bldg.get_yaw(), bs);
                    self.queue_prototype(
                        bldg.get_mesh(),
                        model,
                        lod,
                        &mut inst_buckets,
                        &mut tri_count,
                    );
                }
                for &pi in chunk.get_prop_indices() {
                    let prop: PropInstance = props_slice[pi];
                    let pp: [f32; 3] = prop.get_pos();
                    let d2: f32 = (pp[0] - eye[0]).powi(2) + (pp[2] - eye[2]).powi(2);
                    if d2 > prop_cull_sq {
                        continue;
                    }
                    let ps: f32 = prop.get_scale();
                    if !sphere_in_frustum([pp[0], pp[1] + 5.0 * ps, pp[2]], 12.0 * ps, &planes) {
                        continue;
                    }
                    let model: [f32; 16] = trs_mat4(pp, prop.get_yaw(), [ps; 3]);
                    self.queue_prototype(
                        prop.get_mesh(),
                        model,
                        0,
                        &mut inst_buckets,
                        &mut tri_count,
                    );
                }
            }
        }
        let sig_green_mat: u32 = Self::resolve_color_mat(
            &mut frame_materials,
            &mut color_cache,
            TRAFFIC_SIGNAL_GREEN_RGB,
            TRAFFIC_SIGNAL_EMISSIVE,
        );
        let sig_red_mat: u32 = Self::resolve_color_mat(
            &mut frame_materials,
            &mut color_cache,
            TRAFFIC_SIGNAL_RED_RGB,
            TRAFFIC_SIGNAL_EMISSIVE,
        );
        for sig in city.get_traffic_signals() {
            let sp: [f32; 3] = sig.get_pos();
            let d2: f32 = (sp[0] - eye[0]).powi(2) + (sp[2] - eye[2]).powi(2);
            if d2 > prop_cull_sq || !sphere_in_frustum([sp[0], sp[1] + 5.4, sp[2]], 6.5, &planes) {
                continue;
            }
            let green: bool =
                CityWorld::is_green_for_axis(params.get_anim_time(), sig.get_axis_x_green_phase());
            let bulb_mat: u32 = if green { sig_green_mat } else { sig_red_mat };
            let sy: f32 = sig.get_yaw().sin();
            let cy: f32 = sig.get_yaw().cos();
            let bx: f32 = sp[0] + cy * 3.5;
            let bz: f32 = sp[2] - sy * 3.5;
            let bm: [f32; 16] = trs_mat4([bx, sp[1] + 5.38, bz], sig.get_yaw(), [0.42, 0.42, 0.42]);
            self.queue_box(bm, bulb_mat, false, &mut inst_buckets, &mut tri_count);
        }
        let sp_cull: f32 = STREET_PROP_CULL_DIST * dist_scale;
        let sp_cull_sq: f32 = sp_cull * sp_cull;
        for sp in world.get_street_props() {
            if sp.get_exploded() {
                continue;
            }
            let p: [f32; 3] = sp.get_pos();
            let d2: f32 = (p[0] - eye[0]).powi(2) + (p[2] - eye[2]).powi(2);
            if d2 > sp_cull_sq || !sphere_in_frustum(p, 6.0, &planes) {
                continue;
            }
            if sp.get_kind() == StreetPropKind::FuelBarrel {
                let m: [f32; 16] = yaw_pitch_roll_mat4(p, sp.get_rot_y(), sp.get_tilt(), 0.0, 1.0);
                self.queue_prototype(
                    MeshAssetId::FuelBarrel,
                    m,
                    0,
                    &mut inst_buckets,
                    &mut tri_count,
                );
            } else {
                let col: [f32; 4] = sp.get_color();
                let mat: u32 = Self::resolve_color_mat(
                    &mut frame_materials,
                    &mut color_cache,
                    [col[0], col[1], col[2]],
                    0.0,
                );
                let s: [f32; 3] = sp.get_scale();
                let m: [f32; 16] = yaw_pitch_roll_mat4(p, sp.get_rot_y(), sp.get_tilt(), 0.0, 1.0);
                let sm: [f32; 16] = mat4_mul(m, trs_mat4([0.0; 3], 0.0, s));
                self.queue_box(sm, mat, false, &mut inst_buckets, &mut tri_count);
            }
        }
        let bob_t: f32 = params.get_anim_time();
        for pickup in world.get_pickups() {
            if !pickup.get_active() {
                continue;
            }
            let pp: [f32; 3] = pickup.get_pos();
            let d2: f32 = (pp[0] - eye[0]).powi(2) + (pp[2] - eye[2]).powi(2);
            if d2 > sp_cull_sq || !sphere_in_frustum(pp, 3.0, &planes) {
                continue;
            }
            let hover_y: f32 = pp[1] + 0.85 + (bob_t * 3.0 + pp[0] * 0.1).sin() * 0.22;
            let crate_m: [f32; 16] = trs_mat4([pp[0], hover_y, pp[2]], bob_t * 1.9, [0.78; 3]);
            self.queue_prototype(
                MeshAssetId::PickupCrate,
                crate_m,
                0,
                &mut inst_buckets,
                &mut tri_count,
            );
            let ring_rgb: [f32; 3] = match pickup.get_kind() {
                PickupKind::Health => [0.22, 0.72, 0.38],
                PickupKind::Armor => [0.32, 0.56, 0.82],
                PickupKind::Cash => [0.92, 0.78, 0.36],
                PickupKind::Nitro => [0.95, 0.82, 0.48],
            };
            let ring_mat: u32 =
                Self::resolve_color_mat(&mut frame_materials, &mut color_cache, ring_rgb, 1.25);
            let ring_m: [f32; 16] =
                trs_mat4([pp[0], pp[1] + 0.12, pp[2]], -bob_t, [1.25, 0.08, 1.25]);
            self.queue_box(ring_m, ring_mat, false, &mut inst_buckets, &mut tri_count);
        }
        let veh_cull: f32 = VEHICLE_CULL_DIST * dist_scale;
        let veh_wheel_lod: f32 = VEHICLE_WHEEL_LOD_DIST * dist_scale;
        let veh_cull_sq: f32 = veh_cull * veh_cull;
        let veh_wheel_lod_sq: f32 = veh_wheel_lod * veh_wheel_lod;
        let headlamps_on: bool = is_night || params.get_weather().is_raining();
        for v in vehicles.get_vehicles() {
            let vp: [f32; 3] = v.get_pos();
            let d2: f32 = (vp[0] - eye[0]).powi(2) + (vp[2] - eye[2]).powi(2);
            if d2 > veh_cull_sq || !sphere_in_frustum([vp[0], vp[1] + 1.2, vp[2]], 7.5, &planes) {
                continue;
            }
            self.queue_vehicle(
                (v, d2 <= veh_wheel_lod_sq, headlamps_on),
                &mut frame_materials,
                &mut color_cache,
                &mut inst_buckets,
                &mut tri_count,
            );
        }
        let npc_cull: f32 = NPC_CULL_DIST * dist_scale;
        let npc_rig_lod: f32 = NPC_FULL_RIG_LOD_DIST * dist_scale;
        let npc_cull_sq: f32 = npc_cull * npc_cull;
        let npc_rig_lod_sq: f32 = npc_rig_lod * npc_rig_lod;
        for p in npcs.get_peds() {
            if !p.get_alive() && p.get_ragdoll_timer() <= 0.0 {
                continue;
            }
            let pp: [f32; 3] = p.get_pos();
            let d2: f32 = (pp[0] - eye[0]).powi(2) + (pp[2] - eye[2]).powi(2);
            if d2 > npc_cull_sq || !sphere_in_frustum([pp[0], pp[1] + 1.0, pp[2]], 2.8, &planes) {
                continue;
            }
            let char_mesh: MeshAssetId = match p.get_role() {
                PedRole::Officer | PedRole::Swat => MeshAssetId::CharPolice,
                PedRole::BountyTarget | PedRole::Raider => MeshAssetId::CharTrevor,
                PedRole::Civilian => MeshAssetId::CharCivilian,
            };
            let ragdoll: bool = p.get_ragdoll_timer() > 0.0;
            if d2 <= npc_rig_lod_sq {
                let mut character_frame: CharacterFrameBuffers<'_> = CharacterFrameBuffers::new(
                    &mut frame_bone_matrices,
                    &mut frame_instances,
                    &mut frame_batches,
                    &mut tri_count,
                );
                self.emit_blender_character(
                    char_mesh,
                    (pp, [p.get_yaw(), p.get_walk_phase()]),
                    (p.get_role() != PedRole::Civilian, ragdoll),
                    &mut character_frame,
                    &mut inst_buckets,
                );
            } else {
                let torso_m: [f32; 16] = yaw_pitch_roll_mat4(
                    pp,
                    p.get_yaw(),
                    if ragdoll { FRAC_PI_2 } else { 0.0 },
                    0.0,
                    1.0,
                );
                self.queue_prototype(char_mesh, torso_m, 1, &mut inst_buckets, &mut tri_count);
            }
        }
        if params.get_draw_player_body() {
            let hero_mesh: MeshAssetId = match params.get_player_protagonist() {
                Protagonist::Michael => MeshAssetId::CharMichael,
                Protagonist::Franklin => MeshAssetId::CharFranklin,
                Protagonist::Trevor => MeshAssetId::CharTrevor,
            };
            let mut character_frame: CharacterFrameBuffers<'_> = CharacterFrameBuffers::new(
                &mut frame_bone_matrices,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
            self.emit_blender_character(
                hero_mesh,
                (
                    params.get_player_pos(),
                    [params.get_player_yaw(), params.get_player_walk_cycle()],
                ),
                (true, false),
                &mut character_frame,
                &mut inst_buckets,
            );
        }
        let svc_ring_mat: u32 = Self::resolve_color_mat(
            &mut frame_materials,
            &mut color_cache,
            SERVICE_RING_RGB,
            SERVICE_RING_EMISSIVE,
        );
        for svc in city.get_services() {
            let sp: [f32; 3] = svc.get_pos();
            let d2: f32 = (sp[0] - eye[0]).powi(2) + (sp[2] - eye[2]).powi(2);
            if d2 > prop_cull_sq {
                continue;
            }
            let pulse: f32 = 1.0 + (params.get_anim_time() * 2.4).sin() * 0.10;
            let ring: [f32; 16] = trs_mat4(
                [sp[0], sp[1] + 0.08, sp[2]],
                params.get_anim_time() * 0.4,
                [2.2 * pulse, 0.06, 2.2 * pulse],
            );
            self.queue_box(ring, svc_ring_mat, false, &mut inst_buckets, &mut tri_count);
        }
        if let Some(mission) = params.get_active_mission() {
            let tp: [f32; 3] = mission.get_target_pos();
            let pulse: f32 = 1.0 + (params.get_anim_time() * 2.2).sin() * 0.08;
            let beacon_mat: u32 = Self::resolve_color_mat(
                &mut frame_materials,
                &mut color_cache,
                MISSION_BEACON_RGB,
                MISSION_BEACON_EMISSIVE,
            );
            let pylon: [f32; 16] = trs_mat4(
                [tp[0], tp[1] + 14.0, tp[2]],
                params.get_anim_time() * 0.6,
                [0.42, 28.0, 0.42],
            );
            let ground_ring: [f32; 16] = trs_mat4(
                [tp[0], tp[1] + 0.10, tp[2]],
                params.get_anim_time() * 0.5,
                [2.2 * pulse, 0.08, 2.2 * pulse],
            );
            self.queue_box(pylon, beacon_mat, false, &mut inst_buckets, &mut tri_count);
            self.queue_box(
                ground_ring,
                beacon_mat,
                false,
                &mut inst_buckets,
                &mut tri_count,
            );
        }
        if let Some(wp) = params.get_custom_waypoint() {
            let wp_mat: u32 = Self::resolve_color_mat(
                &mut frame_materials,
                &mut color_cache,
                WAYPOINT_BEACON_RGB,
                WAYPOINT_BEACON_EMISSIVE,
            );
            let pylon: [f32; 16] = trs_mat4(
                [wp[0], 16.0, wp[1]],
                -params.get_anim_time() * 0.5,
                [0.36, 32.0, 0.36],
            );
            let ground_ring: [f32; 16] = trs_mat4(
                [wp[0], 0.10, wp[1]],
                -params.get_anim_time() * 0.5,
                [1.8, 0.08, 1.8],
            );
            self.queue_box(pylon, wp_mat, false, &mut inst_buckets, &mut tri_count);
            self.queue_box(
                ground_ring,
                wp_mat,
                false,
                &mut inst_buckets,
                &mut tri_count,
            );
        }
        let proj_mat: u32 = Self::resolve_color_mat(
            &mut frame_materials,
            &mut color_cache,
            TRACER_WARM_RGB,
            TRACER_WARM_EMISSIVE,
        );
        for proj in combat.get_projectiles() {
            let sz: f32 = if proj.get_explosive() { 0.45 } else { 0.18 };
            let m: [f32; 16] = trs_mat4(proj.get_pos(), 0.0, [sz, sz, sz * 2.2]);
            self.queue_box(m, proj_mat, false, &mut inst_buckets, &mut tri_count);
        }
        for pt in vfx.get_particles() {
            let frac: f32 = (1.0 - pt.get_age() / pt.get_lifetime().max(0.01)).clamp(0.0, 1.0);
            let s: f32 = pt.get_size() * (0.4 + frac * 0.8);
            let pmat: u32 = Self::resolve_color_mat(
                &mut frame_materials,
                &mut color_cache,
                pt.get_color(),
                1.2 * frac,
            );
            let m: [f32; 16] = trs_mat4(pt.get_pos(), pt.get_age() * 3.0, [s, s, s]);
            self.queue_box(m, pmat, false, &mut inst_buckets, &mut tri_count);
        }
        let rain_intensity: f32 = params.get_weather().rain_intensity();
        if rain_intensity > 0.05 {
            let rain_mat: u32 = Self::resolve_color_mat(
                &mut frame_materials,
                &mut color_cache,
                RAIN_STREAK_RGB,
                RAIN_STREAK_EMISSIVE,
            );
            let count: usize = (rain_intensity * 90.0 * quality.rain_density_scale()) as usize;
            let t: f32 = params.get_anim_time();
            for i in 0..count {
                let fi: f32 = i as f32;
                let rx: f32 = eye[0] + ((fi * 17.3).sin()) * 26.0;
                let rz: f32 = eye[2] + ((fi * 31.7).cos()) * 26.0;
                let fall: f32 = (t * 28.0 + fi * 3.9) % 24.0;
                let ry: f32 = eye[1] + 16.0 - fall;
                let rm: [f32; 16] = trs_mat4([rx, ry, rz], 0.0, [0.025, 0.95, 0.025]);
                self.queue_box(rm, rain_mat, false, &mut inst_buckets, &mut tri_count);
            }
        }
        for (key, list) in &inst_buckets {
            if !list.is_empty() {
                key_order.push(*key);
            }
        }
        key_order.sort_unstable_by_key(|k: &InstanceBatchKey| k.sort_key());
        for key in &key_order {
            if let Some(list) = inst_buckets.get(key) {
                let inst_start: u32 = frame_instances.len() as u32;
                let inst_count: u32 = list.len() as u32;
                frame_instances.extend_from_slice(list);
                let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
                b.set_base_vertex(key.get_base_vertex());
                b.set_index_start(key.get_index_start());
                b.set_index_count(key.get_index_count());
                b.set_instance_start(inst_start);
                b.set_instance_count(inst_count);
                b.set_material_index(key.get_material_index());
                b.set_pso_variant(key.get_pso_variant());
                b.set_lod_level(key.get_lod_level());
                b.set_sort_key(key.sort_key());
                frame_batches.push(b);
            }
        }
        self.set_color_cache(color_cache);
        self.set_inst_buckets(inst_buckets);
        self.set_inst_key_order(key_order);
        frame_batches.sort_unstable_by_key(|b: &GpuPbrDrawBatch| b.get_sort_key());
        let batch_count: usize = frame_batches.len();
        let inst_count: usize = frame_instances.len();
        self.set_materials_revision(self.get_materials_revision().wrapping_add(1));
        pbr.set_materials_revision(self.get_materials_revision());
        pbr.set_lights_revision(self.get_lights_revision());
        pbr.set_tables_revision_valid(true);
        pbr.set_materials(frame_materials);
        pbr.set_instances(frame_instances);
        pbr.set_draw_batches(frame_batches);
        pbr.set_bone_matrices(frame_bone_matrices);
        pbr.set_mesh_buffer(Arc::clone(self.get_assets().get_gpu_buffer()));
        ctx.submit_gpu_scene_pass(
            Rect::new(0.0, 0.0, vp_w, vp_h),
            DirectGpuScenePass::PbrScene(pbr),
        );
        RenderStats::new(tri_count, batch_count, inst_count, light_count)
    }

    /// Queues a multi-part vehicle chassis, 2/4/6 animated alloy wheels, headlights, brake/reverse lamps, and sirens/rotors.
    ///
    /// # Arguments
    ///
    /// - `(&Vehicle, bool, bool)` - Vehicle, whether to emit wheels (LOD), and whether night/rain headlamps are active.
    /// - `&mut Vec<GpuMaterialData3D>` - Frame material buffer.
    /// - `&mut HashMap<(u8, u8, u8, u8), u32>` - Color material cache.
    /// - `&mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>` - Frame instancing buckets.
    /// - `&mut usize` - Running triangle count.
    fn queue_vehicle(
        &self,
        spec: (&Vehicle, bool, bool),
        materials: &mut Vec<GpuMaterialData3D>,
        cache: &mut HashMap<(u8, u8, u8, u8), u32>,
        buckets: &mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>,
        tri_count: &mut usize,
    ) {
        let (v, draw_wheels, headlamps_on): (&Vehicle, bool, bool) = spec;
        let vp: [f32; 3] = v.get_pos();
        let kind: VehicleKind = v.get_kind();
        let body_pos: [f32; 3] = [vp[0], vp[1] + v.get_suspension_offset(), vp[2]];
        let body_model: [f32; 16] =
            yaw_pitch_roll_mat4(body_pos, v.get_yaw(), v.get_pitch(), v.get_roll(), 1.0);
        self.queue_prototype(kind.prototype(), body_model, 0, buckets, tri_count);
        if draw_wheels && kind.has_wheels() {
            let base_model: [f32; 16] =
                yaw_pitch_roll_mat4(vp, v.get_yaw(), v.get_pitch(), v.get_roll(), 1.0);
            let hubs: &[[f32; 3]] = kind.wheel_hubs_slice();
            let rad: f32 = kind.wheel_radius();
            let spin: f32 = v.get_wheel_spin();
            let steer: f32 = v.get_wheel_steer();
            for (wi, hub) in hubs.iter().enumerate() {
                let st: f32 = if kind.is_steered_wheel(wi) {
                    steer
                } else {
                    0.0
                };
                let local_m: [f32; 16] = wheel_local_mat4(*hub, st, spin, rad);
                let world_m: [f32; 16] = mat4_mul(base_model, local_m);
                self.queue_prototype(MeshAssetId::AlloyWheel, world_m, 0, buckets, tri_count);
            }
        }
        if !v.get_destroyed() && kind.has_wheels() && draw_wheels {
            let (hx, hz): (f32, f32) = kind.half_extents();
            let lamp_y: f32 = if kind.is_six_wheeler() { 1.12 } else { 0.72 };
            let lamp_x: f32 = if kind.is_motorcycle() { 0.0 } else { hx * 0.62 };
            if headlamps_on {
                let head_mat: u32 = Self::resolve_color_mat(
                    materials,
                    cache,
                    HEADLIGHT_LED_RGB,
                    HEADLIGHT_LED_EMISSIVE,
                );
                let head_local_l: [f32; 16] =
                    trs_mat4([-lamp_x, lamp_y, hz + 0.04], 0.0, [0.34, 0.14, 0.10]);
                self.queue_box(
                    mat4_mul(body_model, head_local_l),
                    head_mat,
                    false,
                    buckets,
                    tri_count,
                );
                if !kind.is_motorcycle() {
                    let head_local_r: [f32; 16] =
                        trs_mat4([lamp_x, lamp_y, hz + 0.04], 0.0, [0.34, 0.14, 0.10]);
                    self.queue_box(
                        mat4_mul(body_model, head_local_r),
                        head_mat,
                        false,
                        buckets,
                        tri_count,
                    );
                }
            }
            if headlamps_on || v.get_braking() {
                let brake_em: f32 = if v.get_braking() {
                    TAILLIGHT_BRAKE_EMISSIVE
                } else {
                    TAILLIGHT_IDLE_EMISSIVE
                };
                let tail_mat: u32 =
                    Self::resolve_color_mat(materials, cache, TAILLIGHT_CRIMSON_RGB, brake_em);
                let tail_local_l: [f32; 16] = trs_mat4(
                    [-lamp_x, lamp_y + 0.06, -hz - 0.04],
                    0.0,
                    [0.36, 0.12, 0.09],
                );
                self.queue_box(
                    mat4_mul(body_model, tail_local_l),
                    tail_mat,
                    false,
                    buckets,
                    tri_count,
                );
                if !kind.is_motorcycle() {
                    let tail_local_r: [f32; 16] =
                        trs_mat4([lamp_x, lamp_y + 0.06, -hz - 0.04], 0.0, [0.36, 0.12, 0.09]);
                    self.queue_box(
                        mat4_mul(body_model, tail_local_r),
                        tail_mat,
                        false,
                        buckets,
                        tri_count,
                    );
                }
            }
            if v.get_reversing() {
                let rev_mat: u32 =
                    Self::resolve_color_mat(materials, cache, HEADLIGHT_LED_RGB, 2.4);
                let rev_local: [f32; 16] =
                    trs_mat4([0.0, lamp_y - 0.04, -hz - 0.05], 0.0, [0.42, 0.10, 0.08]);
                self.queue_box(
                    mat4_mul(body_model, rev_local),
                    rev_mat,
                    false,
                    buckets,
                    tri_count,
                );
            }
        }
        if kind == VehicleKind::Police {
            let flash_red: bool = v.get_siren_on() && v.get_siren_phase().sin() >= 0.0;
            let bar_col: [f32; 3] = if !v.get_siren_on() {
                [0.22, 0.38, 0.62]
            } else if flash_red {
                [0.92, 0.14, 0.12]
            } else {
                [0.14, 0.38, 0.92]
            };
            let bar_mat: u32 = Self::resolve_color_mat(
                materials,
                cache,
                bar_col,
                if v.get_siren_on() { 2.8 } else { 0.15 },
            );
            let bar_m: [f32; 16] =
                trs_mat4([vp[0], vp[1] + 1.58, vp[2]], v.get_yaw(), [1.1, 0.16, 0.28]);
            self.queue_box(bar_m, bar_mat, false, buckets, tri_count);
        } else if kind == VehicleKind::Helicopter {
            let blade_mat: u32 = MaterialId::RubberTire.index() as u32;
            let mast_top: [f32; 3] = [vp[0], vp[1] + 2.92, vp[2]];
            for bi in 0..5_usize {
                let ang: f32 = v.get_yaw() + v.get_rotor_angle() + (bi as f32) * (TAU / 5.0);
                let bx: f32 = mast_top[0] + ang.sin() * 2.65;
                let bz: f32 = mast_top[2] + ang.cos() * 2.65;
                let bm: [f32; 16] = trs_mat4([bx, mast_top[1], bz], ang, [0.22, 0.04, 5.2]);
                self.queue_box(bm, blade_mat, false, buckets, tri_count);
            }
        }
        let _: u32 = ENTITY_MAT_INDEX;
    }

    /// Emits one unified full-body character using its imported GPU-skinned humanoid rig.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Blender character prototype (`CharMichael`, `CharFranklin`, `CharTrevor`, `CharPolice`, `CharCivilian`).
    /// - `([f32; 3], [f32; 2])` - `(foot_position, [yaw, walk_phase])`.
    /// - `(bool, bool)` - `(armed, ragdoll)` character combat and physics flags.
    /// - `&mut CharacterFrameBuffers<'_>` - Frame-local instance, draw, and skinning buffers.
    /// - `&mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>` - Frame instancing buckets for fallback/weapons.
    fn emit_blender_character(
        &self,
        char_mesh: MeshAssetId,
        pose: ([f32; 3], [f32; 2]),
        flags: (bool, bool),
        frame: &mut CharacterFrameBuffers<'_>,
        buckets: &mut HashMap<InstanceBatchKey, Vec<GpuPbrInstance3D>>,
    ) {
        let (armed, ragdoll): (bool, bool) = flags;
        let (pos, anim): ([f32; 3], [f32; 2]) = pose;
        let yaw: f32 = anim[0];
        let phase: f32 = anim[1];
        let s_ph: f32 = phase.sin();
        let bob: f32 = if ragdoll { 0.18 } else { s_ph.abs() * 0.04 };
        let pitch: f32 = if ragdoll { FRAC_PI_2 } else { 0.0 };
        let roll: f32 = if ragdoll { 0.0 } else { s_ph * 0.03 };
        let root_m: [f32; 16] =
            yaw_pitch_roll_mat4([pos[0], pos[1] + bob, pos[2]], yaw, pitch, roll, 1.0);
        let proto: &MeshPrototype = self.get_assets().prototype(char_mesh);
        let Some(rig) = proto.try_get_skeleton() else {
            self.queue_prototype(char_mesh, root_m, 0, buckets, frame.tri_count);
            return;
        };
        if frame.bone_matrices.len().saturating_add(rig.joint_count()) > SKIN_MAX_BONES {
            self.queue_prototype(char_mesh, root_m, 0, buckets, frame.tri_count);
            return;
        }
        let params: CharacterPoseParams = CharacterPoseParams::new(phase, 1.0, armed, ragdoll, 0.0);
        let evaluated: EvaluatedSkeletonPose = rig.evaluate_pose(&params);
        let bone_offset: u32 = frame.bone_matrices.len() as u32;
        frame
            .bone_matrices
            .extend_from_slice(evaluated.get_skin_matrices());
        self.emit_skinned_prototype(
            char_mesh,
            root_m,
            bone_offset,
            frame.instances,
            frame.batches,
            frame.tri_count,
        );
        if armed
            && !ragdoll
            && let Some(hand_m) = rig.joint_world_matrix(&evaluated, HumanoidBone::HandR, root_m)
        {
            let gun_local: [f32; 16] = trs_mat4([0.0, 0.0, 0.0], 0.0, [0.06, 0.09, 0.52]);
            let gun_world: [f32; 16] = mat4_mul(hand_m, gun_local);
            self.queue_box(
                gun_world,
                MaterialId::ChromeAlloy.index() as u32,
                false,
                buckets,
                frame.tri_count,
            );
        }
    }
}
