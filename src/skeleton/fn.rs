use super::*;

/// Converts an imported Blender joint name to its canonical humanoid role.
///
/// # Arguments
/// - `&str` - Imported node name.
///
/// # Returns
/// - `Option<HumanoidBone>` - Matching deform joint, or `None` for helper nodes.
pub(crate) fn humanoid_bone_from_name(name: &str) -> Option<HumanoidBone> {
    let normalized: String = name
        .chars()
        .filter(|ch: &char| ch.is_ascii_alphanumeric())
        .map(|ch: char| ch.to_ascii_lowercase())
        .collect();
    match normalized.as_str() {
        "root" => Some(HumanoidBone::Root),
        "pelvis" | "hips" => Some(HumanoidBone::Pelvis),
        "spine" => Some(HumanoidBone::Spine),
        "chest" => Some(HumanoidBone::Chest),
        "neck" => Some(HumanoidBone::Neck),
        "head" => Some(HumanoidBone::Head),
        "upperarml" | "armlupper" => Some(HumanoidBone::UpperArmL),
        "forearml" | "lowerarml" => Some(HumanoidBone::ForearmL),
        "handl" => Some(HumanoidBone::HandL),
        "upperarmr" | "armrupper" => Some(HumanoidBone::UpperArmR),
        "forearmr" | "lowerarmr" => Some(HumanoidBone::ForearmR),
        "handr" => Some(HumanoidBone::HandR),
        "thighl" | "uplegl" => Some(HumanoidBone::ThighL),
        "shinl" | "lowerlegl" => Some(HumanoidBone::ShinL),
        "footl" => Some(HumanoidBone::FootL),
        "thighr" | "uplegr" => Some(HumanoidBone::ThighR),
        "shinr" | "lowerlegr" => Some(HumanoidBone::ShinR),
        "footr" => Some(HumanoidBone::FootR),
        _ => None,
    }
}

/// Computes the local procedural rotation for one humanoid joint.
///
/// # Arguments
/// - `HumanoidBone` - Joint whose local rotation is evaluated.
/// - `&CharacterPoseParams` - Current gait, aiming, and ragdoll state.
///
/// # Returns
/// - `Quat` - Local joint rotation delta in radians.
pub(crate) fn character_bone_rotation(bone: HumanoidBone, params: &CharacterPoseParams) -> Quat {
    let phase: f32 = params.get_walk_phase() * params.get_walk_speed();
    let swing: f32 = phase.sin();
    let left_lift: f32 = swing.max(0.0);
    let right_lift: f32 = (-swing).max(0.0);
    let mut angle: f32 = match bone {
        HumanoidBone::ThighL => swing * 0.62,
        HumanoidBone::ThighR => -swing * 0.62,
        HumanoidBone::ShinL => -left_lift * 0.72,
        HumanoidBone::ShinR => -right_lift * 0.72,
        HumanoidBone::UpperArmL => -swing * 0.48,
        HumanoidBone::UpperArmR => swing * 0.48,
        HumanoidBone::ForearmL => left_lift * 0.35,
        HumanoidBone::ForearmR => right_lift * 0.35,
        HumanoidBone::FootL => -left_lift * 0.12,
        HumanoidBone::FootR => -right_lift * 0.12,
        HumanoidBone::Chest => swing * 0.025,
        HumanoidBone::Head => -swing * 0.02,
        _ => 0.0,
    };
    if params.get_armed() {
        match bone {
            HumanoidBone::UpperArmR => angle = -1.12,
            HumanoidBone::ForearmR => angle = 0.42,
            HumanoidBone::UpperArmL => angle = -0.36,
            _ => {}
        }
    }
    if params.get_ragdoll() {
        match bone {
            HumanoidBone::UpperArmL => angle = 1.1,
            HumanoidBone::UpperArmR => angle = 0.9,
            HumanoidBone::ForearmL => angle = 0.35,
            HumanoidBone::ForearmR => angle = 0.4,
            HumanoidBone::ThighL => angle = -0.35,
            HumanoidBone::ThighR => angle = 0.25,
            HumanoidBone::ShinL => angle = -0.25,
            HumanoidBone::ShinR => angle = -0.30,
            _ => {}
        }
    }
    if bone == HumanoidBone::UpperArmR && params.get_armed() {
        angle -= params.get_aim_pitch().clamp(-1.2, 1.2);
    }
    Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), angle)
}

/// Multiplies two column-major 4x4 matrices.
///
/// # Arguments
/// - `[f32; 16]` - Left matrix.
/// - `[f32; 16]` - Right matrix.
///
/// # Returns
/// - `[f32; 16]` - Product matrix.
pub(crate) fn multiply_matrix_arrays(a: [f32; 16], b: [f32; 16]) -> [f32; 16] {
    let mut out: [f32; 16] = [0.0; 16];
    for col in 0..4_usize {
        for row in 0..4_usize {
            let mut value: f32 = 0.0;
            for k in 0..4_usize {
                value += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = value;
        }
    }
    out
}
