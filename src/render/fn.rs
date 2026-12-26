use super::*;

/// Returns a column-major 4x4 identity matrix.
///
/// # Returns
///
/// - `[f32; 16]` - Identity matrix.
pub(crate) fn identity_mat4() -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// Multiplies two column-major 4x4 matrices (`a * b`).
///
/// # Arguments
///
/// - `[f32; 16]` - Left column-major 4x4 matrix.
/// - `[f32; 16]` - Right column-major 4x4 matrix.
///
/// # Returns
///
/// - `[f32; 16]` - Product column-major 4x4 matrix.
pub(crate) fn mat4_mul(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut out: [f32; 16] = [0.0; 16];
    for col in 0..4_usize {
        for row in 0..4_usize {
            out[col * 4 + row] = a[row] * b[col * 4]
                + a[4 + row] * b[col * 4 + 1]
                + a[8 + row] * b[col * 4 + 2]
                + a[12 + row] * b[col * 4 + 3];
        }
    }
    out
}

/// Builds a column-major 4x4 wheel local transform combining hub offset, steering yaw, rolling spin, and radius scale.
///
/// # Arguments
///
/// - `[f32; 3]` - Local wheel hub offset `(hx, hy, hz)` inside vehicle space.
/// - `f32` - Front-wheel steering angle around `+Y` (`0.0` for rear wheels).
/// - `f32` - Rolling spin angle around `+X`.
/// - `f32` - Wheel outer tire radius in meters.
///
/// # Returns
///
/// - `[f32; 16]` - Column-major 4x4 local wheel matrix.
pub(crate) fn wheel_local_mat4(hub: [f32; 3], steer_y: f32, spin_x: f32, radius: f32) -> [f32; 16] {
    let cy: f32 = steer_y.cos();
    let sy: f32 = steer_y.sin();
    let cx: f32 = spin_x.cos();
    let sx: f32 = spin_x.sin();
    [
        cy * radius,
        0.0,
        -sy * radius,
        0.0,
        sy * sx * radius,
        cx * radius,
        cy * sx * radius,
        0.0,
        sy * cx * radius,
        -sx * radius,
        cy * cx * radius,
        0.0,
        hub[0],
        hub[1],
        hub[2],
        1.0,
    ]
}

/// Builds a column-major TRS matrix with Y-axis yaw rotation and non-uniform scale.
///
/// # Arguments
///
/// - `[f32; 3]` - World translation `(x, y, z)`.
/// - `f32` - Yaw angle in radians around `+Y`.
/// - `[f32; 3]` - Scale `(sx, sy, sz)`.
///
/// # Returns
///
/// - `[f32; 16]` - Column-major 4x4 model matrix.
pub(crate) fn trs_mat4(pos: [f32; 3], yaw: f32, scale: [f32; 3]) -> [f32; 16] {
    let c: f32 = yaw.cos();
    let s: f32 = yaw.sin();
    [
        c * scale[0],
        0.0,
        -s * scale[0],
        0.0,
        0.0,
        scale[1],
        0.0,
        0.0,
        s * scale[2],
        0.0,
        c * scale[2],
        0.0,
        pos[0],
        pos[1],
        pos[2],
        1.0,
    ]
}

/// Builds a column-major 4x4 matrix from translation, yaw/pitch/roll Euler angles, and uniform scale.
///
/// # Arguments
///
/// - `[f32; 3]` - World translation.
/// - `f32` - Heading yaw around `+Y`.
/// - `f32` - Nose pitch around local `+X`.
/// - `f32` - Body roll around local `+Z`.
/// - `f32` - Uniform scale.
///
/// # Returns
///
/// - `[f32; 16]` - Column-major 4x4 transform matrix.
pub(crate) fn yaw_pitch_roll_mat4(
    pos: [f32; 3],
    yaw: f32,
    pitch: f32,
    roll: f32,
    scale: f32,
) -> [f32; 16] {
    let cy: f32 = yaw.cos();
    let sy: f32 = yaw.sin();
    let cp: f32 = pitch.cos();
    let sp: f32 = pitch.sin();
    let cr: f32 = roll.cos();
    let sr: f32 = roll.sin();
    let r00: f32 = cy * cr + sy * sp * sr;
    let r01: f32 = -cy * sr + sy * sp * cr;
    let r02: f32 = sy * cp;
    let r10: f32 = cp * sr;
    let r11: f32 = cp * cr;
    let r12: f32 = -sp;
    let r20: f32 = -sy * cr + cy * sp * sr;
    let r21: f32 = sy * sr + cy * sp * cr;
    let r22: f32 = cy * cp;
    [
        r00 * scale,
        r10 * scale,
        r20 * scale,
        0.0,
        r01 * scale,
        r11 * scale,
        r21 * scale,
        0.0,
        r02 * scale,
        r12 * scale,
        r22 * scale,
        0.0,
        pos[0],
        pos[1],
        pos[2],
        1.0,
    ]
}

