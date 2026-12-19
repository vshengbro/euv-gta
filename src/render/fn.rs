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
/// - `f32` - Front-wheel steering angle around `+Y` (0.0 for rear wheels).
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

/// Builds a right-handed perspective view-projection matrix matching `euv`'s Metal NDC `[0, 1]` depth.
///
/// # Arguments
///
/// - `[f32; 3]` - Camera eye position.
/// - `[f32; 3]` - Unit forward view direction.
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
    aspect: f32,
    fov_y_rad: f32,
    near: f32,
    far: f32,
) -> [f32; 16] {
    let flen: f32 = (forward[0] * forward[0] + forward[1] * forward[1] + forward[2] * forward[2])
        .sqrt()
        .max(1e-5);
    let f: [f32; 3] = [forward[0] / flen, forward[1] / flen, forward[2] / flen];
    let rx: f32 = -f[2];
    let rz: f32 = f[0];
    let rlen: f32 = (rx * rx + rz * rz).sqrt().max(1e-5);
    let r: [f32; 3] = [rx / rlen, 0.0, rz / rlen];
    let u: [f32; 3] = [
        r[1] * f[2] - r[2] * f[1],
        r[2] * f[0] - r[0] * f[2],
        r[0] * f[1] - r[1] * f[0],
    ];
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

/// Computes clamped 3D render target dimensions respecting per-platform pixel budgets.
///
/// # Arguments
///
/// - `f32` - Viewport width in logical points.
/// - `f32` - Viewport height in logical points.
/// - `f32` - Display backing scale factor.
///
/// # Returns
///
/// - `(u32, u32)` - Clamped `(width, height)` in physical pixels.
pub(crate) fn resolve_render_target_dims(vp_w: f32, vp_h: f32, scale: f32) -> (u32, u32) {
    let is_mobile: bool =
        cfg!(any(target_os = "ios", target_os = "android")) || vp_w.min(vp_h) < 600.0;
    let (w, h): (f32, f32) = if is_mobile {
        let eff_scale: f32 = scale.min(MOBILE_MAX_RENDER_SCALE);
        let raw_w: f32 = (vp_w * eff_scale).max(64.0);
        let raw_h: f32 = (vp_h * eff_scale).max(64.0);
        let pixels: f32 = raw_w * raw_h;
        if pixels > MOBILE_MAX_RENDER_PIXELS {
            let ratio: f32 = (MOBILE_MAX_RENDER_PIXELS / pixels).sqrt();
            (raw_w * ratio, raw_h * ratio)
        } else {
            (raw_w, raw_h)
        }
    } else {
        #[cfg(target_arch = "wasm32")]
        {
            let eff_scale: f32 = scale.min(WASM_MAX_RENDER_SCALE);
            let raw_w: f32 = (vp_w * eff_scale).max(64.0);
            let raw_h: f32 = (vp_h * eff_scale).max(64.0);
            let pixels: f32 = raw_w * raw_h;
            if pixels > WASM_MAX_RENDER_PIXELS {
                let ratio: f32 = (WASM_MAX_RENDER_PIXELS / pixels).sqrt();
                (raw_w * ratio, raw_h * ratio)
            } else {
                (raw_w, raw_h)
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let eff_scale: f32 = scale.min(NATIVE_MAX_RENDER_SCALE);
            ((vp_w * eff_scale).max(64.0), (vp_h * eff_scale).max(64.0))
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

/// Packs up to 32 dynamic GPU local point lights (explosions, police sirens, car headlights, neon, street lamps).
///
/// # Arguments
///
/// - `&CityWorld` - City street light and neon node table.
/// - `&VehicleSystem` - Active vehicles for headlights and police lightbars.
/// - `&CombatSystem` - Muzzle flash state.
/// - `&VfxSystem` - Explosion flash state.
/// - `[f32; 3]` - Camera eye position for distance sorting.
/// - `[f32; 3]` - Player world position for muzzle flash.
/// - `f32` - Normalized time of day `[0.0, 1.0)`.
///
/// # Returns
///
/// - `Vec<GpuPackedLocalLight>` - Up to 32 packed GPU dynamic lights.
pub(crate) fn collect_city_local_lights(
    city: &CityWorld,
    vehicles: &VehicleSystem,
    combat: &CombatSystem,
    vfx: &VfxSystem,
    eye: [f32; 3],
    player_pos: [f32; 3],
    time_of_day: f32,
) -> Vec<GpuPackedLocalLight> {
    let mut lights: Vec<GpuPackedLocalLight> = Vec::with_capacity(MAX_GPU_LOCAL_LIGHTS);
    let is_night: bool = !(0.24..=0.69).contains(&time_of_day);
    if vfx.get_explosion_flash() > 0.01 {
        let ep: [f32; 3] = vfx.get_explosion_pos();
        let inten: f32 = vfx.get_explosion_flash() * 140.0;
        lights.push(GpuPackedLocalLight::new(
            [ep[0], ep[1], ep[2], 40.0],
            [1.0, 0.56, 0.14, inten],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    if combat.get_muzzle_flash() > 0.01 && lights.len() < MAX_GPU_LOCAL_LIGHTS {
        lights.push(GpuPackedLocalLight::new(
            [player_pos[0], player_pos[1] + 1.4, player_pos[2], 14.0],
            [1.0, 0.82, 0.35, 36.0],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    for v in vehicles.get_vehicles() {
        if lights.len() >= MAX_GPU_LOCAL_LIGHTS || v.get_destroyed() {
            break;
        }
        let vp: [f32; 3] = v.get_pos();
        let d2: f32 = (vp[0] - eye[0]).powi(2) + (vp[2] - eye[2]).powi(2);
        if d2 > 160.0 * 160.0 {
            continue;
        }
        if v.get_siren_on() {
            let red: bool = v.get_siren_phase().sin() >= 0.0;
            let col: [f32; 3] = if red {
                [1.0, 0.1, 0.12]
            } else {
                [0.1, 0.4, 1.0]
            };
            lights.push(GpuPackedLocalLight::new(
                [vp[0], vp[1] + 2.2, vp[2], 26.0],
                [col[0], col[1], col[2], 36.0],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            ));
        } else if is_night && d2 < 85.0 * 85.0 && lights.len() + 1 < MAX_GPU_LOCAL_LIGHTS {
            let fx: f32 = v.get_yaw().sin() * 4.8;
            let fz: f32 = v.get_yaw().cos() * 4.8;
            lights.push(GpuPackedLocalLight::new(
                [vp[0] + fx, vp[1] + 0.9, vp[2] + fz, 20.0],
                [1.0, 0.96, 0.85, 18.0],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.0],
            ));
        }
    }
    let mut candidates: Vec<(f32, usize)> = Vec::with_capacity(city.get_street_lights().len());
    for (i, node) in city.get_street_lights().iter().enumerate() {
        if node.get_night_only() && !is_night {
            continue;
        }
        let np: [f32; 3] = node.get_pos();
        let d2: f32 = (np[0] - eye[0]).powi(2) + (np[2] - eye[2]).powi(2);
        if d2 < 200.0 * 200.0 {
            candidates.push((d2, i));
        }
    }
    candidates.sort_by(|a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0));
    for (_, idx) in candidates {
        if lights.len() >= MAX_GPU_LOCAL_LIGHTS {
            break;
        }
        let node: StreetLightNode = city.get_street_lights()[idx];
        let np: [f32; 3] = node.get_pos();
        let col: [f32; 3] = node.get_color();
        let scale_i: f32 = if is_night { 1.35 } else { 0.65 };
        lights.push(GpuPackedLocalLight::new(
            [np[0], np[1], np[2], node.get_radius()],
            [col[0], col[1], col[2], node.get_intensity() * scale_i],
            [0.0, -1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ));
    }
    lights
}
