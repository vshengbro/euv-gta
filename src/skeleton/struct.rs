use super::*;

/// Pose controls consumed by the shared procedural humanoid animation rig.
#[derive(Clone, Copy, CustomDebug, Getter, New)]
pub struct CharacterPoseParams {
    /// Running walk-cycle phase in radians.
    #[get(type(copy))]
    pub(crate) walk_phase: f32,
    /// Walk-cycle speed multiplier.
    #[get(type(copy))]
    pub(crate) walk_speed: f32,
    /// Whether the character is aiming a weapon.
    #[get(type(copy))]
    pub(crate) armed: bool,
    /// Whether the character is in a ragdoll pose.
    #[get(type(copy))]
    pub(crate) ragdoll: bool,
    /// Aim elevation in radians.
    #[get(type(copy))]
    pub(crate) aim_pitch: f32,
}

/// Evaluated per-frame joint transforms and GPU skinning matrices.
#[derive(Clone, CustomDebug, Getter)]
pub struct EvaluatedSkeletonPose {
    pub(crate) skin_matrices: Vec<CharacterSkinMatrix>,
    pub(crate) joint_world_matrices: Vec<CharacterSkinMatrix>,
}

/// One imported humanoid joint retained in glTF skin order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RigJoint {
    pub(crate) bone: HumanoidBone,
    pub(crate) parent: Option<usize>,
    pub(crate) rest_local: Mat4,
    pub(crate) inverse_bind: Mat4,
    pub(crate) bind_world: Mat4,
}

/// Reusable full-body humanoid rig imported from a glTF skin binding.
#[derive(Clone, CustomDebug, Getter)]
pub struct CharacterSkeletonRig {
    pub(crate) joints: Vec<RigJoint>,
}