/// Builds a right-handed perspective view-projection matrix with optional camera Dutch-tilt roll.
///
/// # Arguments
///
/// - `[f32; 3]` - Camera eye position.
/// - `[f32; 3]` - Unit forward view direction.
/// - `f32` - Camera roll angle in radians.
/// - `f32` - Viewport aspect ratio.
/// - `f32` - Vertical FOV in radians.
/// - `f32` - Near plane distance.
/// - `f32` - Far plane distance.
///
/// # Returns
///
/// - `[f32; 16]` - Column-major 4x4 view-projection matrix.
pub(crate) fn build_view_proj(
    eye: [f32; 3],
    forward: [f32; 3],
    roll_rad: f32,
    aspect: f32,
    fov_y_rad: f32,
    near: f32,
    far: f32,
) -> [f32; 16] {
    let flen: f32 = (forward[0] * forward[0] + forward[1] * forward[1] + forward[2] * forward[2])
        .sqrt()
        .max(1e-5);
    let f: [f32; 3] = [forward[0] / flen, forward[1] / flen, forward[2] / flen];
    let rx0: f32 = -f[2];
    let rz0: f32 = f[0];
    let rlen: f32 = (rx0 * rx0 + rz0 * rz0).sqrt().max(1e-5);
    let r0: [f32; 3] = [rx0 / rlen, 0.0, rz0 / rlen];
    let u0: [f32; 3] = [
        r0[1] * f[2] - r0[2] * f[1],
        r0[2] * f[0] - r0[0] * f[2],
        r0[0] * f[1] - r0[1] * f[0],
    ];
    let (r, u): ([f32; 3], [f32; 3]) = if roll_rad.abs() > 1e-4 {
        let cr: f32 = roll_rad.cos();
        let sr: f32 = roll_rad.sin();
        (
            [
                r0[0] * cr + u0[0] * sr,
                r0[1] * cr + u0[1] * sr,
                r0[2] * cr + u0[2] * sr,
            ],
            [
                u0[0] * cr - r0[0] * sr,
                u0[1] * cr - r0[1] * sr,
                u0[2] * cr - r0[2] * sr,
            ],
        )
    } else {
        (r0, u0)
    };
    let tx: f32 = -(r[0] * eye[0] + r[1] * eye[1] + r[2] * eye[2]);
    let ty: f32 = -(u[0] * eye[0] + u[1] * eye[1] + u[2] * eye[2]);
    let tz: f32 = f[0] * eye[0] + f[1] * eye[1] + f[2] * eye[2];
    let fy: f32 = 1.0 / (fov_y_rad * 0.5).tan();
    let fx: f32 = fy / aspect;
    let nf: f32 = 1.0 / (near - far);
    let p22: f32 = far * nf;
    let p32: f32 = (far * near) * nf;
    let v: [f32; 16] = [
        r[0], u[0], -f[0], 0.0, r[1], u[1], -f[1], 0.0, r[2], u[2], -f[2], 0.0, tx, ty, tz, 1.0,
    ];
    let p: [f32; 16] = [
        fx, 0.0, 0.0, 0.0, 0.0, fy, 0.0, 0.0, 0.0, 0.0, p22, -1.0, 0.0, 0.0, p32, 0.0,
    ];
    mat4_mul(p, v)
}

/// Computes Hor+ compensated vertical FOV in degrees so portrait aspect ratios preserve PC-like horizontal framing.
///
/// # Arguments
///
/// - `f32` - Requested landscape vertical field of view in degrees.
/// - `f32` - Active viewport aspect ratio (`width / height`).
///
/// # Returns
///
/// - `f32` - Effective vertical field of view in degrees (`45.0..=112.0`).
pub(crate) fn compute_effective_fov_deg(base_fov_deg: f32, aspect: f32) -> f32 {
    let clamped_base: f32 = base_fov_deg.clamp(RENDER_MIN_FOV_DEG, RENDER_MAX_LANDSCAPE_FOV_DEG);
    let safe_aspect: f32 = if aspect.is_finite() {
        aspect.max(0.25)
    } else {
        1.0
    };
    if safe_aspect >= 1.0 {
        return clamped_base;
    }
    let half_y_tan: f32 = (clamped_base.to_radians() * 0.5).tan();
    let comp_rad: f32 = 2.0 * (half_y_tan / safe_aspect).atan();
    comp_rad
        .to_degrees()
        .clamp(clamped_base, RENDER_MAX_PORTRAIT_FOV_DEG)
}

