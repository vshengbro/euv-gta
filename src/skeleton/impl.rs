use super::*;

/// Inherent implementation of [`HumanoidBone`].
impl HumanoidBone {
    pub(crate) const ALL: [Self; HUMANOID_BONE_COUNT] = [
        Self::Root,
        Self::Pelvis,
        Self::Spine,
        Self::Chest,
        Self::Neck,
        Self::Head,
        Self::UpperArmL,
        Self::ForearmL,
        Self::HandL,
        Self::UpperArmR,
        Self::ForearmR,
        Self::HandR,
        Self::ThighL,
        Self::ShinL,
        Self::FootL,
        Self::ThighR,
        Self::ShinR,
        Self::FootR,
    ];
}

/// Inherent implementation of [`CharacterSkeletonRig`].
impl CharacterSkeletonRig {
    /// Builds a canonical humanoid rig from one imported glTF skin.
    ///
    /// # Arguments
    /// - `&ImportedScene3D` - Parsed character GLB scene containing the armature skin.
    ///
    /// # Returns
    /// - `Option<Self>` - A complete 18-joint rig, or `None` for malformed/non-humanoid assets.
    pub(crate) fn from_imported_scene(scene: &ImportedScene3D) -> Option<Self> {
        let graph: &SceneGraph3D = scene.get_scene_graph();
        let nodes: &[SceneNode3D] = graph.get_nodes();
        let (skin_index, skin): (usize, &ImportedSkin3D) =
            scene.get_skins().iter().enumerate().find(
                |(_skin_index, candidate): &(usize, &ImportedSkin3D)| {
                    candidate.get_joints().len() == HUMANOID_BONE_COUNT
                },
            )?;
        let joint_nodes: &[u32] = skin.get_joints();
        let inverse_binds: &[Mat4] = skin.get_inverse_bind_matrices();
        if joint_nodes.len() != inverse_binds.len() {
            return None;
        }
        let mut node_to_joint: HashMap<u32, usize> = HashMap::with_capacity(joint_nodes.len());
        let mut used_bones: Vec<HumanoidBone> = Vec::with_capacity(HUMANOID_BONE_COUNT);
        for (joint_index, &node_index) in joint_nodes.iter().enumerate() {
            let node: &SceneNode3D = nodes.get(node_index as usize)?;
            let bone: HumanoidBone = humanoid_bone_from_name(node.get_name().as_str())?;
            if used_bones.contains(&bone) {
                return None;
            }
            used_bones.push(bone);
            node_to_joint.insert(node_index, joint_index);
        }
        if HumanoidBone::ALL
            .iter()
            .any(|bone: &HumanoidBone| !used_bones.contains(bone))
        {
            return None;
        }
        if !nodes.iter().any(|node: &SceneNode3D| {
            node.try_get_skin_id() == Some(skin_index as u32) && node.try_get_mesh_id().is_some()
        }) {
            return None;
        }
        let mut joints: Vec<RigJoint> = Vec::with_capacity(HUMANOID_BONE_COUNT);
        for (joint_index, &node_index) in joint_nodes.iter().enumerate() {
            let node: &SceneNode3D = nodes.get(node_index as usize)?;
            let mut ancestor: Option<u32> = node.try_get_parent();
            let mut parent_joint: Option<usize> = None;
            while let Some(parent_id) = ancestor {
                if let Some(&joint_id) = node_to_joint.get(&parent_id) {
                    parent_joint = Some(joint_id);
                    break;
                }
                ancestor = nodes.get(parent_id as usize)?.try_get_parent();
            }
            if parent_joint.is_some_and(|parent_id: usize| parent_id >= joint_index) {
                return None;
            }
            let bind_world: Mat4 = node.get_world_matrix();
            let rest_local: Mat4 = Mat4::from_trs_quat(
                node.get_local_translation(),
                node.get_local_rotation(),
                node.get_local_scale(),
            );
            joints.push(RigJoint {
                bone: humanoid_bone_from_name(node.get_name().as_str())?,
                parent: parent_joint,
                rest_local,
                inverse_bind: *inverse_binds.get(joint_index)?,
                bind_world,
            });
        }
        Some(Self { joints })
    }

