//! euv-gta
//!
//! Native Rust & WebAssembly 3D open-world GTA-style coastal metropolis sandbox
//! (`EuvGTA: Vice Coast`) powered by the `euv` PBR engine, featuring 512x512 5-map PBR textures,
//! 27 Blender PBR GLB assets, 32 dynamic GPU lights, 5-star police pursuit AI, drivable supercars,
//! flyable helicopter, speedboat, 12 weapons, and open-world missions.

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
#[cfg(target_os = "macos")]
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    slice::from_raw_parts_mut,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    num::NonZeroUsize,
    thread::{Scope, ScopedJoinHandle, available_parallelism, scope},
};

use euv::{
    AlphaMode3D, App, AppConfig, Color, DirectGpuScenePass, FlexFactor, FrameStats, GameEngineHost,
    GameRenderContext, GameScene, GpuMaterialData3D, GpuPackedLocalLight, GpuPbrDrawBatch,
    GpuPbrInstance3D, GpuPbrMeshBuffer, GpuPbrScenePass, GpuTextureMipUpload, HeadlessPlatform,
    InputState, KeyCode, Length, MemoryGltfResolver, Mesh3D, PBR_PSO_VARIANT_ALPHA_BLEND,
    PBR_PSO_VARIANT_OPAQUE, PlatformBackend, PlatformError, PlatformKind, Point, PointerButton,
    PresentMode, PrincipledMaterial3D, QuantizedVertex3D, Rect, RenderConfig, RenderMode,
    SafeAreaInsets, Signal, Size, Style, TextureSlot3D, Vec3, Vertex3D, style,
};
#[cfg(target_arch = "wasm32")]
use euv::{
    KeyEvent, Modifiers, PointerDevice, PointerEvent, ViewportMetrics, WebPlatform, WindowEvent,
    WindowId,
};
#[cfg(target_arch = "wasm32")]
use js_sys::{Function, Reflect};
use lombok_macros::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Document, DomRect, HtmlCanvasElement, KeyboardEvent, MouseEvent, WheelEvent, Window, window,
};