/// Computes clamped 3D render target dimensions respecting DPR, quality presets, and pixel budgets without crippling mobile web viewports.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Display backing scale factor.
/// - `GraphicsQuality` - Active user graphics quality preset.
///
/// # Returns
///
/// - `(u32, u32)` - Clamped `(width, height)` in physical pixels.
pub(crate) fn resolve_render_target_dims(
    vp_w: f32,
    vp_h: f32,
    scale: f32,
    quality: GraphicsQuality,
) -> (u32, u32) {
    let safe_w: f32 = vp_w.max(64.0);
    let safe_h: f32 = vp_h.max(64.0);
    let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
        scale.clamp(0.5, 4.0)
    } else {
        1.0
    };
    let base_quality_cap: f32 = quality.render_scale_cap();
    let quality_cap: f32 = if safe_scale >= 2.5 && (safe_w * safe_h) <= COMPACT_HIDPI_AREA_THRESHOLD
    {
        (base_quality_cap * COMPACT_HIDPI_SCALE_BOOST).min(WEB_MAX_RENDER_SCALE)
    } else {
        base_quality_cap
    };
    let eff_scale: f32 = safe_scale.min(WEB_MAX_RENDER_SCALE).min(quality_cap);
    let raw_w: f32 = (safe_w * eff_scale).max(64.0);
    let raw_h: f32 = (safe_h * eff_scale).max(64.0);
    let (w, h): (f32, f32) = {
        let pixels: f32 = raw_w * raw_h;
        if pixels > WEB_MAX_RENDER_PIXELS {
            let ratio: f32 = (WEB_MAX_RENDER_PIXELS / pixels).sqrt();
            (raw_w * ratio, raw_h * ratio)
        } else {
            (raw_w, raw_h)
        }
    };
    let target_w: u32 = (w.round() as u32).clamp(64, 16384);
    let target_h: u32 = (h.round() as u32).clamp(64, 16384);
    (target_w, target_h)
}

/// Normalizes a frustum plane equation `ax + by + cz + d = 0`.
///
/// # Arguments
///
/// - `[f32; 4]` - Unnormalized plane coefficients.
///
/// # Returns
///
/// - `[f32; 4]` - Unit-normal plane coefficients.
fn normalize_plane4(p: [f32; 4]) -> [f32; 4] {
    let len: f32 = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if len > 1e-6 {
        [p[0] / len, p[1] / len, p[2] / len, p[3] / len]
    } else {
        p
    }
}

/// Extracts six normalized Gribb-Hartmann frustum planes from a column-major view-projection matrix.
///
/// # Arguments
///
/// - `&[f32; 16]` - Column-major view-projection matrix.
///
/// # Returns
///
/// - `[[f32; 4]; 6]` - Normalized frustum planes (Left, Right, Bottom, Top, Near, Far).
pub(crate) fn extract_frustum_planes(vp: &[f32; 16]) -> [[f32; 4]; 6] {
    let r0: [f32; 4] = [vp[0], vp[4], vp[8], vp[12]];
    let r1: [f32; 4] = [vp[1], vp[5], vp[9], vp[13]];
    let r2: [f32; 4] = [vp[2], vp[6], vp[10], vp[14]];
    let r3: [f32; 4] = [vp[3], vp[7], vp[11], vp[15]];
    [
        normalize_plane4([r3[0] + r0[0], r3[1] + r0[1], r3[2] + r0[2], r3[3] + r0[3]]),
        normalize_plane4([r3[0] - r0[0], r3[1] - r0[1], r3[2] - r0[2], r3[3] - r0[3]]),
        normalize_plane4([r3[0] + r1[0], r3[1] + r1[1], r3[2] + r1[2], r3[3] + r1[3]]),
        normalize_plane4([r3[0] - r1[0], r3[1] - r1[1], r3[2] - r1[2], r3[3] - r1[3]]),
        normalize_plane4(r2),
        normalize_plane4([r3[0] - r2[0], r3[1] - r2[1], r3[2] - r2[2], r3[3] - r2[3]]),
    ]
}

/// Tests whether a world-space bounding sphere intersects or lies inside the six-plane view frustum.
///
/// # Arguments
///
/// - `[f32; 3]` - Sphere center in world space.
/// - `f32` - Sphere radius in meters.
/// - `&[[f32; 4]; 6]` - Normalized frustum planes.
///
/// # Returns
///
/// - `bool` - `true` when the sphere is potentially visible.
pub(crate) fn sphere_in_frustum(center: [f32; 3], radius: f32, planes: &[[f32; 4]; 6]) -> bool {
    for p in planes {
        let dist: f32 = p[0] * center[0] + p[1] * center[1] + p[2] * center[2] + p[3];
        if dist < -radius {
            return false;
        }
    }
    true
}

