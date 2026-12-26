use super::*;

/// Encodes a unit 3D direction vector using octahedral signed 16-bit compression.
///
/// # Arguments
///
/// - `[f32; 3]` - Direction vector to normalize and encode.
///
/// # Returns
///
/// - `[i16; 2]` - Octahedral encoded XY components.
pub(crate) fn encode_octahedral_i16(v: [f32; 3]) -> [i16; 2] {
    let len: f32 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let n: [f32; 3] = if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    };
    let denom: f32 = n[0].abs() + n[1].abs() + n[2].abs();
    let mut ox: f32 = if denom > 1e-6 { n[0] / denom } else { 0.0 };
    let mut oy: f32 = if denom > 1e-6 { n[1] / denom } else { 0.0 };
    if n[2] < 0.0 {
        let sx: f32 = if ox >= 0.0 { 1.0 } else { -1.0 };
        let sy: f32 = if oy >= 0.0 { 1.0 } else { -1.0 };
        let nx: f32 = (1.0 - oy.abs()) * sx;
        let ny: f32 = (1.0 - ox.abs()) * sy;
        ox = nx;
        oy = ny;
    }
    [
        (ox.clamp(-1.0, 1.0) * 32767.0).round() as i16,
        (oy.clamp(-1.0, 1.0) * 32767.0).round() as i16,
    ]
}

/// Converts a 32-bit float into an IEEE 754 binary16 half-float bit pattern.
///
/// # Arguments
///
/// - `f32` - Single-precision floating-point value.
///
/// # Returns
///
/// - `u16` - Half-precision IEEE 754 bit pattern.
pub(crate) fn f32_to_f16(val: f32) -> u16 {
    let bits: u32 = val.to_bits();
    let sign: u16 = ((bits >> 16) & 0x8000) as u16;
    let exp: i32 = ((bits >> 23) & 0xFF) as i32;
    let frac: u32 = bits & 0x007F_FFFF;
    if exp == 255 {
        let qnan: u16 = if frac != 0 { 0x0200 } else { 0 };
        let inf_bits: u16 = sign | 0x7C00;
        return inf_bits | qnan;
    }
    let new_exp: i32 = exp - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7C00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let mant: u32 = (frac | 0x0080_0000) >> (14 - new_exp);
        return sign | (mant as u16);
    }
    sign | ((new_exp as u16) << 10) | ((frac >> 13) as u16)
}

