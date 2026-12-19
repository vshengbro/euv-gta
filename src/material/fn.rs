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

/// Packs normalized RGB channels and byte alpha into RGBA8.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized RGB values in `[0.0, 1.0]`.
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
            let ao_u8: u8 = ((1.0 - cavity * 1.4).clamp(0.32, 1.0) * 255.0).round() as u8;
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

/// Synthesizes a 512x512 seamless photorealistic 5-map PBR texture bundle for `mat`.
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
        MaterialId::OceanWater | MaterialId::CarGlass | MaterialId::ChromeAlloy => 0.38,
        MaterialId::CarPaintCrimson
        | MaterialId::CarPaintCyan
        | MaterialId::CarPaintGold
        | MaterialId::CarPaintPolice => 0.22,
        MaterialId::GlassSkyscraper | MaterialId::MarblePlaza => 0.65,
        MaterialId::AsphaltRoad | MaterialId::AsphaltCrosswalk => 1.55,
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
                        (u - 0.485).abs() < 0.011 || (u - 0.515).abs() < 0.011;
                    let lane_dash: bool = ((u - 0.25).abs() < 0.008 || (u - 0.75).abs() < 0.008)
                        && (v * 4.0).fract() < 0.48;
                    let edge_white: bool = u < 0.025 || u > 0.975;
                    let puddle: f32 = smoothstep((f1 - 0.58) * 3.8);
                    let base: [f32; 3] = lerp3([0.07, 0.075, 0.085], [0.16, 0.165, 0.175], f2);
                    if center_yellow {
                        (
                            [0.94, 0.74, 0.14],
                            255,
                            0.02,
                            0.34 - puddle * 0.18,
                            0.54,
                            [0.0; 3],
                        )
                    } else if lane_dash || edge_white {
                        (
                            [0.90, 0.92, 0.94],
                            255,
                            0.02,
                            0.36 - puddle * 0.18,
                            0.54,
                            [0.0; 3],
                        )
                    } else {
                        let col: [f32; 3] = lerp3(base, [0.04, 0.045, 0.055], puddle * 0.45);
                        (
                            col,
                            255,
                            0.04,
                            0.52 - puddle * 0.38,
                            0.42 + f2 * 0.25,
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::AsphaltCrosswalk => {
                    let stripe: bool = (u * 8.0).fract() < 0.46 && v > 0.12 && v < 0.88;
                    let base: [f32; 3] = lerp3([0.08, 0.085, 0.095], [0.17, 0.175, 0.185], f2);
                    if stripe {
                        ([0.91, 0.92, 0.93], 255, 0.02, 0.38, 0.55, [0.0; 3])
                    } else {
                        (
                            base,
                            255,
                            0.04,
                            0.46 - f1 * 0.14,
                            0.44 + f2 * 0.22,
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::SidewalkConcrete => {
                    let gx: f32 = (u * 4.0).fract();
                    let gy: f32 = (v * 4.0).fract();
                    let seam: bool = gx < 0.024 || gy < 0.024;
                    let base: [f32; 3] =
                        lerp3([0.52, 0.53, 0.54], [0.68, 0.69, 0.68], f1 * 0.6 + f2 * 0.4);
                    let col: [f32; 3] = if seam { [0.34, 0.35, 0.36] } else { base };
                    (
                        col,
                        255,
                        0.0,
                        if seam { 0.88 } else { 0.62 },
                        if seam { 0.28 } else { 0.58 + f2 * 0.12 },
                        [0.0; 3],
                    )
                }
                MaterialId::GlassSkyscraper => {
                    let cell_u: f32 = (u * 8.0).fract();
                    let cell_v: f32 = (v * 10.0).fract();
                    let mullion: bool = cell_u < 0.08 || cell_u > 0.94;
                    let spandrel: bool = cell_v < 0.22;
                    let cid_x: i32 = (u * 8.0).floor() as i32;
                    let cid_y: i32 = (v * 10.0).floor() as i32;
                    let lit_roll: f32 = hash2i(cid_x, cid_y, seed + 55);
                    if mullion {
                        ([0.13, 0.14, 0.16], 255, 0.86, 0.24, 0.76, [0.0; 3])
                    } else if spandrel {
                        let sp_col: [f32; 3] = lerp3([0.08, 0.09, 0.11], [0.13, 0.14, 0.16], f2);
                        (sp_col, 255, 0.58, 0.36, 0.68, [0.0; 3])
                    } else {
                        let grad: f32 = (cell_v - 0.22) / 0.78;
                        let slate_refl: [f32; 3] =
                            lerp3([0.04, 0.065, 0.082], [0.095, 0.135, 0.155], grad);
                        let tint: [f32; 3] = lerp3(slate_refl, [0.07, 0.10, 0.115], f1 * 0.45);
                        let blind: f32 = if cell_v > 0.78 { 0.35 } else { 1.0 };
                        let em: [f32; 3] = if lit_roll > 0.64 {
                            let c: [f32; 3] = lerp3(
                                [0.90, 0.72, 0.42],
                                [0.76, 0.80, 0.84],
                                hash2i(cid_x, cid_y, seed + 99),
                            );
                            [
                                c[0] * blind * 0.75,
                                c[1] * blind * 0.75,
                                c[2] * blind * 0.75,
                            ]
                        } else {
                            [0.0; 3]
                        };
                        (tint, 255, 0.34, 0.06, 0.42, em)
                    }
                }
                MaterialId::ArtDecoStucco => {
                    let cell_u: f32 = (u * 6.0).fract();
                    let cell_v: f32 = (v * 8.0).fract();
                    let in_window: bool =
                        (0.22..=0.78).contains(&cell_u) && (0.24..=0.76).contains(&cell_v);
                    let cornice: bool = cell_v < 0.07;
                    let base: [f32; 3] =
                        lerp3([0.84, 0.77, 0.71], [0.94, 0.89, 0.83], f1 * 0.7 + f2 * 0.3);
                    if cornice {
                        ([0.72, 0.68, 0.62], 255, 0.12, 0.44, 0.78, [0.0; 3])
                    } else if in_window {
                        let wx: i32 = (u * 6.0).floor() as i32;
                        let wy: i32 = (v * 8.0).floor() as i32;
                        let lit: bool = hash2i(wx, wy, seed + 71) > 0.65;
                        let em: [f32; 3] = if lit { [0.88, 0.72, 0.42] } else { [0.0; 3] };
                        ([0.07, 0.12, 0.18], 255, 0.28, 0.08, 0.30, em)
                    } else {
                        (base, 255, 0.0, 0.64, 0.56 + f2 * 0.14, [0.0; 3])
                    }
                }
                MaterialId::NeonPink => {
                    let scan: f32 = 0.86 + 0.14 * (v * TAU * 10.0).sin().abs();
                    (
                        [1.0, 0.16, 0.68],
                        255,
                        0.10,
                        0.12,
                        0.60,
                        [1.0 * scan, 0.14 * scan, 0.72 * scan],
                    )
                }
                MaterialId::NeonCyan => {
                    let scan: f32 = 0.86 + 0.14 * (v * TAU * 10.0).sin().abs();
                    (
                        [0.08, 0.94, 1.0],
                        255,
                        0.10,
                        0.12,
                        0.60,
                        [0.06 * scan, 0.92 * scan, 1.0 * scan],
                    )
                }
                MaterialId::NeonGold => {
                    let scan: f32 = 0.88 + 0.12 * (u * TAU * 8.0).cos().abs();
                    (
                        [1.0, 0.82, 0.28],
                        255,
                        0.12,
                        0.16,
                        0.60,
                        [1.0 * scan, 0.76 * scan, 0.24 * scan],
                    )
                }
                MaterialId::BeachSand => {
                    let ripple: f32 = (v * TAU * 7.0 + f1 * 2.6).sin() * 0.5 + 0.5;
                    let col: [f32; 3] = lerp3(
                        [0.80, 0.71, 0.52],
                        [0.94, 0.86, 0.68],
                        ripple * 0.45 + f2 * 0.55,
                    );
                    (
                        col,
                        255,
                        0.0,
                        0.80,
                        0.40 + ripple * 0.24 + f2 * 0.16,
                        [0.0; 3],
                    )
                }
                MaterialId::OceanWater => {
                    let wave: f32 = ((u * TAU * 4.0 + f1 * 2.5).sin()
                        + (v * TAU * 5.0 + f2 * 2.1).cos())
                        * 0.25
                        + 0.5;
                    let col: [f32; 3] = lerp3([0.02, 0.26, 0.42], [0.06, 0.54, 0.66], wave);
                    (col, 198, 0.02, 0.03, 0.40 + wave * 0.24, [0.0; 3])
                }
                MaterialId::ParkGrass => {
                    let col: [f32; 3] =
                        lerp3([0.12, 0.40, 0.14], [0.28, 0.62, 0.20], f1 * 0.6 + f2 * 0.4);
                    (col, 255, 0.0, 0.84, 0.38 + f2 * 0.42, [0.0; 3])
                }
                MaterialId::PalmBark => {
                    let ring: f32 = (v * 14.0).fract();
                    let col: [f32; 3] = lerp3(
                        [0.28, 0.19, 0.12],
                        [0.46, 0.34, 0.23],
                        ring * 0.55 + f1 * 0.45,
                    );
                    (col, 255, 0.0, 0.86, 0.25 + ring * 0.55, [0.0; 3])
                }
                MaterialId::PalmFrond => {
                    let rib: f32 = ((u * 10.0).fract() - 0.5).abs() * 2.0;
                    let col: [f32; 3] =
                        lerp3([0.08, 0.34, 0.11], [0.24, 0.64, 0.22], rib * 0.5 + f1 * 0.5);
                    (col, 255, 0.0, 0.56, 0.35 + rib * 0.4, [0.0; 3])
                }
                MaterialId::BrickWarehouse => {
                    let row_i: i32 = (v * 8.0).floor() as i32;
                    let bx: f32 = (u * 4.0 + if row_i % 2 == 0 { 0.0 } else { 0.5 }).fract();
                    let by: f32 = (v * 8.0).fract();
                    let mortar: bool = bx < 0.05 || by < 0.08;
                    let col: [f32; 3] = if mortar {
                        [0.62, 0.60, 0.56]
                    } else {
                        lerp3([0.46, 0.19, 0.14], [0.64, 0.28, 0.20], f1)
                    };
                    (
                        col,
                        255,
                        0.0,
                        if mortar { 0.90 } else { 0.72 },
                        if mortar { 0.26 } else { 0.64 + f2 * 0.14 },
                        [0.0; 3],
                    )
                }
                MaterialId::WoodDock => {
                    let seam: bool = (v * 6.0).fract() < 0.045;
                    let grain: f32 = tile_fbm(u * 0.7, v * 6.0, 8, 3, seed + 19);
                    let col: [f32; 3] = if seam {
                        [0.18, 0.13, 0.09]
                    } else {
                        lerp3([0.42, 0.31, 0.21], [0.60, 0.47, 0.34], grain)
                    };
                    (
                        col,
                        255,
                        0.0,
                        0.68,
                        if seam { 0.22 } else { 0.55 + grain * 0.2 },
                        [0.0; 3],
                    )
                }
                MaterialId::MarblePlaza => {
                    let vein: f32 =
                        smoothstep(((u * 3.0 + v * 2.0 + f1 * 2.2).sin().abs() - 0.82) * 5.0);
                    let col: [f32; 3] = lerp3([0.84, 0.84, 0.86], [0.58, 0.62, 0.68], vein * 0.55);
                    (
                        col,
                        255,
                        0.06,
                        0.14 + vein * 0.08,
                        0.55 + f2 * 0.06,
                        [0.0; 3],
                    )
                }
                MaterialId::StuntRamp => {
                    let stripe: bool = ((u * 6.0 + v * 6.0).fract()) < 0.5;
                    let col: [f32; 3] = if stripe {
                        [0.96, 0.72, 0.08]
                    } else {
                        [0.10, 0.11, 0.13]
                    };
                    (col, 255, 0.30, 0.36, 0.50 + f2 * 0.12, [0.0; 3])
                }
                MaterialId::CarPaintCrimson => {
                    let flake: f32 = f2 * 0.12;
                    (
                        [0.84 + flake, 0.07 + flake * 0.3, 0.10 + flake * 0.3],
                        255,
                        0.82,
                        0.11,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintCyan => {
                    let flake: f32 = f2 * 0.12;
                    (
                        [0.04 + flake * 0.3, 0.76 + flake, 0.88 + flake],
                        255,
                        0.84,
                        0.10,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintGold => {
                    let flake: f32 = f2 * 0.12;
                    (
                        [0.92 + flake * 0.5, 0.68 + flake * 0.5, 0.12 + flake * 0.2],
                        255,
                        0.86,
                        0.11,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::CarPaintPolice => {
                    let door_white: bool = u > 0.25 && u < 0.75;
                    let col: [f32; 3] = if door_white {
                        [0.94, 0.95, 0.97]
                    } else {
                        [0.06, 0.08, 0.12]
                    };
                    (col, 255, 0.62, 0.13, 0.52, [0.0; 3])
                }
                MaterialId::CarGlass => ([0.04, 0.08, 0.14], 255, 0.26, 0.04, 0.50, [0.0; 3]),
                MaterialId::ChromeAlloy => {
                    let brush: f32 = 0.86 + f2 * 0.12;
                    (
                        [brush, brush, brush * 1.02],
                        255,
                        0.96,
                        0.08,
                        0.52,
                        [0.0; 3],
                    )
                }
                MaterialId::RubberTire => {
                    let tread: f32 = if ((v * 18.0).fract()) < 0.25 {
                        0.35
                    } else {
                        0.62
                    };
                    let c: f32 = 0.06 + f2 * 0.04;
                    ([c, c, c + 0.005], 255, 0.0, 0.78, tread, [0.0; 3])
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
    m.set_name(format!("VicePbr512_{:?}", mat));
    m.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
    m.set_base_color_texture(Some(TextureSlot3D::from_index(base, 0)));
    m.set_metallic_factor(1.0);
    m.set_roughness_factor(1.0);
    m.set_metallic_roughness_texture(Some(TextureSlot3D::from_index(base + 1, 0)));
    m.set_normal_texture(Some(TextureSlot3D::from_index(base + 2, 0)));
    m.set_normal_scale(if mat.is_translucent() { 0.85 } else { 1.35 });
    m.set_occlusion_texture(Some(TextureSlot3D::from_index(base + 3, 0)));
    m.set_occlusion_strength(if mat.is_translucent() { 0.30 } else { 0.80 });
    m.set_specular_factor(1.0);
    if mat.is_emissive() {
        m.set_emissive_factor([1.0, 1.0, 1.0]);
        m.set_emissive_strength(match mat {
            MaterialId::NeonPink | MaterialId::NeonCyan => 5.6,
            MaterialId::NeonGold => 4.8,
            MaterialId::GlassSkyscraper => 1.85,
            MaterialId::ArtDecoStucco => 2.2,
            _ => 2.0,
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
        m.set_clearcoat_factor(0.98);
        m.set_clearcoat_roughness_factor(0.02);
    } else {
        m.set_alpha_mode(AlphaMode3D::Opaque);
        m.set_ior(match mat {
            MaterialId::GlassSkyscraper | MaterialId::CarGlass => 1.54,
            MaterialId::ChromeAlloy => 2.2,
            _ => 1.50,
        });
        if matches!(
            mat,
            MaterialId::CarPaintCrimson
                | MaterialId::CarPaintCyan
                | MaterialId::CarPaintGold
                | MaterialId::CarPaintPolice
                | MaterialId::CarGlass
                | MaterialId::GlassSkyscraper
                | MaterialId::MarblePlaza
                | MaterialId::AsphaltRoad
        ) {
            m.set_clearcoat_factor(if matches!(mat, MaterialId::AsphaltRoad) {
                0.45
            } else {
                0.98
            });
            m.set_clearcoat_roughness_factor(if matches!(mat, MaterialId::AsphaltRoad) {
                0.18
            } else {
                0.025
            });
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