/// Tests whether a world-space chunk AABB `[bmin, bmax]` intersects the six-plane view frustum.
///
/// # Arguments
///
/// - `[f32; 3]` - Chunk minimum corner `[x, y, z]`.
/// - `[f32; 3]` - Chunk maximum corner `[x, y, z]`.
/// - `&[[f32; 4]; 6]` - Normalized frustum planes.
///
/// # Returns
///
/// - `bool` - `true` when the chunk overlaps the view frustum.
pub(crate) fn aabb_in_frustum(bmin: [f32; 3], bmax: [f32; 3], planes: &[[f32; 4]; 6]) -> bool {
    for p in planes {
        let px: f32 = if p[0] >= 0.0 { bmax[0] } else { bmin[0] };
        let py: f32 = if p[1] >= 0.0 { bmax[1] } else { bmin[1] };
        let pz: f32 = if p[2] >= 0.0 { bmax[2] } else { bmin[2] };
        if p[0] * px + p[1] * py + p[2] * pz + p[3] < 0.0 {
            return false;
        }
    }
    true
}

/// Computes a smooth nocturnal architectural emissive factor in `[0.0, 1.0]` from normalized time of day.
///
/// # Arguments
///
/// - `f32` - Normalized time of day in `[0.0, 1.0)`.
///
/// # Returns
///
/// - `f32` - Smooth emissive modulation factor (`0.0` in daylight/golden hour `0.26..=0.76`, `1.0` at night).
pub(crate) fn compute_night_glow(time_of_day: f32) -> f32 {
    let tod: f32 = time_of_day.rem_euclid(1.0);
    let raw: f32 = if (0.26..=0.76).contains(&tod) {
        0.0
    } else if tod > 0.76 {
        ((tod - 0.76) / 0.09).clamp(0.0, 1.0)
    } else {
        ((0.26 - tod) / 0.09).clamp(0.0, 1.0)
    };
    raw * raw * (3.0 - 2.0 * raw)
}

/// Sanitizes a static city point light color into realistic warm 2700K tungsten when neon hues are present.
///
/// # Arguments
///
/// - `[f32; 3]` - Source light RGB triplet.
///
/// # Returns
///
/// - `[f32; 3]` - Grounded contemporary architectural point light RGB triplet.
fn sanitize_street_light_rgb(col: [f32; 3]) -> [f32; 3] {
    let is_neon_cyan: bool = col[2] > col[0] * 1.15 && col[1] > 0.55;
    let is_neon_magenta: bool = col[0] > 0.70 && col[2] > 0.45 && col[1] < 0.45;
    if is_neon_cyan || is_neon_magenta {
        STREETLAMP_TUNGSTEN_RGB
    } else {
        col
    }
}

