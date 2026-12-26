use super::*;

/// Deterministic 2D integer hash returning a normalized value in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `i32` - Grid X index.
/// - `i32` - Grid Y index.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
/// - `f32` - Normalized hash value.
fn hash2i(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut n: u32 = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Clamped smoothstep interpolation curve.
///
/// # Arguments
///
/// - `f32` - Input parameter.
///
/// # Returns
///
/// - `f32` - Smoothed value in `[0.0, 1.0]`.
fn smoothstep(t: f32) -> f32 {
    let c: f32 = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// Scalar linear interpolation.
///
/// # Arguments
///
/// - `f32` - Start scalar.
/// - `f32` - End scalar.
/// - `f32` - Blend factor.
///
/// # Returns
///
/// - `f32` - Interpolated scalar.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// RGB vector linear interpolation.
///
/// # Arguments
///
/// - `[f32; 3]` - Start RGB triplet.
/// - `[f32; 3]` - End RGB triplet.
/// - `f32` - Blend factor.
///
/// # Returns
///
/// - `[f32; 3]` - Interpolated RGB triplet.
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

/// Converts normalized sRGB RGB channels and byte alpha into RGBA8 texels matching the shader `pow(c, 2.2)` sRGB decode.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized sRGB RGB values in `[0.0, 1.0]`.
/// - `u8` - Alpha channel byte.
///
/// # Returns
///
/// - `[u8; 4]` - Packed RGBA8 texel.
fn pack_rgba(rgb: [f32; 3], a: u8) -> [u8; 4] {
    [
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        a,
    ]
}

/// Packs metallic and roughness scalars into a glTF metallic-roughness RGBA8 texel.
///
/// # Arguments
///
/// - `f32` - Metallic factor in `[0.0, 1.0]`.
/// - `f32` - Roughness factor in `[0.02, 0.99]`.
///
/// # Returns
///
/// - `[u8; 4]` - Packed MR texel (`G = roughness`, `B = metallic`).
fn pack_mr(metallic: f32, roughness: f32) -> [u8; 4] {
    let g: u8 = (roughness.clamp(0.02, 0.99) * 255.0).round() as u8;
    let b: u8 = (metallic.clamp(0.0, 1.0) * 255.0).round() as u8;
    [0, g, b, 255]
}

/// Periodic seamless 2D value noise over `[0, 1)^2`.
///
/// # Arguments
///
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Tile frequency.
/// - `u32` - Seed.
///
/// # Returns
///
/// - `f32` - Noise sample in `[0.0, 1.0]`.
fn tile_value_noise(u: f32, v: f32, freq: u32, seed: u32) -> f32 {
    let f: i32 = freq.max(1) as i32;
    let fx: f32 = u * f as f32;
    let fy: f32 = v * f as f32;
    let x0: i32 = fx.floor() as i32;
    let y0: i32 = fy.floor() as i32;
    let tx: f32 = smoothstep(fx - x0 as f32);
    let ty: f32 = smoothstep(fy - y0 as f32);
    let ix0: i32 = x0.rem_euclid(f);
    let iy0: i32 = y0.rem_euclid(f);
    let ix1: i32 = (ix0 + 1) % f;
    let iy1: i32 = (iy0 + 1) % f;
    let v00: f32 = hash2i(ix0, iy0, seed);
    let v10: f32 = hash2i(ix1, iy0, seed);
    let v01: f32 = hash2i(ix0, iy1, seed);
    let v11: f32 = hash2i(ix1, iy1, seed);
    lerp(lerp(v00, v10, tx), lerp(v01, v11, tx), ty)
}

/// Seamless multi-octave fBm noise over `[0, 1)^2`.
///
/// # Arguments
///
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Base frequency.
/// - `u32` - Number of octaves.
/// - `u32` - Seed.
///
/// # Returns
///
/// - `f32` - Fractal noise value in `[0.0, 1.0]`.
fn tile_fbm(u: f32, v: f32, base_freq: u32, octaves: u32, seed: u32) -> f32 {
    let mut sum: f32 = 0.0;
    let mut amp: f32 = 0.5;
    let mut norm: f32 = 0.0;
    let mut freq: u32 = base_freq.max(1);
    for oct in 0..octaves {
        sum += tile_value_noise(u, v, freq, seed.wrapping_add(oct * 131)) * amp;
        norm += amp;
        amp *= 0.5;
        freq = freq.saturating_mul(2);
    }
    if norm > 0.0 { sum / norm } else { 0.5 }
}

/// Computes seamless Sobel tangent-space Normal map and cavity AO map from a scalar heightfield.
///
/// # Arguments
///
/// - `&[f32]` - Scalar heightfield of length `PBR_TEX_SIZE * PBR_TEX_SIZE`.
/// - `f32` - Normal-map slope strength.
///
/// # Returns
///
/// - `(Vec<u8>, Vec<u8>)` - Tangent normal RGBA8 buffer and cavity AO RGBA8 buffer.
pub(crate) fn build_maps_from_height(height: &[f32], strength: f32) -> (Vec<u8>, Vec<u8>) {
    let s: usize = PBR_TEX_SIZE;
    let mask: usize = s - 1;
    let mut normal: Vec<u8> = vec![0_u8; s * s * 4];
    let mut ao: Vec<u8> = vec![255_u8; s * s * 4];
    for y in 0..s {
        let ym: usize = (y + s - 1) & mask;
        let yp: usize = (y + 1) & mask;
        let ym2: usize = (y + s - 3) & mask;
        let yp2: usize = (y + 3) & mask;
        for x in 0..s {
            let xm: usize = (x + s - 1) & mask;
            let xp: usize = (x + 1) & mask;
            let xm2: usize = (x + s - 3) & mask;
            let xp2: usize = (x + 3) & mask;
            let tl: f32 = height[ym * s + xm];
            let tc: f32 = height[ym * s + x];
            let tr: f32 = height[ym * s + xp];
            let ml: f32 = height[y * s + xm];
            let mc: f32 = height[y * s + x];
            let mr: f32 = height[y * s + xp];
            let bl: f32 = height[yp * s + xm];
            let bc: f32 = height[yp * s + x];
            let br: f32 = height[yp * s + xp];
            let gx: f32 = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
            let gy: f32 = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);
            let nx: f32 = -gx * strength;
            let ny: f32 = -gy * strength;
            let inv: f32 = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
            let off: usize = (y * s + x) * 4;
            normal[off] = ((nx * inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 1] = ((ny * inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 2] = ((inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 3] = 255;
            let ring_avg: f32 = (height[ym2 * s + x]
                + height[yp2 * s + x]
                + height[y * s + xm2]
                + height[y * s + xp2]
                + tc
                + bc
                + ml
                + mr)
                * 0.125;
            let cavity: f32 = (ring_avg - mc).clamp(0.0, 0.55);
            let ao_u8: u8 = ((1.0 - cavity * 1.45).clamp(0.30, 1.0) * 255.0).round() as u8;
            ao[off] = ao_u8;
            ao[off + 1] = ao_u8;
            ao[off + 2] = ao_u8;
            ao[off + 3] = 255;
        }
    }
    (normal, ao)
}

/// Performs a 2x2 box-filter mipmap downsample on an RGBA8 image.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel buffer.
/// - `usize` - Source width in pixels.
/// - `usize` - Source height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Half-resolution RGBA8 pixel buffer.
fn downsample_rgba8_box(src: &[u8], src_w: usize, src_h: usize) -> Vec<u8> {
    let dst_w: usize = (src_w / 2).max(1);
    let dst_h: usize = (src_h / 2).max(1);
    let mut dst: Vec<u8> = vec![0_u8; dst_w * dst_h * 4];
    for y in 0..dst_h {
        let sy0: usize = (y * 2).min(src_h - 1);
        let sy1: usize = (sy0 + 1).min(src_h - 1);
        for x in 0..dst_w {
            let sx0: usize = (x * 2).min(src_w - 1);
            let sx1: usize = (sx0 + 1).min(src_w - 1);
            let i00: usize = (sy0 * src_w + sx0) * 4;
            let i10: usize = (sy0 * src_w + sx1) * 4;
            let i01: usize = (sy1 * src_w + sx0) * 4;
            let i11: usize = (sy1 * src_w + sx1) * 4;
            let o: usize = (y * dst_w + x) * 4;
            for c in 0..4_usize {
                let sum: u32 = src[i00 + c] as u32
                    + src[i10 + c] as u32
                    + src[i01 + c] as u32
                    + src[i11 + c] as u32;
                dst[o + c] = ((sum + 2) >> 2) as u8;
            }
        }
    }
    dst
}

/// Generates a full mipmap upload chain for a single 512x512 RGBA8 texture slot.
///
/// # Arguments
///
/// - `&mut Vec<GpuTextureMipUpload>` - Output mip upload list.
/// - `u32` - Target texture slot index.
/// - `bool` - Whether the texture uses sRGB encoding.
/// - `Vec<u8>` - Level-0 RGBA8 pixel data.
fn push_mip_chain(
    uploads: &mut Vec<GpuTextureMipUpload>,
    slot: u32,
    is_srgb: bool,
    mut data: Vec<u8>,
) {
    let mut levels: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(11);
    let mut w: usize = PBR_TEX_SIZE;
    let mut h: usize = PBR_TEX_SIZE;
    loop {
        levels.push((w as u32, h as u32, data.clone()));
        if w == 1 && h == 1 {
            break;
        }
        data = downsample_rgba8_box(&data, w, h);
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    let total: u8 = levels.len() as u8;
    for (mip, (lw, lh, rgba8)) in levels.into_iter().enumerate() {
        let mut up: GpuTextureMipUpload = GpuTextureMipUpload::default();
        up.set_texture_slot(slot);
        up.set_mip_level(mip as u8);
        up.set_total_mip_levels(total);
        up.set_is_srgb(is_srgb);
        up.set_min_lod_clamp(0);
        up.set_width(lw);
        up.set_height(lh);
        up.set_rgba8(rgba8);
        uploads.push(up);
    }
}

/// Synthesizes a 512x512 seamless photorealistic contemporary Manhattan 5-map PBR texture bundle for `mat`.
///
/// # Arguments
///
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
///
/// - `RawPbrSet` - Synthesized albedo, MR, normal, AO, and emissive buffers.
fn synthesize_material(mat: MaterialId) -> RawPbrSet {
    let s: usize = PBR_TEX_SIZE;
    let mut albedo: Vec<u8> = vec![0_u8; s * s * 4];
    let mut mr: Vec<u8> = vec![0_u8; s * s * 4];
    let mut emissive: Vec<u8> = vec![0_u8; s * s * 4];
    let mut height: Vec<f32> = vec![0.5_f32; s * s];
    let seed: u32 = (mat.index() as u32 + 1) * 7919;
    let normal_strength: f32 = match mat {
        MaterialId::CarGlass | MaterialId::ChromeAlloy => 0.28,
        MaterialId::OceanWater => 0.56,
        MaterialId::CarPaintCrimson
        | MaterialId::CarPaintCyan
        | MaterialId::CarPaintGold
        | MaterialId::CarPaintPolice => 0.18,
        MaterialId::GlassSkyscraper | MaterialId::MarblePlaza => 0.72,
        MaterialId::NeonPink | MaterialId::NeonGold => 0.40,
        MaterialId::AsphaltRoad | MaterialId::AsphaltCrosswalk => 1.35,
        MaterialId::BeachSand => 2.65,
        _ => 1.95,
    };
    for y in 0..s {
        let v: f32 = y as f32 / s as f32;
        for x in 0..s {
            let u: f32 = x as f32 / s as f32;
            let idx: usize = y * s + x;
            let off: usize = idx * 4;
            let f1: f32 = tile_fbm(u, v, 8, 4, seed);
            let f2: f32 = tile_fbm(u, v, 28, 3, seed ^ 0xA5A5);
            let grit: f32 = hash2i(x as i32, y as i32, seed ^ 0x51C3);
            let (rgb, alpha, metallic, rough, h_val, em_rgb): (
                [f32; 3],
                u8,
                f32,
                f32,
                f32,
                [f32; 3],
            ) = match mat {
                MaterialId::AsphaltRoad => {
                    let center_yellow: bool =
                        (u - 0.486).abs() < 0.010 || (u - 0.514).abs() < 0.010;
                    let lane_dash: bool = ((u - 0.25).abs() < 0.008 || (u - 0.75).abs() < 0.008)
                        && (v * 4.0).fract() < 0.46;
                    let edge_white: bool = u < 0.022 || u > 0.978;
                    let track_dist: f32 = (u - 0.16)
                        .abs()
                        .min((u - 0.34).abs())
                        .min((u - 0.66).abs())
                        .min((u - 0.84).abs());
                    let tire_wear: f32 = 1.0 - smoothstep((track_dist - 0.015) / 0.065);
                    let agg: f32 = f2 * 0.65 + grit * 0.35;
                    let base: [f32; 3] = lerp3([0.408, 0.408, 0.396], [0.494, 0.486, 0.471], agg);
                    let road_col: [f32; 3] = lerp3(
                        base,
                        [0.356, 0.354, 0.344],
                        tire_wear * 0.52 + (1.0 - f1) * 0.14,
                    );
                    let paint_wear: f32 = smoothstep((f2 - 0.24) * 2.2);
                    if center_yellow {
                        let col: [f32; 3] =
                            lerp3(road_col, [0.780, 0.635, 0.290], 0.72 + paint_wear * 0.24);
                        (col, 255, 0.0, 0.82, 0.50 + agg * 0.10, [0.0; 3])
                    } else if lane_dash || edge_white {
                        let col: [f32; 3] =
                            lerp3(road_col, [0.831, 0.824, 0.800], 0.70 + paint_wear * 0.26);
                        (col, 255, 0.0, 0.84, 0.50 + agg * 0.10, [0.0; 3])
                    } else {
                        let r_val: f32 = lerp(0.91, 0.84, tire_wear * 0.65 + (1.0 - agg) * 0.20);
                        (
                            road_col,
                            255,
                            0.0,
                            r_val,
                            0.42 + f2 * 0.20 + grit * 0.08,
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::AsphaltCrosswalk => {
                    let stripe: bool = (u * 8.0).fract() < 0.44 && v > 0.10 && v < 0.90;
                    let agg: f32 = f2 * 0.65 + grit * 0.35;
                    let base: [f32; 3] = lerp3([0.408, 0.408, 0.396], [0.494, 0.486, 0.471], agg);
                    let wear: f32 = smoothstep((f1 * 0.6 + f2 * 0.4 - 0.22) * 2.1);
                    if stripe {
                        let col: [f32; 3] = lerp3(base, [0.831, 0.824, 0.800], 0.68 + wear * 0.28);
                        (col, 255, 0.0, 0.82, 0.52 + agg * 0.08, [0.0; 3])
                    } else {
                        (
                            base,
                            255,
                            0.0,
                            0.88 + (1.0 - f1) * 0.04,
                            0.42 + f2 * 0.20 + grit * 0.08,
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::SidewalkConcrete => {
                    let sx: i32 = (u * 4.0).floor() as i32;
                    let sy: i32 = (v * 4.0).floor() as i32;
                    let gx: f32 = (u * 4.0).fract();
                    let gy: f32 = (v * 4.0).fract();
                    let seam: bool = gx < 0.022 || gy < 0.022;
                    let edge_ao: f32 =
                        1.0 - smoothstep((gx.min(1.0 - gx).min(gy.min(1.0 - gy)) - 0.022) / 0.060);
                    let slab_var: f32 = hash2i(sx, sy, seed + 17);
                    let grain: f32 = f1 * 0.45 + f2 * 0.35 + grit * 0.20;
                    let base: [f32; 3] = lerp3(
                        [0.522, 0.518, 0.502],
                        [0.604, 0.596, 0.576],
                        grain * 0.72 + slab_var * 0.28,
                    );
                    let weathered: [f32; 3] = lerp3(base, [0.435, 0.430, 0.418], edge_ao * 0.28);
                    let col: [f32; 3] = if seam {
                        [0.330, 0.326, 0.316]
                    } else {
                        weathered
                    };
                    (
                        col,
                        255,
                        0.0,
                        if seam { 0.94 } else { 0.90 },
                        if seam {
                            0.22
                        } else {
                            0.58 + f2 * 0.10 + grit * 0.04
                        },
                        [0.0; 3],
                    )
                }
                MaterialId::GlassSkyscraper => {
                    let cell_u: f32 = (u * 8.0).fract();
                    let cell_v: f32 = (v * 10.0).fract();
                    let mullion: bool = cell_u < 0.075 || cell_u > 0.945;
                    let spandrel: bool = cell_v < 0.20;
                    let cid_x: i32 = (u * 8.0).floor() as i32;
                    let cid_y: i32 = (v * 10.0).floor() as i32;
                    let lit_roll: f32 = hash2i(cid_x, cid_y, seed + 55);
                    let pane_var: f32 = hash2i(cid_x, cid_y, seed + 23);
                    if mullion {
                        ([0.282, 0.310, 0.337], 255, 0.78, 0.28, 0.78, [0.0; 3])
                    } else if spandrel {
                        let sp_col: [f32; 3] =
                            lerp3([0.195, 0.220, 0.248], [0.248, 0.276, 0.304], f2);
                        (sp_col, 255, 0.48, 0.36, 0.64, [0.0; 3])
                    } else {
                        let grad: f32 = (cell_v - 0.20) / 0.80;
                        let blind_cutoff: f32 = 0.64 + pane_var * 0.26;
                        let behind_blind: bool = cell_v > blind_cutoff;
                        let steel_glass: [f32; 3] = lerp3(
                            [0.337, 0.420, 0.490],
                            [0.400, 0.478, 0.553],
                            grad * 0.65 + pane_var * 0.35,
                        );
                        let pane_col: [f32; 3] = if behind_blind {
                            lerp3(steel_glass, [0.240, 0.282, 0.320], 0.42)
                        } else {
                            lerp3(steel_glass, [0.290, 0.360, 0.425], f1 * 0.28)
                        };
                        let blind_dim: f32 = if behind_blind { 0.34 } else { 1.0 };
                        let em: [f32; 3] = if lit_roll > 0.63 {
                            let warm: [f32; 3] = lerp3(
                                [0.910, 0.745, 0.471],
                                [0.839, 0.761, 0.604],
                                hash2i(cid_x, cid_y, seed + 99),
                            );
                            [
                                warm[0] * blind_dim * 0.85,
                                warm[1] * blind_dim * 0.85,
                                warm[2] * blind_dim * 0.85,
                            ]
                        } else {
                            [0.0; 3]
                        };
                        let r_glass: f32 = lerp(0.10, 0.16, pane_var * 0.6 + f2 * 0.4);
                        (pane_col, 255, 0.72, r_glass, 0.40, em)
                    }
                }
                MaterialId::ArtDecoStucco => {
                    let cell_u: f32 = (u * 6.0).fract();
                    let cell_v: f32 = (v * 8.0).fract();
                    let win_frame: bool =
                        (0.18..=0.82).contains(&cell_u) && (0.18..=0.82).contains(&cell_v);
                    let in_window: bool =
                        (0.24..=0.76).contains(&cell_u) && (0.24..=0.76).contains(&cell_v);
                    let sash_bar: bool = in_window
                        && ((cell_u - 0.50).abs() < 0.025 || (cell_v - 0.52).abs() < 0.025);
                    let cornice: bool = cell_v < 0.075;
                    let course_seam: bool = (v * 16.0).fract() < 0.04;
                    let base: [f32; 3] = lerp3(
                        [0.667, 0.620, 0.537],
                        [0.702, 0.671, 0.596],
                        f1 * 0.65 + f2 * 0.25 + grit * 0.10,
                    );
                    if cornice {
                        ([0.620, 0.580, 0.506], 255, 0.0, 0.84, 0.80, [0.0; 3])
                    } else if in_window && !sash_bar {
                        let wx: i32 = (u * 6.0).floor() as i32;
                        let wy: i32 = (v * 8.0).floor() as i32;
                        let lit: bool = hash2i(wx, wy, seed + 71) > 0.62;
                        let em: [f32; 3] = if lit { [0.910, 0.745, 0.471] } else { [0.0; 3] };
                        ([0.165, 0.195, 0.228], 255, 0.26, 0.14, 0.24, em)
                    } else if win_frame {
                        ([0.235, 0.240, 0.248], 255, 0.18, 0.52, 0.38, [0.0; 3])
                    } else {
                        let col: [f32; 3] = if course_seam {
                            [0.545, 0.506, 0.440]
                        } else {
                            base
                        };
                        (
                            col,
                            255,
                            0.0,
                            0.82,
                            if course_seam { 0.42 } else { 0.58 + f2 * 0.12 },
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::NeonPink => {
                    let edge_u: bool = u < 0.06 || u > 0.94;
                    let edge_v: bool = v < 0.06 || v > 0.94;
                    let bezel: bool = edge_u || edge_v;
                    let col: [f32; 3] = if bezel {
                        [0.440, 0.180, 0.155]
                    } else {
                        lerp3(
                            [0.627, 0.314, 0.267],
                            [0.784, 0.180, 0.149],
                            0.72 + f2 * 0.28,
                        )
                    };
                    let em: [f32; 3] = if bezel {
                        [0.420, 0.140, 0.120]
                    } else {
                        [0.929, 0.317, 0.278]
                    };
                    (col, 255, 0.05, 0.28, if bezel { 0.46 } else { 0.62 }, em)
                }
                MaterialId::NeonCyan => {
                    let gx: f32 = (u * 4.0).fract();
                    let gy: f32 = (v * 4.0).fract();
                    let mold_y: bool = gy < 0.045 || gy > 0.955;
                    let molding: bool = gx < 0.045 || mold_y;
                    let base: [f32; 3] = lerp3(
                        [0.275, 0.306, 0.337],
                        [0.353, 0.380, 0.408],
                        f1 * 0.60 + f2 * 0.40,
                    );
                    let col: [f32; 3] = if molding { [0.220, 0.246, 0.272] } else { base };
                    (
                        col,
                        255,
                        0.18,
                        0.54,
                        if molding { 0.38 } else { 0.58 + f2 * 0.08 },
                        [0.0; 3],
                    )
                }
                MaterialId::NeonGold => {
                    let col: [f32; 3] = lerp3(
                        [0.910, 0.745, 0.471],
                        [0.957, 0.871, 0.698],
                        f1 * 0.55 + f2 * 0.45,
                    );
                    (col, 255, 0.05, 0.20, 0.58, [1.0, 0.893, 0.674])
                }
                MaterialId::BeachSand => {
                    let row_i: i32 = (v * 16.0).floor() as i32;
                    let col_f: f32 = u * 10.0 + if row_i % 2 == 0 { 0.0 } else { 0.5 };
                    let col_i: i32 = col_f.floor() as i32;
                    let bx: f32 = col_f.fract();
                    let by: f32 = (v * 16.0).fract();
                    let edge_x: f32 = bx.min(1.0 - bx);
                    let edge_y: f32 = by.min(1.0 - by);
                    let mortar: bool = edge_x < 0.075 || edge_y < 0.095;
                    let stone_var: f32 = hash2i(col_i, row_i, seed + 43);
                    let dome: f32 =
                        smoothstep((edge_x - 0.075) / 0.18) * smoothstep((edge_y - 0.095) / 0.18);
                    let stone_col: [f32; 3] = lerp3(
                        [0.306, 0.290, 0.278],
                        [0.447, 0.431, 0.412],
                        stone_var * 0.62 + f2 * 0.28 + grit * 0.10,
                    );
                    let col: [f32; 3] = if mortar {
                        [0.215, 0.206, 0.198]
                    } else {
                        lerp3([0.265, 0.254, 0.244], stone_col, 0.45 + dome * 0.55)
                    };
                    (
                        col,
                        255,
                        0.0,
                        if mortar { 0.92 } else { 0.78 },
                        if mortar {
                            0.16
                        } else {
                            0.46 + dome * 0.30 + f2 * 0.08
                        },
                        [0.0; 3],
                    )
                }
                MaterialId::OceanWater => {
                    let w1: f32 = (u * TAU * 4.0 + v * TAU * 2.0 + f1 * 2.8).sin();
                    let w2: f32 = (u * TAU * 3.0 - v * TAU * 6.0 + f2 * 2.4).cos();
                    let w3: f32 = (u * TAU * 9.0 + v * TAU * 7.0 + f2 * 1.9).sin();
                    let wave: f32 = (w1 * 0.42 + w2 * 0.38 + w3 * 0.20) * 0.5 + 0.5;
                    let col: [f32; 3] = lerp3([0.196, 0.239, 0.259], [0.316, 0.412, 0.502], wave);
                    (col, 228, 0.0, 0.15, 0.36 + wave * 0.28, [0.0; 3])
                }
                MaterialId::ParkGrass => {
                    let tuft: f32 = f1 * 0.50 + f2 * 0.32 + grit * 0.18;
                    let col: [f32; 3] = lerp3([0.275, 0.325, 0.205], [0.355, 0.405, 0.260], tuft);
                    (
                        col,
                        255,
                        0.0,
                        0.88,
                        0.36 + f2 * 0.34 + grit * 0.12,
                        [0.0; 3],
                    )
                }
                MaterialId::PalmBark => {
                    let fissure: f32 = tile_fbm(u * 3.0, v * 0.65, 10, 4, seed + 29);
                    let plate: f32 = smoothstep((fissure - 0.36) * 2.4);
                    let col: [f32; 3] = lerp3(
                        [0.248, 0.226, 0.208],
                        [0.378, 0.352, 0.326],
                        plate * 0.70 + f2 * 0.30,
                    );
                    (
                        col,
                        255,
                        0.0,
                        0.92,
                        0.24 + plate * 0.52 + f2 * 0.14,
                        [0.0; 3],
                    )
                }
                MaterialId::PalmFrond => {
                    let cluster: f32 = tile_fbm(u, v, 14, 4, seed + 61);
                    let dapple: f32 = cluster * 0.65 + f2 * 0.25 + grit * 0.10;
                    let col: [f32; 3] = lerp3([0.268, 0.312, 0.192], [0.376, 0.365, 0.204], dapple);
                    (col, 255, 0.0, 0.82, 0.32 + cluster * 0.44, [0.0; 3])
                }
                MaterialId::BrickWarehouse => {
                    let cell_u: f32 = (u * 4.0).fract();
                    let cell_v: f32 = (v * 4.0).fract();
                    let lintel: bool = (0.22..=0.78).contains(&cell_u)
                        && ((0.14..=0.22).contains(&cell_v) || (0.78..=0.84).contains(&cell_v));
                    let win_frame: bool =
                        (0.24..=0.76).contains(&cell_u) && (0.22..=0.78).contains(&cell_v);
                    let in_window: bool =
                        (0.28..=0.72).contains(&cell_u) && (0.26..=0.74).contains(&cell_v);
                    let muntin: bool = in_window
                        && ((cell_u - 0.50).abs() < 0.020 || (cell_v - 0.50).abs() < 0.022);
                    if in_window && !muntin {
                        let wx: i32 = (u * 4.0).floor() as i32;
                        let wy: i32 = (v * 4.0).floor() as i32;
                        let lit: bool = hash2i(wx, wy, seed + 83) > 0.60;
                        let em: [f32; 3] = if lit { [0.910, 0.745, 0.471] } else { [0.0; 3] };
                        ([0.150, 0.172, 0.196], 255, 0.22, 0.16, 0.22, em)
                    } else if win_frame {
                        ([0.228, 0.222, 0.218], 255, 0.12, 0.58, 0.36, [0.0; 3])
                    } else if lintel {
                        ([0.556, 0.525, 0.474], 255, 0.0, 0.86, 0.76, [0.0; 3])
                    } else {
                        let row_i: i32 = (v * 20.0).floor() as i32;
                        let bcol_f: f32 = u * 10.0 + if row_i % 2 == 0 { 0.0 } else { 0.5 };
                        let bcol_i: i32 = bcol_f.floor() as i32;
                        let bx: f32 = bcol_f.fract();
                        let by: f32 = (v * 20.0).fract();
                        let mortar: bool = bx < 0.055 || by < 0.095;
                        let b_var: f32 = hash2i(bcol_i, row_i, seed + 37);
                        let brick_col: [f32; 3] = lerp3(
                            [0.494, 0.392, 0.333],
                            [0.506, 0.357, 0.271],
                            b_var * 0.65 + f1 * 0.35,
                        );
                        let col: [f32; 3] = if mortar {
                            [0.525, 0.506, 0.474]
                        } else {
                            lerp3(brick_col, [0.395, 0.285, 0.232], f2 * 0.32)
                        };
                        (
                            col,
                            255,
                            0.0,
                            if mortar { 0.92 } else { 0.86 },
                            if mortar { 0.28 } else { 0.62 + f2 * 0.12 },
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::WoodDock => {
                    let plank_i: i32 = (v * 8.0).floor() as i32;
                    let seam: bool = (v * 8.0).fract() < 0.045;
                    let plank_var: f32 = hash2i(plank_i, 0, seed + 19);
                    let grain: f32 = tile_fbm(u * 0.6, v * 8.0, 8, 3, seed + 19);
                    let col: [f32; 3] = if seam {
                        [0.245, 0.232, 0.222]
                    } else {
                        lerp3(
                            [0.392, 0.369, 0.353],
                            [0.455, 0.431, 0.416],
                            grain * 0.58 + plank_var * 0.42,
                        )
                    };
                    (
                        col,
                        255,
                        0.0,
                        0.84,
                        if seam { 0.20 } else { 0.56 + grain * 0.16 },
                        [0.0; 3],
                    )
                }
                MaterialId::MarblePlaza => {
                    let bay_u: f32 = (u * 4.0).fract();
                    let bay_v: f32 = (v * 2.0).fract();
                    let pier: bool = !(0.12..=0.88).contains(&bay_u);
                    let fascia: bool = (0.76..=0.92).contains(&bay_v) && !pier;
                    let cornice: bool = bay_v > 0.92 || bay_v < 0.08;
                    let shop_glass: bool =
                        (0.16..=0.84).contains(&bay_u) && (0.10..=0.72).contains(&bay_v);
                    let mullion: bool = shop_glass
                        && ((bay_u - 0.50).abs() < 0.022 || (bay_v - 0.58).abs() < 0.018);
                    let limestone: [f32; 3] = lerp3(
                        [0.678, 0.635, 0.562],
                        [0.758, 0.726, 0.664],
                        f1 * 0.58 + f2 * 0.42,
                    );
                    if cornice {
                        (
                            lerp3(limestone, [0.545, 0.520, 0.478], 0.35),
                            255,
                            0.0,
                            0.78,
                            0.74,
                            [0.0; 3],
                        )
                    } else if fascia {
                        let slate: [f32; 3] =
                            lerp3([0.268, 0.300, 0.332], [0.338, 0.366, 0.394], f2);
                        (slate, 255, 0.16, 0.52, 0.68, [0.0; 3])
                    } else if mullion {
                        ([0.195, 0.212, 0.228], 255, 0.48, 0.42, 0.60, [0.0; 3])
                    } else if shop_glass {
                        let bay_i: i32 = (u * 4.0).floor() as i32;
                        let row_i: i32 = (v * 2.0).floor() as i32;
                        let warm_roll: f32 = hash2i(bay_i, row_i, seed + 83);
                        let interior_depth: f32 = (bay_v - 0.10) / 0.62;
                        let glass_day: [f32; 3] = lerp3(
                            [0.245, 0.285, 0.320],
                            [0.375, 0.435, 0.488],
                            interior_depth * 0.65 + f1 * 0.35,
                        );
                        let shelf_band: f32 = if (bay_v * 5.0).fract() < 0.16 {
                            0.72
                        } else {
                            1.0
                        };
                        let em: [f32; 3] = if warm_roll > 0.16 {
                            let c: [f32; 3] = lerp3(
                                [0.955, 0.785, 0.485],
                                [0.890, 0.735, 0.490],
                                hash2i(bay_i, row_i, seed + 127),
                            );
                            [c[0] * shelf_band, c[1] * shelf_band, c[2] * shelf_band]
                        } else {
                            [0.0; 3]
                        };
                        (glass_day, 255, 0.34, 0.12, 0.30, em)
                    } else {
                        let joint: bool = (v * 8.0).fract() < 0.035;
                        let col: [f32; 3] = if joint {
                            [0.540, 0.515, 0.472]
                        } else {
                            limestone
                        };
                        (
                            col,
                            255,
                            0.0,
                            if joint { 0.88 } else { 0.80 },
                            if joint { 0.38 } else { 0.62 + f2 * 0.08 },
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::StuntRamp => {
                    let edge_caution: bool = (u < 0.085 || u > 0.915) && (v * 8.0).fract() < 0.55;
                    let seam: bool = (v * 6.0).fract() < 0.03;
                    let steel: [f32; 3] = lerp3(
                        [0.395, 0.418, 0.435],
                        [0.468, 0.490, 0.506],
                        f1 * 0.55 + f2 * 0.45,
                    );
                    if edge_caution {
                        let col: [f32; 3] = lerp3(steel, [0.780, 0.635, 0.290], 0.78);
                        (col, 255, 0.12, 0.68, 0.54 + f2 * 0.08, [0.0; 3])
                    } else {
                        let col: [f32; 3] = if seam { [0.295, 0.312, 0.326] } else { steel };
                        (
                            col,
                            255,
                            0.45,
                            0.50,
                            if seam { 0.36 } else { 0.52 + f2 * 0.10 },
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::CarPaintCrimson => {
                    let flake: f32 = grit * 0.03;
                    (
                        [0.369 + flake, 0.172 + flake * 0.4, 0.184 + flake * 0.4],
                        255,
                        0.52,
                        0.20,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintCyan => {
                    let flake: f32 = grit * 0.035;
                    (
                        [0.612 + flake, 0.635 + flake, 0.659 + flake],
                        255,
                        0.76,
                        0.20,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintGold => {
                    let flake: f32 = grit * 0.025;
                    (
                        [0.835 + flake, 0.650 + flake, 0.185 + flake * 0.3],
                        255,
                        0.16,
                        0.24,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintPolice => {
                    let blue_band: bool = (0.18..=0.30).contains(&u) || (0.70..=0.82).contains(&u);
                    let col: [f32; 3] = if blue_band {
                        [0.157, 0.306, 0.478]
                    } else {
                        [0.839, 0.847, 0.855]
                    };
                    (col, 255, 0.18, 0.26, 0.52, [0.0; 3])
                }
                MaterialId::CarGlass => ([0.203, 0.245, 0.278], 255, 0.18, 0.05, 0.50, [0.0; 3]),
                MaterialId::ChromeAlloy => {
                    let brush: f32 = lerp(0.471, 0.643, f2 * 0.65 + grit * 0.35);
                    (
                        [brush, brush + 0.022, brush + 0.044],
                        255,
                        0.88,
                        0.20,
                        0.52 + f2 * 0.04,
                        [0.0; 3],
                    )
                }
                MaterialId::RubberTire => {
                    let tread: f32 = if ((v * 18.0).fract()) < 0.25 {
                        0.34
                    } else {
                        0.62
                    };
                    let c: f32 = 0.214 + f2 * 0.026;
                    ([c, c + 0.008, c + 0.018], 255, 0.0, 0.82, tread, [0.0; 3])
                }
            };
            let p_albedo: [u8; 4] = pack_rgba(rgb, alpha);
            let p_mr: [u8; 4] = pack_mr(metallic, rough);
            let p_em: [u8; 4] = pack_rgba(em_rgb, 255);
            albedo[off..off + 4].copy_from_slice(&p_albedo);
            mr[off..off + 4].copy_from_slice(&p_mr);
            emissive[off..off + 4].copy_from_slice(&p_em);
            height[idx] = h_val;
        }
    }
    RawPbrSet::from_fields(albedo, mr, &height, normal_strength, emissive)
}

/// Builds the GPU `PrincipledMaterial3D` descriptor for `mat`.
///
/// # Arguments
///
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
///
/// - `GpuMaterialData3D` - Packed GPU material descriptor.
fn build_principled_material(mat: MaterialId) -> GpuMaterialData3D {
    let base: u32 = (mat.index() as u32) * 5;
    let mut m: PrincipledMaterial3D = PrincipledMaterial3D::default();
    m.set_name(format!("NycPbr512_{:?}", mat));
    m.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
    m.set_base_color_texture(Some(TextureSlot3D::from_index(base, 0)));
    m.set_metallic_factor(1.0);
    m.set_roughness_factor(1.0);
    m.set_metallic_roughness_texture(Some(TextureSlot3D::from_index(base + 1, 0)));
    m.set_normal_texture(Some(TextureSlot3D::from_index(base + 2, 0)));
    m.set_normal_scale(if mat.is_translucent() { 0.85 } else { 1.30 });
    m.set_occlusion_texture(Some(TextureSlot3D::from_index(base + 3, 0)));
    m.set_occlusion_strength(if mat.is_translucent() { 0.25 } else { 0.82 });
    m.set_specular_factor(1.0);
    if mat.is_emissive() {
        m.set_emissive_factor([1.0, 1.0, 1.0]);
        m.set_emissive_strength(match mat {
            MaterialId::GlassSkyscraper => 1.65,
            MaterialId::ArtDecoStucco => 1.75,
            MaterialId::BrickWarehouse => 1.65,
            MaterialId::MarblePlaza => 2.15,
            MaterialId::NeonPink => 1.65,
            MaterialId::NeonGold => 2.10,
            _ => 1.65,
        });
        m.set_emissive_texture(Some(TextureSlot3D::from_index(base + 4, 0)));
    } else {
        m.set_emissive_factor([0.0, 0.0, 0.0]);
        m.set_emissive_strength(0.0);
        m.set_emissive_texture(None);
    }
    if mat.is_translucent() {
        m.set_alpha_mode(AlphaMode3D::Blend);
        m.set_double_sided(true);
        m.set_ior(1.333);
        m.set_clearcoat_factor(0.88);
        m.set_clearcoat_roughness_factor(0.06);
    } else {
        m.set_alpha_mode(AlphaMode3D::Opaque);
        m.set_ior(match mat {
            MaterialId::GlassSkyscraper | MaterialId::CarGlass => 1.54,
            MaterialId::ChromeAlloy => 2.2,
            _ => 1.50,
        });
        let (cc_factor, cc_rough): (f32, f32) = match mat {
            MaterialId::CarGlass => (0.95, 0.02),
            MaterialId::CarPaintCrimson => (0.90, 0.04),
            MaterialId::CarPaintCyan => (0.88, 0.04),
            MaterialId::CarPaintGold => (0.85, 0.04),
            MaterialId::CarPaintPolice => (0.85, 0.05),
            MaterialId::GlassSkyscraper => (0.85, 0.04),
            _ => (0.0, 0.0),
        };
        if cc_factor > 0.0 {
            m.set_clearcoat_factor(cc_factor);
            m.set_clearcoat_roughness_factor(cc_rough);
        }
    }
    m.to_gpu_data()
}

/// Synthesizes all 24 dedicated 512x512 seamless PBR materials across CPU cores.
///
/// # Arguments
///
/// - `bool` - When `true`, skips CPU texture generation for fast headless verification.
///
/// # Returns
///
/// - `(Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>)` - Material table and mip uploads.
pub(crate) fn build_all_pbr_assets(
    skip_textures: bool,
) -> (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) {
    let materials: Vec<GpuMaterialData3D> = ALL_MATERIALS
        .iter()
        .map(|mat: &MaterialId| build_principled_material(*mat))
        .collect();
    if skip_textures {
        return (materials, Vec::new());
    }
    #[cfg(target_arch = "wasm32")]
    {
        let mut uploads: Vec<GpuTextureMipUpload> = Vec::with_capacity(MATERIAL_COUNT * 45);
        for &mat in &ALL_MATERIALS {
            let set: RawPbrSet = synthesize_material(mat);
            let base: u32 = (mat.index() as u32) * 5;
            push_mip_chain(&mut uploads, base, true, set.get_albedo().clone());
            push_mip_chain(&mut uploads, base + 1, false, set.get_mr().clone());
            push_mip_chain(&mut uploads, base + 2, false, set.get_normal().clone());
            push_mip_chain(&mut uploads, base + 3, false, set.get_ao().clone());
            if mat.is_emissive() {
                push_mip_chain(&mut uploads, base + 4, true, set.get_emissive().clone());
            }
        }
        (materials, uploads)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers: usize = available_parallelism()
            .map(|n: NonZeroUsize| n.get().clamp(2, 10))
            .unwrap_or(4);
        let chunk_len: usize = MATERIAL_COUNT.div_ceil(workers);
        let per_worker: Vec<Vec<GpuTextureMipUpload>> = scope(|s: &Scope<'_, '_>| {
            let mut handles: Vec<ScopedJoinHandle<'_, Vec<GpuTextureMipUpload>>> = Vec::new();
            for group in ALL_MATERIALS.chunks(chunk_len) {
                handles.push(s.spawn(move || {
                    let mut local_uploads: Vec<GpuTextureMipUpload> =
                        Vec::with_capacity(group.len() * 45);
                    for &mat in group {
                        let set: RawPbrSet = synthesize_material(mat);
                        let base: u32 = (mat.index() as u32) * 5;
                        push_mip_chain(&mut local_uploads, base, true, set.get_albedo().clone());
                        push_mip_chain(&mut local_uploads, base + 1, false, set.get_mr().clone());
                        push_mip_chain(
                            &mut local_uploads,
                            base + 2,
                            false,
                            set.get_normal().clone(),
                        );
                        push_mip_chain(&mut local_uploads, base + 3, false, set.get_ao().clone());
                        if mat.is_emissive() {
                            push_mip_chain(
                                &mut local_uploads,
                                base + 4,
                                true,
                                set.get_emissive().clone(),
                            );
                        }
                    }
                    local_uploads
                }));
            }
            handles
                .into_iter()
                .map(|h: ScopedJoinHandle<'_, Vec<GpuTextureMipUpload>>| {
                    h.join().unwrap_or_default()
                })
                .collect()
        });
        let total: usize = per_worker.iter().map(Vec::len).sum();
        let mut uploads: Vec<GpuTextureMipUpload> = Vec::with_capacity(total);
        for mut chunk in per_worker {
            uploads.append(&mut chunk);
        }
        (materials, uploads)
    }
}