/// Quantizes a local 3D position against `[min, min + extent]` into 16-bit unsigned coordinates.
///
/// # Arguments
///
/// - `[f32; 3]` - Local 3D position.
/// - `[f32; 3]` - AABB minimum bound.
/// - `[f32; 3]` - AABB positive extent.
///
/// # Returns
///
/// - `[u16; 3]` - Quantized position components.
pub(crate) fn quantize_pos(p: [f32; 3], bmin: [f32; 3], bext: [f32; 3]) -> [u16; 3] {
    let qx: u16 = (((p[0] - bmin[0]) / bext[0].max(1e-4)).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let qy: u16 = (((p[1] - bmin[1]) / bext[1].max(1e-4)).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let qz: u16 = (((p[2] - bmin[2]) / bext[2].max(1e-4)).clamp(0.0, 1.0) * 65535.0).round() as u16;
    [qx, qy, qz]
}

/// Computes a tangent vector orthogonal to `n`.
///
/// # Arguments
///
/// - `[f32; 3]` - Surface normal vector.
///
/// # Returns
///
/// - `[f32; 3]` - Unit tangent vector.
fn ortho_tangent(n: [f32; 3]) -> [f32; 3] {
    if n[1].abs() < 0.9 {
        let tx: f32 = -n[2];
        let tz: f32 = n[0];
        let inv: f32 = 1.0 / (tx * tx + tz * tz).sqrt().max(1e-5);
        [tx * inv, 0.0, tz * inv]
    } else {
        [1.0, 0.0, 0.0]
    }
}

/// Appends a unit cube `[-0.5, 0.5]^3` prototype to the global vertex/index buffers.
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Vertex-aligned default skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Unit cube prototype metadata.
fn pack_unit_box(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let bmin: [f32; 3] = [-0.5, -0.5, -0.5];
    let bext: [f32; 3] = [1.0, 1.0, 1.0];
    let base_vertex: u32 = verts.len() as u32;
    let index_start: u32 = inds.len() as u32;
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 1.0, 0.0],
            [
                [-0.5, 0.5, -0.5],
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [-0.5, -0.5, 0.5],
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
            ],
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [0.5, 0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-0.5, 0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
        ),
        (
            [0.0, 0.0, 1.0],
            [
                [-0.5, 0.5, 0.5],
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
            ],
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [0.5, 0.5, -0.5],
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
    ];
    let uvs: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    for (nrm, corners) in faces {
        let local_base: u32 = verts.len() as u32;
        let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
        let enc_t: [i16; 2] = encode_octahedral_i16(ortho_tangent(nrm));
        for i in 0..4_usize {
            verts.push(QuantizedVertex3D::new(
                quantize_pos(corners[i], bmin, bext),
                0,
                enc_n,
                enc_t,
                [f32_to_f16(uvs[i][0]), f32_to_f16(uvs[i][1])],
                [255, 255, 255, 255],
            ));
            skin_vertices.push(QuantizedSkinVertex3D::default());
        }
        inds.extend_from_slice(&[
            local_base,
            local_base + 1,
            local_base + 2,
            local_base,
            local_base + 2,
            local_base + 3,
        ]);
    }
    let _: u32 = base_vertex;
    let slice: PackedSubMesh = PackedSubMesh::new(
        ENTITY_MAT_INDEX,
        false,
        0,
        index_start,
        (inds.len() as u32) - index_start,
    );
    MeshPrototype::new(bmin, bext, vec![slice], 12, None)
}

/// Maps a Blender Principled BSDF material name to a textured 512x512 Manhattan PBR [`MaterialId`].
///
/// # Arguments
///
/// - `&str` - Blender material name embedded in the `.glb` scene.
///
/// # Returns
///
/// - `Option<MaterialId>` - Matched textured PBR material, or `None` to retune the Blender BSDF directly.
fn map_blender_material_name(name: &str) -> Option<MaterialId> {
    if name.starts_with(MAT_NAME_GLASS_SKYSCRAPER) {
        Some(MaterialId::GlassSkyscraper)
    } else if name.starts_with(MAT_NAME_ART_DECO_STUCCO) {
        Some(MaterialId::ArtDecoStucco)
    } else if name.starts_with(MAT_NAME_MARBLE_PLAZA) {
        Some(MaterialId::MarblePlaza)
    } else if name.starts_with(MAT_NAME_SIDEWALK_CONCRETE) {
        Some(MaterialId::SidewalkConcrete)
    } else if name.starts_with(MAT_NAME_BRICK_WAREHOUSE) {
        Some(MaterialId::BrickWarehouse)
    } else if name.starts_with(MAT_NAME_ASPHALT_ROAD) {
        Some(MaterialId::AsphaltRoad)
    } else if name.starts_with(MAT_NAME_CHROME_ALLOY) {
        Some(MaterialId::ChromeAlloy)
    } else if name.starts_with(MAT_NAME_RUBBER_TIRE) {
        Some(MaterialId::RubberTire)
    } else if name.starts_with(MAT_NAME_CAR_GLASS) {
        Some(MaterialId::CarGlass)
    } else if name.starts_with(MAT_NAME_CAR_PAINT_CRIMSON) {
        Some(MaterialId::CarPaintCrimson)
    } else if name.starts_with(MAT_NAME_CAR_PAINT_CYAN) {
        Some(MaterialId::CarPaintCyan)
    } else if name.starts_with(MAT_NAME_CAR_PAINT_GOLD) {
        Some(MaterialId::CarPaintGold)
    } else if name.starts_with(MAT_NAME_CAR_PAINT_POLICE) {
        Some(MaterialId::CarPaintPolice)
    } else if name.starts_with(MAT_NAME_NEON_PINK) {
        Some(MaterialId::NeonPink)
    } else if name.starts_with(MAT_NAME_NEON_CYAN) {
        Some(MaterialId::NeonCyan)
    } else if name.starts_with(MAT_NAME_NEON_GOLD) {
        Some(MaterialId::NeonGold)
    } else if name.starts_with(MAT_NAME_PALM_BARK) {
        Some(MaterialId::PalmBark)
    } else if name.starts_with(MAT_NAME_PALM_FROND) {
        Some(MaterialId::PalmFrond)
    } else if name.starts_with(MAT_NAME_STUNT_RAMP) {
        Some(MaterialId::StuntRamp)
    } else {
        None
    }
}

/// Retunes unmapped Blender character and limb BSDFs into grounded contemporary NYC fabric and skin PBR values.
///
/// # Arguments
///
/// - `&PrincipledMaterial3D` - Original Blender Principled BSDF material.
///
/// # Returns
///
/// - `GpuMaterialData3D` - Packed GPU material with realistic NYC wardrobe colors and cloth roughness.
fn retune_glb_material(p_mat: &PrincipledMaterial3D) -> GpuMaterialData3D {
    let mut tuned: PrincipledMaterial3D = p_mat.clone();
    let name: &str = p_mat.get_name().as_str();
    let base: [f32; 4] = p_mat.get_base_color_factor();
    let r: f32 = base[0];
    let g: f32 = base[1];
    let b: f32 = base[2];
    let a: f32 = base[3];
    if name.starts_with(MAT_PREFIX_CHAR_JACKET)
        || name.starts_with(MAT_PREFIX_LIMB_SLEEVE)
        || name.starts_with(MAT_PREFIX_LIMB_CUFF)
    {
        if r > 0.70 && b > 0.35 && r > g * 1.6 {
            tuned.set_base_color_factor([0.14, 0.16, 0.19, a]);
            tuned.set_metallic_factor(0.0);
            tuned.set_roughness_factor(0.82);
        } else if g > 0.35 && g > r * 2.0 {
            tuned.set_base_color_factor([0.11, 0.15, 0.10, a]);
            tuned.set_metallic_factor(0.0);
            tuned.set_roughness_factor(0.84);
        } else if r > 0.50 && g < 0.32 && b < 0.22 {
            tuned.set_base_color_factor([0.28, 0.14, 0.085, a]);
            tuned.set_metallic_factor(0.0);
            tuned.set_roughness_factor(0.86);
        } else if r < 0.10 && b > 0.24 {
            tuned.set_base_color_factor([0.045, 0.075, 0.155, a]);
            tuned.set_metallic_factor(0.0);
            tuned.set_roughness_factor(0.80);
        } else {
            let luma: f32 = r * 0.299 + g * 0.587 + b * 0.114;
            tuned.set_base_color_factor([
                (r * 0.72 + luma * 0.28) * 0.56,
                (g * 0.72 + luma * 0.28) * 0.56,
                (b * 0.72 + luma * 0.28) * 0.54,
                a,
            ]);
            tuned.set_metallic_factor(0.0);
            tuned.set_roughness_factor(0.82);
        }
    } else if name.starts_with(MAT_PREFIX_CHAR_SHIRT) {
        if r < 0.16 && b > 0.24 {
            tuned.set_base_color_factor([0.055, 0.090, 0.170, a]);
        } else {
            let luma: f32 = r * 0.299 + g * 0.587 + b * 0.114;
            tuned.set_base_color_factor([
                (r * 0.75 + luma * 0.25).min(0.64) * 0.92,
                (g * 0.75 + luma * 0.25).min(0.64) * 0.92,
                (b * 0.75 + luma * 0.25).min(0.64) * 0.90,
                a,
            ]);
        }
        tuned.set_metallic_factor(0.0);
        tuned.set_roughness_factor(0.84);
    } else if name.starts_with(MAT_PREFIX_CHAR_PANTS)
        || name.starts_with(MAT_PREFIX_LIMB_PANTS)
        || name.starts_with(MAT_PREFIX_LIMB_SHIN_PANTS)
    {
        let luma: f32 = r * 0.299 + g * 0.587 + b * 0.114;
        tuned.set_base_color_factor([
            (r * 0.72 + luma * 0.28) * 0.58,
            (g * 0.72 + luma * 0.28) * 0.58,
            (b * 0.72 + luma * 0.28) * 0.56,
            a,
        ]);
        tuned.set_metallic_factor(0.0);
        tuned.set_roughness_factor(0.86);
    } else if name.starts_with(MAT_PREFIX_CHAR_SHOES) || name.starts_with(MAT_PREFIX_LIMB_BOOT) {
        let scale: f32 = if r > 0.70 && g > 0.70 && b > 0.70 {
            0.60
        } else {
            0.78
        };
        tuned.set_base_color_factor([r * scale, g * scale, b * scale, a]);
        tuned.set_metallic_factor(0.04);
        tuned.set_roughness_factor(0.66);
    } else if name.starts_with(MAT_PREFIX_CHAR_SKIN) || name.starts_with(MAT_PREFIX_LIMB_SKIN) {
        tuned.set_base_color_factor([r * 0.76, g * 0.74, b * 0.72, a]);
        tuned.set_metallic_factor(0.0);
        tuned.set_roughness_factor(0.66);
    } else if name.starts_with(MAT_PREFIX_CHAR_HAIR) {
        tuned.set_base_color_factor([r * 0.80, g * 0.80, b * 0.80, a]);
        tuned.set_metallic_factor(0.0);
        tuned.set_roughness_factor(0.78);
    } else if name.starts_with(MAT_PREFIX_CHAR_METAL) {
        tuned.set_base_color_factor([r * 0.80, g * 0.78, b * 0.76, a]);
        tuned.set_metallic_factor(0.84);
        tuned.set_roughness_factor(0.26);
    }
    tuned.to_gpu_data()
}

/// Quantizes up to 8 glTF skinning joint influences down to the top 4 normalized GPU weights.
///
/// # Arguments
///
/// - `Option<&MeshSkinInfluence3D>` - Optional imported skin influence record for a vertex.
///
/// # Returns
///
/// - `QuantizedSkinVertex3D` - Quantized 4-joint GPU skinning record.
fn quantize_mesh_skin(influence: Option<&MeshSkinInfluence3D>) -> QuantizedSkinVertex3D {
    let Some(source) = influence else {
        return QuantizedSkinVertex3D::default();
    };
    let joints_0: [u16; 4] = source.get_joints_0();
    let joints_1: [u16; 4] = source.get_joints_1();
    let weights_0: [f32; 4] = source.get_weights_0();
    let weights_1: [f32; 4] = source.get_weights_1();
    let mut candidates: [(u16, f32); 8] = [
        (joints_0[0], weights_0[0].max(0.0)),
        (joints_0[1], weights_0[1].max(0.0)),
        (joints_0[2], weights_0[2].max(0.0)),
        (joints_0[3], weights_0[3].max(0.0)),
        (joints_1[0], weights_1[0].max(0.0)),
        (joints_1[1], weights_1[1].max(0.0)),
        (joints_1[2], weights_1[2].max(0.0)),
        (joints_1[3], weights_1[3].max(0.0)),
    ];
    candidates.sort_by(|a: &(u16, f32), b: &(u16, f32)| b.1.total_cmp(&a.1));
    let total: f32 = candidates[..4].iter().map(|item: &(u16, f32)| item.1).sum();
    if !total.is_finite() || total <= 1e-6 {
        return QuantizedSkinVertex3D::new([0; 4], [255, 0, 0, 0], 0);
    }
    let joints: [u16; 4] = [
        candidates[0].0,
        candidates[1].0,
        candidates[2].0,
        candidates[3].0,
    ];
    let mut weights: [u8; 4] = [0; 4];
    let mut weight_sum: i32 = 0;
    let mut max_index: usize = 0;
    for index in 0..4_usize {
        let normalized: f32 = candidates[index].1 / total;
        weights[index] = (normalized * 255.0).round().clamp(0.0, 255.0) as u8;
        weight_sum += i32::from(weights[index]);
        if candidates[index].1 > candidates[max_index].1 {
            max_index = index;
        }
    }
    weights[max_index] = (i32::from(weights[max_index]) + 255 - weight_sum).clamp(0, 255) as u8;
    QuantizedSkinVertex3D::new(joints, weights, 0)
}

/// Parses an embedded Blender 5.3.0 `.glb` binary asset and packs all primitives with exact PBR material bindings.
///
/// # Arguments
///
/// - `&[u8]` - Raw Khronos `.glb` binary exported from Blender 5.3.0.
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Vertex-aligned GPU skin sidecar.
/// - `&mut Vec<GpuMaterialData3D>` - Direct Blender Principled BSDF material table for unmapped materials.
/// - `u32` - Starting GPU material index for `extra_materials`.
///
/// # Returns
///
/// - `MeshPrototype` - Packed multi-material Blender prototype metadata.
fn pack_blender_glb(
    glb_bytes: &[u8],
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
    extra_materials: &mut Vec<GpuMaterialData3D>,
    extra_base_idx: u32,
) -> MeshPrototype {
    let Ok(scene) = MemoryGltfResolver::parse_glb_bytes(glb_bytes) else {
        return pack_unit_box(verts, inds, skin_vertices);
    };
    let meshes: &[Mesh3D] = scene.get_meshes().as_slice();
    let scene_mats: &[PrincipledMaterial3D] = scene.get_materials().as_slice();
    let skeleton: Option<CharacterSkeletonRig> = CharacterSkeletonRig::from_imported_scene(&scene);
    if meshes.is_empty() {
        return pack_unit_box(verts, inds, skin_vertices);
    }
    let mut bmin: [f32; 3] = [f32::MAX; 3];
    let mut bmax: [f32; 3] = [f32::MIN; 3];
    for m in meshes {
        for v in m.get_vertices() {
            let p: Vec3 = v.get_position();
            bmin[0] = bmin[0].min(p.get_x());
            bmin[1] = bmin[1].min(p.get_y());
            bmin[2] = bmin[2].min(p.get_z());
            bmax[0] = bmax[0].max(p.get_x());
            bmax[1] = bmax[1].max(p.get_y());
            bmax[2] = bmax[2].max(p.get_z());
        }
    }
    if bmin[0] > bmax[0] {
        return pack_unit_box(verts, inds, skin_vertices);
    }
    let bext: [f32; 3] = [
        (bmax[0] - bmin[0]).max(0.05),
        (bmax[1] - bmin[1]).max(0.05),
        (bmax[2] - bmin[2]).max(0.05),
    ];
    let mut slices: Vec<PackedSubMesh> = Vec::with_capacity(meshes.len());
    let mut total_tris: usize = 0;
    for m in meshes {
        let src_v: &[Vertex3D] = m.get_vertices().as_slice();
        let src_i: &[[u32; 3]] = m.get_indices().as_slice();
        let influences: &[MeshSkinInfluence3D] = m.get_skin_influences().as_slice();
        if src_v.is_empty() || src_i.is_empty() {
            continue;
        }
        let base_vertex: u32 = verts.len() as u32;
        let index_start: u32 = inds.len() as u32;
        for (vertex_index, v) in src_v.iter().enumerate() {
            let p: Vec3 = v.get_position();
            let n: Vec3 = v.get_normal();
            let nv: [f32; 3] = [n.get_x(), n.get_y(), n.get_z()];
            let uv: [f32; 2] = v.get_uv0();
            verts.push(QuantizedVertex3D::new(
                quantize_pos([p.get_x(), p.get_y(), p.get_z()], bmin, bext),
                0,
                encode_octahedral_i16(nv),
                encode_octahedral_i16(ortho_tangent(nv)),
                [f32_to_f16(uv[0]), f32_to_f16(uv[1])],
                v.get_color0(),
            ));
            skin_vertices.push(quantize_mesh_skin(influences.get(vertex_index)));
        }
        for tri in src_i {
            inds.extend_from_slice(&[
                base_vertex + tri[0],
                base_vertex + tri[1],
                base_vertex + tri[2],
            ]);
        }
        let mat_ref: Option<&PrincipledMaterial3D> = m
            .try_get_material_index()
            .and_then(|idx: u32| scene_mats.get(idx as usize));
        let (mat_idx, is_translucent): (u32, bool) = if let Some(p_mat) = mat_ref {
            if let Some(mapped) = map_blender_material_name(p_mat.get_name().as_str()) {
                (mapped.index() as u32, mapped.is_translucent())
            } else {
                let assigned: u32 = extra_base_idx + extra_materials.len() as u32;
                let transl: bool = matches!(p_mat.get_alpha_mode(), AlphaMode3D::Blend);
                extra_materials.push(retune_glb_material(p_mat));
                (assigned, transl)
            }
        } else {
            (MaterialId::ChromeAlloy.index() as u32, false)
        };
        total_tris += src_i.len();
        slices.push(PackedSubMesh::new(
            mat_idx,
            is_translucent,
            0,
            index_start,
            (src_i.len() * 3) as u32,
        ));
    }
    MeshPrototype::new(bmin, bext, slices, total_tris, skeleton)
}

/// Appends an axis-aligned box into a material bucket for static city terrain and roads.
///
/// # Arguments
///
/// - `&mut HashMap<MaterialId, (Vec<QuantizedVertex3D>, Vec<u32>)>` - Material vertex/index buckets.
/// - `MaterialId` - Surface material.
/// - `[f32; 3]` - Box minimum corner `(x, y, z)`.
/// - `[f32; 3]` - Box maximum corner `(x, y, z)`.
/// - `[f32; 3]` - World static AABB minimum.
/// - `[f32; 3]` - World static AABB extent.
/// - `f32` - UV tiling scale in meters per repeat.
fn push_static_box(
    buckets: &mut HashMap<MaterialId, (Vec<QuantizedVertex3D>, Vec<u32>)>,
    mat: MaterialId,
    lo: [f32; 3],
    hi: [f32; 3],
    bmin: [f32; 3],
    bext: [f32; 3],
    uv_tile: f32,
) {
    let (verts, inds): &mut (Vec<QuantizedVertex3D>, Vec<u32>) = buckets.entry(mat).or_default();
    let dx: f32 = (hi[0] - lo[0]).abs();
    let dy: f32 = (hi[1] - lo[1]).abs();
    let dz: f32 = (hi[2] - lo[2]).abs();
    let inv: f32 = 1.0 / uv_tile.max(0.5);
    let faces: [BoxFaceSpec; 6] = [
        (
            [0.0, 1.0, 0.0],
            [
                [lo[0], hi[1], lo[2]],
                [lo[0], hi[1], hi[2]],
                [hi[0], hi[1], hi[2]],
                [hi[0], hi[1], lo[2]],
            ],
            [dx * inv, dz * inv],
            255,
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [lo[0], lo[1], hi[2]],
                [lo[0], lo[1], lo[2]],
                [hi[0], lo[1], lo[2]],
                [hi[0], lo[1], hi[2]],
            ],
            [dx * inv, dz * inv],
            175,
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [hi[0], hi[1], hi[2]],
                [hi[0], lo[1], hi[2]],
                [hi[0], lo[1], lo[2]],
                [hi[0], hi[1], lo[2]],
            ],
            [dz * inv, dy * inv],
            228,
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [lo[0], hi[1], lo[2]],
                [lo[0], lo[1], lo[2]],
                [lo[0], lo[1], hi[2]],
                [lo[0], hi[1], hi[2]],
            ],
            [dz * inv, dy * inv],
            218,
        ),
        (
            [0.0, 0.0, 1.0],
            [
                [lo[0], hi[1], hi[2]],
                [lo[0], lo[1], hi[2]],
                [hi[0], lo[1], hi[2]],
                [hi[0], hi[1], hi[2]],
            ],
            [dx * inv, dy * inv],
            238,
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [hi[0], hi[1], lo[2]],
                [hi[0], lo[1], lo[2]],
                [lo[0], lo[1], lo[2]],
                [lo[0], hi[1], lo[2]],
            ],
            [dx * inv, dy * inv],
            212,
        ),
    ];
    for (nrm, corners, uv_s, shade) in faces {
        if nrm[1] < -0.5 && lo[1] <= 0.02 {
            continue;
        }
        let base: u32 = verts.len() as u32;
        let enc_n: [i16; 2] = encode_octahedral_i16(nrm);
        let enc_t: [i16; 2] = encode_octahedral_i16(ortho_tangent(nrm));
        let uvs: [[f32; 2]; 4] = [
            [0.0, 0.0],
            [0.0, uv_s[1]],
            [uv_s[0], uv_s[1]],
            [uv_s[0], 0.0],
        ];
        for i in 0..4_usize {
            verts.push(QuantizedVertex3D::new(
                quantize_pos(corners[i], bmin, bext),
                0,
                enc_n,
                enc_t,
                [f32_to_f16(uvs[i][0]), f32_to_f16(uvs[i][1])],
                [shade, shade, shade, 255],
            ));
        }
        inds.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Appends an axis-aligned local box sub-part into a multi-part procedural prototype builder.
///
/// # Arguments
///
/// - `&mut Vec<([f32; 3], [f32; 3], MaterialId)>` - Accumulator of `(min, max, material)` parts.
/// - `[f32; 3]` - Box minimum corner in prototype local space.
/// - `[f32; 3]` - Box maximum corner in prototype local space.
/// - `MaterialId` - Surface PBR material for this sub-part.
fn push_part(
    parts: &mut Vec<([f32; 3], [f32; 3], MaterialId)>,
    lo: [f32; 3],
    hi: [f32; 3],
    mat: MaterialId,
) {
    parts.push((lo, hi, mat));
}

/// Packs a list of multi-material local box sub-parts into one quantized GPU [`MeshPrototype`].
///
/// # Arguments
///
/// - `&[([f32; 3], [f32; 3], MaterialId)]` - Local box parts with assigned PBR materials.
/// - `&mut Vec<QuantizedVertex3D>` - Global quantized vertex buffer.
/// - `&mut Vec<u32>` - Global triangle index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Vertex-aligned default skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed multi-material prototype ready for GPU instancing.
fn pack_multipart_prototype(
    parts: &[([f32; 3], [f32; 3], MaterialId)],
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut bmin: [f32; 3] = [f32::MAX; 3];
    let mut bmax: [f32; 3] = [f32::MIN; 3];
    for &(lo, hi, _) in parts {
        for axis in 0..3_usize {
            bmin[axis] = bmin[axis].min(lo[axis]);
            bmax[axis] = bmax[axis].max(hi[axis]);
        }
    }
    let bext: [f32; 3] = [
        (bmax[0] - bmin[0]).max(0.05),
        (bmax[1] - bmin[1]).max(0.05),
        (bmax[2] - bmin[2]).max(0.05),
    ];
    let mut buckets: HashMap<MaterialId, (Vec<QuantizedVertex3D>, Vec<u32>)> = HashMap::new();
    for &(lo, hi, mat) in parts {
        push_static_box(&mut buckets, mat, lo, hi, bmin, bext, 1.4);
    }
    let mut slices: Vec<PackedSubMesh> = Vec::with_capacity(buckets.len());
    let mut total_tris: usize = 0;
    for &mat in &ALL_MATERIALS {
        if let Some((bv, bi)) = buckets.remove(&mat) {
            if bi.is_empty() {
                continue;
            }
            let base_vertex: u32 = verts.len() as u32;
            let index_start: u32 = inds.len() as u32;
            let count: u32 = bi.len() as u32;
            verts.extend_from_slice(&bv);
            skin_vertices.resize(
                skin_vertices.len() + bv.len(),
                QuantizedSkinVertex3D::default(),
            );
            for &idx in &bi {
                inds.push(base_vertex + idx);
            }
            total_tris += bi.len() / 3;
            slices.push(PackedSubMesh::new(
                mat.index() as u32,
                mat.is_translucent(),
                0,
                index_start,
                count,
            ));
        }
    }
    MeshPrototype::new(bmin, bext, slices, total_tris, None)
}

/// Builds the sculpted multi-part metallic silver and charcoal NYC commuter sportbike prototype (`+Z` forward).
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Global skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed sportbike prototype.
fn pack_sport_bike(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut parts: Vec<([f32; 3], [f32; 3], MaterialId)> = Vec::with_capacity(14);
    push_part(
        &mut parts,
        [-0.22, 0.34, -0.68],
        [0.22, 0.72, 0.56],
        MaterialId::RubberTire,
    );
    push_part(
        &mut parts,
        [-0.26, 0.68, -0.18],
        [0.26, 0.96, 0.44],
        MaterialId::CarPaintCyan,
    );
    push_part(
        &mut parts,
        [-0.28, 0.52, 0.44],
        [0.28, 0.94, 1.02],
        MaterialId::CarPaintCyan,
    );
    push_part(
        &mut parts,
        [-0.20, 0.92, 0.48],
        [0.20, 1.16, 0.92],
        MaterialId::CarGlass,
    );
    push_part(
        &mut parts,
        [-0.20, 0.76, -0.96],
        [0.20, 0.92, -0.16],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-0.18, 0.72, -0.62],
        [0.18, 0.84, -0.12],
        MaterialId::RubberTire,
    );
    push_part(
        &mut parts,
        [-0.42, 0.94, 0.42],
        [0.42, 1.00, 0.52],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-0.16, 0.32, 0.58],
        [-0.08, 0.94, 0.74],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [0.08, 0.32, 0.58],
        [0.16, 0.94, 0.74],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-0.28, 0.34, -0.94],
        [-0.18, 0.48, -0.12],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [0.18, 0.34, -0.94],
        [0.28, 0.48, -0.12],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-0.14, 0.70, 1.01],
        [0.14, 0.84, 1.06],
        MaterialId::NeonGold,
    );
    push_part(
        &mut parts,
        [-0.14, 0.80, -1.00],
        [0.14, 0.90, -0.95],
        MaterialId::NeonPink,
    );
    pack_multipart_prototype(&parts, verts, inds, skin_vertices)
}

