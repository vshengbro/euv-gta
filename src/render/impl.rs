use super::*;

/// Inherent implementation of [`GpuCityRenderer`].
impl GpuCityRenderer {
    /// Synthesizes all 24 512x512 seamless PBR materials and loads all 23 Blender 5.3.0 GLB assets.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - Generated 3072m Vice Coast city world.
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
            color_cache: HashMap::with_capacity(64),
            cached_lights: Vec::with_capacity(MAX_GPU_LOCAL_LIGHTS),
            cached_lights_eye: [0.0; 3],
            cached_lights_night: false,
            cached_lights_valid: false,
            light_refresh_cd: 0,
        }
    }

    /// Emits a prototype mesh instance using its baked sub-mesh material slices.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Resident mesh prototype.
    /// - `[f32; 16]` - Column-major 4x4 world transform.
    /// - `&mut Vec<GpuPbrInstance3D>` - Frame instance list.
    /// - `&mut Vec<GpuPbrDrawBatch>` - Frame draw batch list.
    /// - `&mut usize` - Running triangle count accumulator.
    fn emit_prototype(
        &self,
        id: MeshAssetId,
        model: [f32; 16],
        instances: &mut Vec<GpuPbrInstance3D>,
        batches: &mut Vec<GpuPbrDrawBatch>,
        tri_count: &mut usize,
    ) {
        let proto: &MeshPrototype = self.get_assets().prototype(id);
        let bmin: [f32; 3] = proto.get_bounds_min();
        let bext: [f32; 3] = proto.get_bounds_extent();
        let inst_idx: u32 = instances.len() as u32;
        instances.push(GpuPbrInstance3D::new(
            model,
            [bmin[0], bmin[1], bmin[2], 0.0],
            [bext[0], bext[1], bext[2], 0.0],
            [0, 0, 0, 0],
        ));
        *tri_count += proto.get_triangle_count();
        for slice in proto.get_slices() {
            let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
            b.set_index_start(slice.get_index_start());
            b.set_index_count(slice.get_index_count());
            b.set_base_vertex(slice.get_base_vertex());
            b.set_instance_start(inst_idx);
            b.set_instance_count(1);
            b.set_material_index(slice.get_material_index());
            let pso: u8 = if slice.get_is_translucent() {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_OPAQUE
            };
            b.set_pso_variant(pso);
            b.set_sort_key(if slice.get_is_translucent() {
                (1_u64 << 60) | slice.get_material_index() as u64
            } else {
                slice.get_material_index() as u64
            });
            b.set_lod_level(0);
            batches.push(b);
        }
    }

    /// Emits a prototype using the GPU skinning pipeline and an offset into the frame bone palette.
    ///
    /// # Arguments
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

    /// Emits a colored unit box instance using a cached solid-color PBR material.
    ///
    /// # Arguments
    ///
    /// - `[f32; 16]` - World transform matrix.
    /// - `u32` - Material index.
    /// - `bool` - Whether alpha-blended translucency sorting is required.
    /// - `&mut Vec<GpuPbrInstance3D>` - Frame instance list.
    /// - `&mut Vec<GpuPbrDrawBatch>` - Frame draw batch list.
    /// - `&mut usize` - Running triangle count accumulator.
    fn emit_box(
        &self,
        model: [f32; 16],
        mat_idx: u32,
        translucent: bool,
        instances: &mut Vec<GpuPbrInstance3D>,
        batches: &mut Vec<GpuPbrDrawBatch>,
        tri_count: &mut usize,
    ) {
        let proto: &MeshPrototype = self.get_assets().prototype(MeshAssetId::UnitBox);
        let bmin: [f32; 3] = proto.get_bounds_min();
        let bext: [f32; 3] = proto.get_bounds_extent();
        let inst_idx: u32 = instances.len() as u32;
        instances.push(GpuPbrInstance3D::new(
            model,
            [bmin[0], bmin[1], bmin[2], 0.0],
            [bext[0], bext[1], bext[2], 0.0],
            [0, 0, 0, 0],
        ));
        *tri_count += 12;
        if let Some(slice) = proto.get_slices().first() {
            let mut b: GpuPbrDrawBatch = GpuPbrDrawBatch::default();
            b.set_index_start(slice.get_index_start());
            b.set_index_count(slice.get_index_count());
            b.set_base_vertex(slice.get_base_vertex());
            b.set_instance_start(inst_idx);
            b.set_instance_count(1);
            b.set_material_index(mat_idx);
            b.set_pso_variant(if translucent {
                PBR_PSO_VARIANT_ALPHA_BLEND
            } else {
                PBR_PSO_VARIANT_OPAQUE
            });
            b.set_sort_key(if translucent {
                (1_u64 << 60) | mat_idx as u64
            } else {
                mat_idx as u64
            });
            b.set_lod_level(0);
            batches.push(b);
        }
    }

    /// Resolves or inserts a deduplicated solid-color PBR material for dynamic props and VFX.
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

    /// Submits a zero-copy 1:1 Retina hardware Metal PBR pass for the entire 3072m Vice Coast world.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active `euv` frame render context.
    /// - `RenderWorldView<'_>` - Read-only references to city, vehicles, NPCs, combat, VFX, and street props.
    /// - `CityRenderParams` - Frame viewport, camera, weather, time, and mission state.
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
        let (target_w, target_h): (u32, u32) = resolve_render_target_dims(vp_w, vp_h, scale);
        let aspect: f32 = (target_w as f32 / target_h.max(1) as f32).max(0.1);
        let view_proj: [f32; 16] = build_view_proj(
            eye,
            cam.get_forward(),
            aspect,
            cam.get_fov_deg().clamp(55.0, 96.0).to_radians(),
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
        let is_night: bool = !(0.24..=0.69).contains(&params.get_time_of_day());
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
        let is_mobile_vp: bool =
            cfg!(any(target_os = "ios", target_os = "android")) || vp_w.min(vp_h) < 600.0;
        if refresh_lights {
            let mut fresh_lights: Vec<GpuPackedLocalLight> = collect_city_local_lights(
                city,
                vehicles,
                combat,
                vfx,
                eye,
                params.get_player_pos(),
                params.get_time_of_day(),
            );
            if is_mobile_vp && fresh_lights.len() > MOBILE_MAX_LOCAL_LIGHTS {
                fresh_lights.truncate(MOBILE_MAX_LOCAL_LIGHTS);
            }
            self.set_cached_lights(fresh_lights);
            self.set_cached_lights_eye(eye);
            self.set_cached_lights_night(is_night);
            self.set_cached_lights_valid(true);
            self.set_light_refresh_cd(LIGHT_REFRESH_INTERVAL);
        }
        let light_count: usize = self.get_cached_lights().len();
        let mut pbr: Box<GpuPbrScenePass> = GameRenderContext::take_recycled_pbr_scene_pass();
        pbr.set_target_width(target_w);
        pbr.set_target_height(target_h);
        pbr.set_view_proj(view_proj);
        pbr.set_prev_view_proj(prev_vp);
        pbr.set_camera_pos_exposure([eye[0], eye[1], eye[2], atmo.get_exposure()]);
        let sun_dir: [f32; 3] = atmo.get_sun_dir();
        pbr.set_sun_dir_fog([sun_dir[0], sun_dir[1], sun_dir[2], atmo.get_fog_density()]);
        let sun_col: [f32; 3] = atmo.get_sun_color();
        pbr.set_sun_color_ambient([
            sun_col[0],
            sun_col[1],
            sun_col[2],
            atmo.get_ambient_strength(),
        ]);
        let sky_h: [f32; 3] = atmo.get_sky_horizon();
        pbr.set_sky_horizon_tod([sky_h[0], sky_h[1], sky_h[2], params.get_time_of_day()]);
        let sky_z: [f32; 3] = atmo.get_sky_zenith();
        pbr.set_sky_zenith_agx([sky_z[0], sky_z[1], sky_z[2], 1.0]);
        pbr.set_ibl_sh(atmo.get_ibl_sh());
        pbr.get_mut_local_lights().clear();
        pbr.get_mut_local_lights()
            .extend_from_slice(self.get_cached_lights());
        pbr.set_debug_view_mode(0);
        if !self.get_pending_mip_uploads().is_empty() {
            let uploads: Vec<GpuTextureMipUpload> = take(self.get_mut_pending_mip_uploads());
            pbr.set_texture_uploads(uploads);
        } else {
            pbr.get_mut_texture_uploads().clear();
        }
        let mut frame_materials: Vec<GpuMaterialData3D> = take(pbr.get_mut_materials());
        frame_materials.clear();
        frame_materials.extend_from_slice(self.get_base_materials());
        let wetness: f32 = atmo.get_wetness();
        if wetness > 0.05 {
            for mat_id in [
                MaterialId::AsphaltRoad,
                MaterialId::AsphaltCrosswalk,
                MaterialId::SidewalkConcrete,
            ] {
                if let Some(m) = frame_materials.get_mut(mat_id.index()) {
                    let mut p0: [f32; 4] = m.get_pbr_ior_specular();
                    p0[1] = (p0[1] * (1.0 - wetness * 0.78)).max(0.10);
                    m.set_pbr_ior_specular(p0);
                    let mut sc: [f32; 4] = m.get_specular_color_clearcoat();
                    sc[3] = (sc[3] + wetness * 0.85).min(1.0);
                    m.set_specular_color_clearcoat(sc);
                    let mut cc: [f32; 4] = m.get_clearcoat_normal_occ_trans();
                    cc[0] = 0.06;
                    m.set_clearcoat_normal_occ_trans(cc);
                }
            }
        }
        let mut color_cache: HashMap<(u8, u8, u8, u8), u32> = take(self.get_mut_color_cache());
        color_cache.clear();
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
        let bldg_cull: f32 = if is_mobile_vp {
            MOBILE_BLDG_CULL_DIST
        } else {
            BLDG_CULL_DIST
        };
        let bldg_cull_sq: f32 = bldg_cull * bldg_cull;
        for bldg in city.get_buildings() {
            let bp: [f32; 3] = bldg.get_pos();
            let d2: f32 = (bp[0] - eye[0]).powi(2) + (bp[2] - eye[2]).powi(2);
            if d2 > bldg_cull_sq {
                continue;
            }
            let bs: [f32; 3] = bldg.get_scale();
            let radius: f32 = (bs[0].max(bs[2]) * 24.0 + bs[1] * 26.0).max(32.0);
            let center: [f32; 3] = [bp[0], bp[1] + bs[1] * 14.0, bp[2]];
            if !sphere_in_frustum(center, radius, &planes) {
                continue;
            }
            let model: [f32; 16] = trs_mat4(bp, bldg.get_yaw(), bs);
            self.emit_prototype(
                bldg.get_mesh(),
                model,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let prop_cull: f32 = if is_mobile_vp {
            MOBILE_PROP_CULL_DIST
        } else {
            PROP_CULL_DIST
        };
        let prop_cull_sq: f32 = prop_cull * prop_cull;
        for prop in city.get_props() {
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
            self.emit_prototype(
                prop.get_mesh(),
                model,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let sp_cull: f32 = if is_mobile_vp {
            MOBILE_STREET_PROP_CULL_DIST
        } else {
            STREET_PROP_CULL_DIST
        };
        let sp_cull_sq: f32 = sp_cull * sp_cull;
        for sp in world.get_street_props() {
            let p: [f32; 3] = sp.get_pos();
            let d2: f32 = (p[0] - eye[0]).powi(2) + (p[2] - eye[2]).powi(2);
            if d2 > sp_cull_sq || !sphere_in_frustum(p, 6.0, &planes) {
                continue;
            }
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
            self.emit_box(
                sm,
                mat,
                false,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let veh_cull: f32 = if is_mobile_vp {
            MOBILE_VEHICLE_CULL_DIST
        } else {
            VEHICLE_CULL_DIST
        };
        let veh_wheel_lod: f32 = if is_mobile_vp {
            MOBILE_VEHICLE_WHEEL_LOD_DIST
        } else {
            VEHICLE_WHEEL_LOD_DIST
        };
        let veh_cull_sq: f32 = veh_cull * veh_cull;
        let veh_wheel_lod_sq: f32 = veh_wheel_lod * veh_wheel_lod;
        for v in vehicles.get_vehicles() {
            let vp: [f32; 3] = v.get_pos();
            let d2: f32 = (vp[0] - eye[0]).powi(2) + (vp[2] - eye[2]).powi(2);
            if d2 > veh_cull_sq || !sphere_in_frustum([vp[0], vp[1] + 1.2, vp[2]], 7.0, &planes) {
                continue;
            }
            self.emit_vehicle(
                (v, d2 <= veh_wheel_lod_sq),
                &mut frame_materials,
                &mut color_cache,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let npc_cull: f32 = if is_mobile_vp {
            MOBILE_NPC_CULL_DIST
        } else {
            NPC_CULL_DIST
        };
        let npc_rig_lod: f32 = if is_mobile_vp {
            MOBILE_NPC_CULL_DIST
        } else {
            NPC_FULL_RIG_LOD_DIST
        };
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
                PedRole::Officer => MeshAssetId::CharPolice,
                PedRole::BountyTarget => MeshAssetId::CharTrevor,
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
                );
            } else {
                let torso_m: [f32; 16] = yaw_pitch_roll_mat4(
                    pp,
                    p.get_yaw(),
                    if ragdoll { FRAC_PI_2 } else { 0.0 },
                    0.0,
                    1.0,
                );
                self.emit_prototype(
                    char_mesh,
                    torso_m,
                    &mut frame_instances,
                    &mut frame_batches,
                    &mut tri_count,
                );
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
            );
        }
        for svc in city.get_services() {
            let sp: [f32; 3] = svc.get_pos();
            let pulse: f32 = 1.0 + (params.get_anim_time() * 3.5).sin() * 0.18;
            let mat: u32 = MaterialId::NeonCyan.index() as u32;
            let ring: [f32; 16] = trs_mat4(
                [sp[0], sp[1] + 0.15, sp[2]],
                params.get_anim_time(),
                [2.4 * pulse, 0.14, 2.4 * pulse],
            );
            self.emit_box(
                ring,
                mat,
                false,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        if let Some(mission) = params.get_active_mission() {
            let tp: [f32; 3] = mission.get_target_pos();
            let beacon_mat: u32 = MaterialId::NeonPink.index() as u32;
            let beam: [f32; 16] = trs_mat4(
                [tp[0], 22.0, tp[2]],
                params.get_anim_time() * 1.5,
                [2.0, 44.0, 2.0],
            );
            self.emit_box(
                beam,
                beacon_mat,
                false,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let proj_mat: u32 = MaterialId::NeonGold.index() as u32;
        for proj in combat.get_projectiles() {
            let sz: f32 = if proj.get_explosive() { 0.45 } else { 0.18 };
            let m: [f32; 16] = trs_mat4(proj.get_pos(), 0.0, [sz, sz, sz * 2.2]);
            self.emit_box(
                m,
                proj_mat,
                false,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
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
            self.emit_box(
                m,
                pmat,
                false,
                &mut frame_instances,
                &mut frame_batches,
                &mut tri_count,
            );
        }
        let rain_intensity: f32 = params.get_weather().rain_intensity();
        if rain_intensity > 0.05 {
            let rain_mat: u32 = Self::resolve_color_mat(
                &mut frame_materials,
                &mut color_cache,
                [0.72, 0.84, 0.96],
                0.35,
            );
            let count: usize = (rain_intensity * 90.0) as usize;
            let t: f32 = params.get_anim_time();
            for i in 0..count {
                let fi: f32 = i as f32;
                let rx: f32 = eye[0] + ((fi * 17.3).sin()) * 26.0;
                let rz: f32 = eye[2] + ((fi * 31.7).cos()) * 26.0;
                let fall: f32 = (t * 28.0 + fi * 3.9) % 24.0;
                let ry: f32 = eye[1] + 16.0 - fall;
                let rm: [f32; 16] = trs_mat4([rx, ry, rz], 0.0, [0.025, 0.95, 0.025]);
                self.emit_box(
                    rm,
                    rain_mat,
                    false,
                    &mut frame_instances,
                    &mut frame_batches,
                    &mut tri_count,
                );
            }
        }
        self.set_color_cache(color_cache);
        frame_batches.sort_unstable_by_key(|b: &GpuPbrDrawBatch| b.get_sort_key());
        let batch_count: usize = frame_batches.len();
        let inst_count: usize = frame_instances.len();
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

    /// Emits a Blender 5.3.0 vehicle chassis, optional 4 spinning/steering alloy wheels (LOD), and lights/rotors.
    ///
    /// # Arguments
    ///
    /// - `(&Vehicle, bool)` - Vehicle to draw and whether to emit its 4 alloy wheels.
    /// - `&mut Vec<GpuMaterialData3D>` - Frame material buffer.
    /// - `&mut HashMap<(u8, u8, u8, u8), u32>` - Color material cache.
    /// - `&mut Vec<GpuPbrInstance3D>` - Frame instance list.
    /// - `&mut Vec<GpuPbrDrawBatch>` - Frame draw batch list.
    /// - `&mut usize` - Running triangle count.
    fn emit_vehicle(
        &self,
        spec: (&Vehicle, bool),
        materials: &mut Vec<GpuMaterialData3D>,
        cache: &mut HashMap<(u8, u8, u8, u8), u32>,
        instances: &mut Vec<GpuPbrInstance3D>,
        batches: &mut Vec<GpuPbrDrawBatch>,
        tri_count: &mut usize,
    ) {
        let (v, draw_wheels): (&Vehicle, bool) = spec;
        let vp: [f32; 3] = v.get_pos();
        let body_pos: [f32; 3] = [vp[0], vp[1] + v.get_suspension_offset(), vp[2]];
        let body_model: [f32; 16] =
            yaw_pitch_roll_mat4(body_pos, v.get_yaw(), v.get_pitch(), v.get_roll(), 1.0);
        self.emit_prototype(
            v.get_kind().prototype(),
            body_model,
            instances,
            batches,
            tri_count,
        );
        if draw_wheels && v.get_kind().has_wheels() {
            let base_model: [f32; 16] =
                yaw_pitch_roll_mat4(vp, v.get_yaw(), v.get_pitch(), v.get_roll(), 1.0);
            let hubs: [[f32; 3]; 4] = v.get_kind().wheel_hubs();
            let rad: f32 = v.get_kind().wheel_radius();
            let spin: f32 = v.get_wheel_spin();
            let steer: f32 = v.get_wheel_steer();
            for (wi, hub) in hubs.iter().enumerate() {
                let st: f32 = if wi < 2 { steer } else { 0.0 };
                let local_m: [f32; 16] = wheel_local_mat4(*hub, st, spin, rad);
                let world_m: [f32; 16] = mat4_mul(base_model, local_m);
                self.emit_prototype(
                    MeshAssetId::AlloyWheel,
                    world_m,
                    instances,
                    batches,
                    tri_count,
                );
            }
        }
        if v.get_kind() == VehicleKind::Police {
            let flash_red: bool = v.get_siren_on() && v.get_siren_phase().sin() >= 0.0;
            let bar_col: [f32; 3] = if !v.get_siren_on() {
                [0.2, 0.4, 0.8]
            } else if flash_red {
                [1.0, 0.12, 0.14]
            } else {
                [0.12, 0.42, 1.0]
            };
            let bar_mat: u32 = Self::resolve_color_mat(
                materials,
                cache,
                bar_col,
                if v.get_siren_on() { 3.2 } else { 0.2 },
            );
            let bar_m: [f32; 16] =
                trs_mat4([vp[0], vp[1] + 1.58, vp[2]], v.get_yaw(), [1.1, 0.16, 0.28]);
            self.emit_box(bar_m, bar_mat, false, instances, batches, tri_count);
        } else if v.get_kind() == VehicleKind::Helicopter {
            let blade_mat: u32 = MaterialId::RubberTire.index() as u32;
            let mast_top: [f32; 3] = [vp[0], vp[1] + 2.92, vp[2]];
            for bi in 0..5_usize {
                let ang: f32 = v.get_yaw() + v.get_rotor_angle() + (bi as f32) * (TAU / 5.0);
                let bx: f32 = mast_top[0] + ang.sin() * 2.65;
                let bz: f32 = mast_top[2] + ang.cos() * 2.65;
                let bm: [f32; 16] = trs_mat4([bx, mast_top[1], bz], ang, [0.22, 0.04, 5.2]);
                self.emit_box(bm, blade_mat, false, instances, batches, tri_count);
            }
        }
        let _: u32 = ENTITY_MAT_INDEX;
    }

    /// Emits one unified full-body character using its imported GPU-skinned humanoid rig.
    ///
    /// # Arguments
    ///
    /// - `MeshAssetId` - Blender character torso prototype (`CharMichael`, `CharFranklin`, `CharTrevor`, `CharPolice`, `CharCivilian`).
    /// - `([f32; 3], [f32; 2])` - `(foot_position, [yaw, walk_phase])`.
    /// - `(bool, bool)` - `(armed, ragdoll)` character combat and physics flags.
    /// - `&mut CharacterFrameBuffers<'_>` - Frame-local instance, draw and skinning buffers.
    fn emit_blender_character(
        &self,
        char_mesh: MeshAssetId,
        pose: ([f32; 3], [f32; 2]),
        flags: (bool, bool),
        frame: &mut CharacterFrameBuffers<'_>,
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
            self.emit_prototype(
                char_mesh,
                root_m,
                frame.instances,
                frame.batches,
                frame.tri_count,
            );
            return;
        };
        if frame.bone_matrices.len().saturating_add(rig.joint_count()) > SKIN_MAX_BONES {
            self.emit_prototype(
                char_mesh,
                root_m,
                frame.instances,
                frame.batches,
                frame.tri_count,
            );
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
            self.emit_box(
                gun_world,
                MaterialId::ChromeAlloy.index() as u32,
                false,
                frame.instances,
                frame.batches,
                frame.tri_count,
            );
        }
    }
}
