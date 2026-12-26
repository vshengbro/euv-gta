#[path = "cheat/fn.rs"]
mod cheat;
#[path = "game/fn.rs"]
mod game;
#[path = "mobile/fn.rs"]
mod mobile;
#[path = "save/fn.rs"]
mod save;
#[path = "stress/fn.rs"]
mod stress;
#[path = "world/fn.rs"]
mod world;

#[cfg(not(target_arch = "wasm32"))]
use std::{env::temp_dir, fs::remove_dir_all, time::Instant};

use super::*;