/// Builds the commercial white-and-slate NYC delivery hauler truck prototype (`+Z` forward).
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Global skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed heavy truck prototype.
fn pack_heavy_truck(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut parts: Vec<([f32; 3], [f32; 3], MaterialId)> = Vec::with_capacity(16);
    push_part(
        &mut parts,
        [-1.18, 0.52, -3.15],
        [1.18, 0.92, 2.95],
        MaterialId::RubberTire,
    );
    push_part(
        &mut parts,
        [-1.16, 0.92, 0.58],
        [1.16, 2.68, 2.42],
        MaterialId::MarblePlaza,
    );
    push_part(
        &mut parts,
        [-1.12, 0.92, 2.40],
        [1.12, 1.88, 3.02],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-1.04, 1.86, 2.38],
        [1.04, 2.54, 2.48],
        MaterialId::CarGlass,
    );
    push_part(
        &mut parts,
        [-0.94, 0.98, 3.00],
        [0.94, 1.78, 3.12],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-1.24, 0.56, 2.96],
        [1.24, 0.96, 3.20],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-1.22, 1.05, 0.36],
        [-1.06, 3.24, 0.54],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [1.06, 1.05, 0.36],
        [1.22, 3.24, 0.54],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-1.20, 0.92, -3.15],
        [1.20, 2.86, 0.32],
        MaterialId::SidewalkConcrete,
    );
    push_part(
        &mut parts,
        [-1.24, 1.72, -3.05],
        [1.24, 2.04, 0.22],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-1.06, 0.98, 3.08],
        [-0.72, 1.24, 3.16],
        MaterialId::NeonGold,
    );
    push_part(
        &mut parts,
        [0.72, 0.98, 3.08],
        [1.06, 1.24, 3.16],
        MaterialId::NeonGold,
    );
    push_part(
        &mut parts,
        [-0.88, 2.66, 2.28],
        [0.88, 2.78, 2.44],
        MaterialId::NeonGold,
    );
    push_part(
        &mut parts,
        [-1.06, 0.72, -3.20],
        [-0.62, 0.96, -3.12],
        MaterialId::NeonPink,
    );
    push_part(
        &mut parts,
        [0.62, 0.72, -3.20],
        [1.06, 0.96, -3.12],
        MaterialId::NeonPink,
    );
    pack_multipart_prototype(&parts, verts, inds, skin_vertices)
}

