/// Canonical deforming joints shared by all Vice Coast humanoid characters.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HumanoidBone {
    Root,
    Pelvis,
    Spine,
    Chest,
    Neck,
    Head,
    UpperArmL,
    ForearmL,
    HandL,
    UpperArmR,
    ForearmR,
    HandR,
    ThighL,
    ShinL,
    FootL,
    ThighR,
    ShinR,
    FootR,
}
