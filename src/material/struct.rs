use super::*;

/// Synthesized 5-map 512x512 PBR RGBA8 texture set for a single material.
#[derive(Clone, CustomDebug, Getter)]
pub struct RawPbrSet {
    pub(crate) albedo: Vec<u8>,
    pub(crate) mr: Vec<u8>,
    pub(crate) normal: Vec<u8>,
    pub(crate) ao: Vec<u8>,
    pub(crate) emissive: Vec<u8>,
}