/// Builds the matte dark steel NYC intersection traffic signal gantry prototype.
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Global skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed traffic light prototype.
fn pack_traffic_light(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut parts: Vec<([f32; 3], [f32; 3], MaterialId)> = Vec::with_capacity(8);
    push_part(
        &mut parts,
        [-0.28, 0.0, -0.28],
        [0.28, 0.42, 0.28],
        MaterialId::SidewalkConcrete,
    );
    push_part(
        &mut parts,
        [-0.14, 0.42, -0.14],
        [0.14, 6.20, 0.14],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-0.12, 5.72, -0.12],
        [5.80, 5.96, 0.12],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [2.08, 4.92, -0.22],
        [2.60, 5.94, 0.22],
        MaterialId::CarPaintGold,
    );
    push_part(
        &mut parts,
        [4.58, 4.92, -0.22],
        [5.10, 5.94, 0.22],
        MaterialId::CarPaintGold,
    );
    push_part(
        &mut parts,
        [2.16, 5.02, -0.26],
        [2.52, 5.84, 0.26],
        MaterialId::RubberTire,
    );
    push_part(
        &mut parts,
        [4.66, 5.02, -0.26],
        [5.02, 5.84, 0.26],
        MaterialId::RubberTire,
    );
    pack_multipart_prototype(&parts, verts, inds, skin_vertices)
}