/// Packs up to `max_lights` dynamic GPU local point and spot lights using chunked spatial culling.
///
/// # Arguments
///
/// - `RenderWorldView<'_>` - Read-only references to city, vehicles, NPCs, combat, VFX, props, and pickups.
/// - `[f32; 3]` - Camera eye position for chunk and distance sorting.
/// - `[f32; 3]` - Player world position for muzzle flash and heli searchlight aim.
/// - `f32` - Normalized time of day `[0.0, 1.0)`.
/// - `usize` - Maximum packed GPU lights allowed by active quality preset.
///
/// # Returns
///
/// - `Vec<GpuPackedLocalLight>` - Packed GPU point and spot lights.
pub(crate) fn collect_city_local_lights(
    world: RenderWorldView<'_>,
    eye: [f32; 3],
    player_pos: [f32; 3],
    time_of_day: f32,
    max_lights: usize,
) -> Vec<GpuPackedLocalLight> {
    let limit: usize = max_lights.min(MAX_GPU_LOCAL_LIGHTS);
    let mut lights: Vec<GpuPackedLocalLight> = Vec::with_capacity(limit);
    let city: &CityWorld = world.get_city();
    let vehicles: &VehicleSystem = world.get_vehicles();
    let combat: &CombatSystem = world.get_combat();
    let vfx: &VfxSystem = world.get_vfx();
    let night_glow: f32 = compute_night_glow(time_of_day);
    let is_night: bool = night_glow > 0.15;
    if vfx.get_explosion_flash() > 0.01 && lights.len() < limit {
        let ep: [f32; 3] = vfx.get_explosion_pos();
        let inten: f32 = vfx.get_explosion_flash() * 145.0;
        lights.push(GpuPackedLocalLight::new(
            [ep[0], ep[1], ep[2], 42.0],
            [1.0, 0.56, 0.14, inten],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    if combat.get_muzzle_flash() > 0.01 && lights.len() < limit {
        lights.push(GpuPackedLocalLight::new(
            [player_pos[0], player_pos[1] + 1.4, player_pos[2], 14.0],
            [1.0, 0.82, 0.35, 38.0],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    for v in vehicles.get_vehicles() {
        if lights.len() >= limit || v.get_destroyed() {
            break;
        }
        let vp: [f32; 3] = v.get_pos();
        let d2: f32 = (vp[0] - eye[0]).powi(2) + (vp[2] - eye[2]).powi(2);
        if d2 > 165.0 * 165.0 {
            continue;
        }
        if v.get_kind() == VehicleKind::Helicopter && v.get_siren_on() {
            let sx: f32 = player_pos[0] - vp[0];
            let sy: f32 = (player_pos[1] - vp[1]).min(-4.0);
            let sz: f32 = player_pos[2] - vp[2];
            let slen: f32 = (sx * sx + sy * sy + sz * sz).sqrt().max(1.0);
            lights.push(GpuPackedLocalLight::new(
                [vp[0], vp[1] - 0.8, vp[2], 96.0],
                [0.92, 0.96, 1.0, 120.0],
                [sx / slen, sy / slen, sz / slen, 1.0],
                [0.94, 0.80, 0.0, 0.0],
            ));
        } else if v.get_siren_on() {
            let red: bool = v.get_siren_phase().sin() >= 0.0;
            let col: [f32; 3] = if red {
                [0.95, 0.12, 0.10]
            } else {
                [0.12, 0.36, 0.96]
            };
            lights.push(GpuPackedLocalLight::new(
                [vp[0], vp[1] + 2.2, vp[2], 28.0],
                [col[0], col[1], col[2], 38.0],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            ));
        } else if is_night && v.get_kind().has_wheels() && d2 < 90.0 * 90.0 && lights.len() < limit
        {
            let yaw: f32 = v.get_yaw();
            let fx: f32 = yaw.sin();
            let fz: f32 = yaw.cos();
            let dir_y: f32 = -0.18;
            let dlen: f32 = (fx * fx + dir_y * dir_y + fz * fz).sqrt().max(1e-4);
            lights.push(GpuPackedLocalLight::new(
                [
                    vp[0] + fx * 2.2,
                    vp[1] + 0.85,
                    vp[2] + fz * 2.2,
                    HEADLIGHT_SPOT_RANGE,
                ],
                [
                    HEADLIGHT_LED_RGB[0],
                    HEADLIGHT_LED_RGB[1],
                    HEADLIGHT_LED_RGB[2],
                    HEADLIGHT_SPOT_INTENSITY,
                ],
                [fx / dlen, dir_y / dlen, fz / dlen, 1.0],
                [0.90, 0.68, 0.0, 0.0],
            ));
        }
    }
    let (cx0, cx1, cz0, cz1): (usize, usize, usize, usize) =
        city.query_chunks_in_radius(eye[0], eye[2], 220.0);
    let mut candidates: Vec<(f32, usize)> = Vec::with_capacity(64);
    let all_lights: &[StreetLightNode] = city.get_street_lights().as_slice();
    for cz in cz0..=cz1 {
        for cx in cx0..=cx1 {
            if let Some(chunk) = city.chunk_at(cx, cz) {
                for &li in chunk.get_light_indices() {
                    let node: StreetLightNode = all_lights[li];
                    if node.get_night_only() && !is_night {
                        continue;
                    }
                    let np: [f32; 3] = node.get_pos();
                    let d2: f32 = (np[0] - eye[0]).powi(2) + (np[2] - eye[2]).powi(2);
                    if d2 < 210.0 * 210.0 {
                        candidates.push((d2, li));
                    }
                }
            }
        }
    }
    candidates.sort_by(|a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0));
    let scale_i: f32 = if is_night {
        0.35 + 1.10 * night_glow
    } else {
        0.20
    };
    for (_, idx) in candidates {
        if lights.len() >= limit {
            break;
        }
        let node: StreetLightNode = all_lights[idx];
        let np: [f32; 3] = node.get_pos();
        let col: [f32; 3] = sanitize_street_light_rgb(node.get_color());
        lights.push(GpuPackedLocalLight::new(
            [np[0], np[1], np[2], node.get_radius()],
            [col[0], col[1], col[2], node.get_intensity() * scale_i],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    lights
}
