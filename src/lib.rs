//! euv-gta
//!
//! Native Rust 3D open-world GTA-style coastal metropolis sandbox (`EuvGTA: Vice Coast`)
//! powered by the `euv` Metal PBR engine, featuring 512x512 5-map PBR textures, Blender GLB
//! and sculpted curved vehicle meshes, 32 dynamic GPU lights, 5-star police pursuit AI,
//! drivable supercars, flyable helicopter, speedboat, 6 weapons, and open-world missions.

mod app;
mod asset;
mod atmosphere;
mod audio;
mod city;
mod combat;
mod input;
mod material;
mod mission;
mod npc;
mod player;
mod render;
mod scene;
mod ui;
mod vehicle;
mod vfx;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use app::*;
pub use asset::*;
pub use atmosphere::*;
pub use audio::*;
pub use city::*;
pub use combat::*;
pub use input::*;
pub use material::*;
pub use mission::*;
pub use npc::*;
pub use player::*;
pub use render::*;
pub use scene::*;
pub use ui::*;
pub use vehicle::*;
pub use vfx::*;

use std::{
    collections::HashMap,
    env::args,
    f32::consts::{FRAC_PI_2, PI, TAU},
    ffi::c_void,
    mem::{swap, take},
    num::NonZeroUsize,
    process::exit,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
    str::SplitWhitespace,
    sync::{Arc, Mutex},
    thread::{Scope, ScopedJoinHandle, available_parallelism, scope},
};

use euv::{
    AlphaMode3D, App, AppConfig, Color, DirectGpuScenePass, FlexFactor, FrameStats, GameEngineHost,
    GameRenderContext, GameScene, GpuMaterialData3D, GpuPackedLocalLight, GpuPbrDrawBatch,
    GpuPbrInstance3D, GpuPbrMeshBuffer, GpuPbrScenePass, GpuTextureMipUpload, InputState, KeyCode,
    Length, MemoryGltfResolver, Mesh3D, PBR_PSO_VARIANT_ALPHA_BLEND, PBR_PSO_VARIANT_OPAQUE,
    PlatformError, Point, PointerButton, PresentMode, PrincipledMaterial3D, QuantizedVertex3D,
    Rect, RenderConfig, Size, Style, TextureSlot3D, Vec3, Vertex3D, style,
};
use lombok_macros::*;