/// Builds the weathered industrial drum fuel barrel prototype.
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Global skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed fuel barrel prototype.
fn pack_fuel_barrel(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut parts: Vec<([f32; 3], [f32; 3], MaterialId)> = Vec::with_capacity(6);
    push_part(
        &mut parts,
        [-0.36, 0.0, -0.36],
        [0.36, 1.08, 0.36],
        MaterialId::CarPaintCrimson,
    );
    push_part(
        &mut parts,
        [-0.40, 0.02, -0.40],
        [0.40, 0.12, 0.40],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-0.40, 0.96, -0.40],
        [0.40, 1.08, 0.40],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-0.39, 0.42, -0.39],
        [0.39, 0.66, 0.39],
        MaterialId::StuntRamp,
    );
    pack_multipart_prototype(&parts, verts, inds, skin_vertices)
}

/// Builds the matte slate-steel and ochre-amber supply pickup crate prototype.
///
/// # Arguments
///
/// - `&mut Vec<QuantizedVertex3D>` - Global vertex buffer.
/// - `&mut Vec<u32>` - Global index buffer.
/// - `&mut Vec<QuantizedSkinVertex3D>` - Global skin sidecar.
///
/// # Returns
///
/// - `MeshPrototype` - Packed pickup crate prototype.
fn pack_pickup_crate(
    verts: &mut Vec<QuantizedVertex3D>,
    inds: &mut Vec<u32>,
    skin_vertices: &mut Vec<QuantizedSkinVertex3D>,
) -> MeshPrototype {
    let mut parts: Vec<([f32; 3], [f32; 3], MaterialId)> = Vec::with_capacity(5);
    push_part(
        &mut parts,
        [-0.42, -0.42, -0.42],
        [0.42, 0.42, 0.42],
        MaterialId::NeonCyan,
    );
    push_part(
        &mut parts,
        [-0.48, -0.14, -0.48],
        [0.48, 0.14, 0.48],
        MaterialId::ChromeAlloy,
    );
    push_part(
        &mut parts,
        [-0.14, -0.48, -0.48],
        [0.14, 0.48, 0.48],
        MaterialId::CarPaintGold,
    );
    pack_multipart_prototype(&parts, verts, inds, skin_vertices)
}

