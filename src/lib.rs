//! euv-gta
//!
//! Native Rust & WebAssembly 3D open-world photorealistic Manhattan architectural urban sandbox
//! (`EuvGTA: Manhattan`) powered by the `euv` PBR engine, featuring 512x512 5-map PBR textures,
//! 27 Blender PBR GLB assets plus multi-part procedural vehicles, GPU-instanced chunked rendering,
//! 32 dynamic GPU lights, 5-star tactical police pursuit AI, built-in Trainer & Photo Mode,
//! atomic cross-platform save persistence, 12 weapons, and 10 open-world missions.

mod app;
mod asset;
mod atmosphere;
mod audio;
mod cheat;
mod city;
mod combat;
mod input;
mod material;
mod mission;
mod npc;
mod player;
mod render;
mod save;
mod scene;
mod skeleton;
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
pub use cheat::*;
pub use city::*;
pub use combat::*;
pub use input::*;
pub use material::*;
pub use mission::*;
pub use npc::*;
pub use player::*;
pub use render::*;
pub use save::*;
pub use scene::*;
pub use skeleton::*;
pub use ui::*;
pub use vehicle::*;
pub use vfx::*;

#[cfg(target_arch = "wasm32")]
use std::cell::{Cell, RefCell};
use std::{
    collections::HashMap,
    env::args,
    f32::consts::{FRAC_PI_2, PI, TAU},
    mem::{swap, take},
    process::exit,
    str::SplitWhitespace,
    sync::{Arc, Mutex},
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env::var,
    fs::{File, create_dir_all, read_to_string, remove_file, rename, write},
    io::Write,
    num::NonZeroUsize,
    path::{Path, PathBuf},
    thread::{Scope, ScopedJoinHandle, available_parallelism, scope},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
#[cfg(target_os = "macos")]
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
};

#[cfg(target_arch = "wasm32")]
use euv::{
    self, KeyEvent, Modifiers, PointerDevice, ViewportMetrics, WebPlatform, WindowEvent, WindowId,
};
use euv::{
    AlphaMode3D, App, AppConfig, AppMode, Color, DirectGpuScenePass, FlexFactor, FrameStats,
    GameEngineHost, GameRenderContext, GameScene, GpuMaterialData3D, GpuPackedLocalLight,
    GpuPbrDrawBatch, GpuPbrInstance3D, GpuPbrMeshBuffer, GpuPbrScenePass, GpuTextureMipUpload,
    HeadlessPlatform, ImportedScene3D, ImportedSkin3D, InputState, KeyCode, Length, Mat4,
    MemoryGltfResolver, Mesh3D, MeshSkinInfluence3D, PBR_INST_FLAG_SKINNED,
    PBR_PSO_VARIANT_ALPHA_BLEND, PBR_PSO_VARIANT_OPAQUE, PBR_PSO_VARIANT_SKINNED, PlatformBackend,
    PlatformError, PlatformKind, Point, PointerButton, PresentMode, PrincipledMaterial3D,
    QuantizedSkinVertex3D, QuantizedVertex3D, Quat, Rect, RenderConfig, RenderMode, SKIN_MAX_BONES,
    SafeAreaInsets, SceneGraph3D, SceneNode3D, Signal, Size, Style, SystemFontInfo, TextStyle,
    TextureSlot3D, Vec3, Vertex3D, style,
};
#[cfg(not(target_arch = "wasm32"))]
use euv::{DecodedRgbaImage, Framebuffer};
#[cfg(target_arch = "wasm32")]
use js_sys::{Function, Reflect};
use lombok_macros::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    CssStyleDeclaration, Document, DomRect, Event, EventTarget, HtmlCanvasElement, KeyboardEvent,
    PointerEvent, Storage, WheelEvent, Window, window,
};