    /// Returns whether every required humanoid joint exists exactly once.
    ///
    /// # Returns
    ///
    /// - `bool` - A boolean.
    pub fn is_complete_humanoid(&self) -> bool {
        self.get_joints().len() == HUMANOID_BONE_COUNT
            && HumanoidBone::ALL.iter().all(|bone: &HumanoidBone| {
                self.get_joints()
                    .iter()
                    .any(|joint: &RigJoint| joint.bone == *bone)
            })
    }

    /// Returns the number of imported deform joints.
    ///
    /// # Returns
    ///
    /// - `usize` - A non-negative integer.
    pub fn joint_count(&self) -> usize {
        self.get_joints().len()
    }

    /// Finds a joint's index in the glTF skin palette.
    ///
    /// # Arguments
    /// - `HumanoidBone` - Canonical humanoid joint role.
    ///
    /// # Returns
    /// - `Option<usize>` - Joint palette index when present.
    pub fn bone_index(&self, bone: HumanoidBone) -> Option<usize> {
        self.get_joints()
            .iter()
            .position(|joint: &RigJoint| joint.bone == bone)
    }

    /// Evaluates the bind pose and its identity skinning palette.
    ///
    /// # Returns
    ///
    /// - `EvaluatedSkeletonPose` - A `EvaluatedSkeletonPose` value.
    pub fn evaluate_rest_pose(&self) -> EvaluatedSkeletonPose {
        self.evaluate_pose(&CharacterPoseParams::new(0.0, 1.0, false, false, 0.0))
    }

    /// Evaluates local gait rotations, forward kinematics, and the LBS skin matrix palette.
    ///
    /// # Arguments
    /// - `&CharacterPoseParams` - Current character gait and action state.
    ///
    /// # Returns
    /// - `EvaluatedSkeletonPose` - Joint world transforms and skinning matrices in mesh-local space.
    pub fn evaluate_pose(&self, params: &CharacterPoseParams) -> EvaluatedSkeletonPose {
        let mut world_matrices: Vec<Mat4> = Vec::with_capacity(self.get_joints().len());
        let mut joint_world_matrices: Vec<CharacterSkinMatrix> =
            Vec::with_capacity(self.get_joints().len());
        let mut skin_matrices: Vec<CharacterSkinMatrix> =
            Vec::with_capacity(self.get_joints().len());
        for joint in self.get_joints() {
            let delta: Mat4 = Mat4::from_trs_quat(
                Vec3::new(0.0, 0.0, 0.0),
                character_bone_rotation(joint.bone, params),
                Vec3::new(1.0, 1.0, 1.0),
            );
            let local: Mat4 = joint.rest_local * delta;
            let world: Mat4 = if let Some(parent_index) = joint.parent {
                world_matrices[parent_index] * local
            } else {
                local
            };
            world_matrices.push(world);
            joint_world_matrices.push(world.get_elements());
            skin_matrices.push((world * joint.inverse_bind).get_elements());
        }
        EvaluatedSkeletonPose {
            skin_matrices,
            joint_world_matrices,
        }
    }

    /// Returns a joint's posed world matrix under a character instance transform.
    ///
    /// # Arguments
    /// - `&EvaluatedSkeletonPose` - Evaluated joint transforms.
    /// - `HumanoidBone` - Joint role to query.
    /// - `[f32; 16]` - Character instance transform in column-major order.
    ///
    /// # Returns
    /// - `Option<CharacterSkinMatrix>` - Model-space joint matrix when the joint exists.
    pub fn joint_world_matrix(
        &self,
        pose: &EvaluatedSkeletonPose,
        bone: HumanoidBone,
        model: [f32; 16],
    ) -> Option<CharacterSkinMatrix> {
        let joint_index: usize = self.bone_index(bone)?;
        let joint_world: CharacterSkinMatrix = *pose.get_joint_world_matrices().get(joint_index)?;
        Some(multiply_matrix_arrays(model, joint_world))
    }
}