/// Builds the complete GPU mesh library from all 27 Blender 5.3.0 `.glb` models, procedural prototypes, and static terrain.
///
/// # Arguments
///
/// - `&CityWorld` - Generated 3072m Manhattan metropolis layout.
///
/// # Returns
///
/// - `AssetMeshLibrary` - GPU-resident mesh library with zero-copy `Arc<GpuPbrMeshBuffer>`.
pub(crate) fn build_asset_mesh_library(city: &CityWorld) -> AssetMeshLibrary {
    let mut verts: Vec<QuantizedVertex3D> = Vec::with_capacity(348_000);
    let mut inds: Vec<u32> = Vec::with_capacity(696_000);
    let mut skin_vertices: Vec<QuantizedSkinVertex3D> = Vec::with_capacity(348_000);
    let extra_base_idx: u32 = ENTITY_MAT_INDEX + 1;
    let mut extra_materials: Vec<GpuMaterialData3D> = Vec::with_capacity(64);
    let p_box: MeshPrototype = pack_unit_box(&mut verts, &mut inds, &mut skin_vertices);
    let mut prototypes: Vec<MeshPrototype> = Vec::with_capacity(33);
    prototypes.push(p_box);
    for &(_name, glb_bytes) in &ALL_BLENDER_GLBS {
        let proto: MeshPrototype = pack_blender_glb(
            glb_bytes,
            &mut verts,
            &mut inds,
            &mut skin_vertices,
            &mut extra_materials,
            extra_base_idx,
        );
        prototypes.push(proto);
    }
    prototypes.push(pack_sport_bike(&mut verts, &mut inds, &mut skin_vertices));
    prototypes.push(pack_heavy_truck(&mut verts, &mut inds, &mut skin_vertices));
    prototypes.push(pack_traffic_light(
        &mut verts,
        &mut inds,
        &mut skin_vertices,
    ));
    prototypes.push(pack_fuel_barrel(&mut verts, &mut inds, &mut skin_vertices));
    prototypes.push(pack_pickup_crate(&mut verts, &mut inds, &mut skin_vertices));
    let static_bmin: [f32; 3] = [-1800.0, -8.0, -1800.0];
    let static_bext: [f32; 3] = [3600.0, 260.0, 3600.0];
    let mut buckets: HashMap<MaterialId, (Vec<QuantizedVertex3D>, Vec<u32>)> = HashMap::new();
    for piece in city.get_static_boxes() {
        push_static_box(
            &mut buckets,
            piece.get_material(),
            piece.get_min(),
            piece.get_max(),
            static_bmin,
            static_bext,
            piece.get_uv_scale(),
        );
    }
    let mut static_slices: Vec<PackedSubMesh> = Vec::with_capacity(buckets.len());
    let mut static_triangles: usize = 0;
    for &mat in &ALL_MATERIALS {
        if let Some((bv, bi)) = buckets.remove(&mat) {
            if bi.is_empty() {
                continue;
            }
            let base_vertex: u32 = verts.len() as u32;
            let index_start: u32 = inds.len() as u32;
            let count: u32 = bi.len() as u32;
            verts.extend_from_slice(&bv);
            skin_vertices.resize(
                skin_vertices.len() + bv.len(),
                QuantizedSkinVertex3D::default(),
            );
            for &idx in &bi {
                inds.push(base_vertex + idx);
            }
            static_triangles += bi.len() / 3;
            static_slices.push(PackedSubMesh::new(
                mat.index() as u32,
                mat.is_translucent(),
                0,
                index_start,
                count,
            ));
        }
    }
    let mut buf: GpuPbrMeshBuffer = GpuPbrMeshBuffer::default();
    buf.set_revision(1);
    buf.set_vertices(verts);
    buf.set_skin_vertices(skin_vertices);
    buf.set_indices(inds);
    buf.set_mesh_bounds_min(vec![[static_bmin[0], static_bmin[1], static_bmin[2], 0.0]]);
    buf.set_mesh_bounds_extent(vec![[static_bext[0], static_bext[1], static_bext[2], 0.0]]);
    AssetMeshLibrary {
        prototypes,
        extra_materials,
        static_slices,
        static_bounds_min: static_bmin,
        static_bounds_extent: static_bext,
        static_triangles,
        gpu_buffer: Arc::new(buf),
    }
}
