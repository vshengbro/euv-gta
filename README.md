<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="EuvGTA logo" height="140">

# EuvGTA: Vice Coast

**Open-world 3D coastal metropolis sandbox in pure Rust with Euv PBR and Blender 5.3**

_10 districts · 10 vehicles · 5-star tactical police · Cheat Trainer & Photo Mode · Atomic saves · Desktop, mobile & WebAssembly_

[![CI Status](https://img.shields.io/github/actions/workflow/status/vshengbro/euv-gta/rust.yml?style=flat-square&label=CI)](https://github.com/vshengbro/euv-gta/actions)
[![Pages](https://img.shields.io/github/actions/workflow/status/vshengbro/euv-gta/pages.yml?style=flat-square&label=Pages)](https://github.com/vshengbro/euv-gta/actions)
[![Release](https://img.shields.io/github/v/release/vshengbro/euv-gta?style=flat-square)](https://github.com/vshengbro/euv-gta/releases)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Live Web Demo](https://vshengbro.github.io/euv-gta/) · [Releases](https://github.com/vshengbro/euv-gta/releases) · [Quick Start](#quick-start) · [Controls](#controls) · [Workspace Architecture](#workspace-architecture)

</div>

---

## Overview

**EuvGTA: Vice Coast** is a standalone native Rust and WebAssembly 3D open-world action sandbox built on the `euv` PBR engine (`0.77.7`). It pairs 27 Blender 5.3.0 Principled BSDF glTF/GLB assets with multi-part procedural vehicles, 16x16 spatial chunked frustum culling, GPU instancing, 32 dynamic local lights (including true headlight and helicopter spotlights), dynamic weather and day/night atmosphere, a 5-star tactical police pursuit system, 10 open-world missions, an interactive 7-tab Cheat Trainer with 27 classic cheat codes, Free-Cam Photo Mode, 12 Steam-style achievements, and CRC32-verified atomic cross-platform save persistence.

```mermaid
flowchart LR
    Blender["assets/blender: Blender 5.3"] --> GLB["assets/models: 27 .glb PBR"]
    GLB --> Asset["src/asset & src/render (GPU instancing + 16x16 chunks)"]
    App["src/app: native, mobile, web"] --> Scene["src/scene: fixed-step loop"]
    Scene --> World["city · vehicle · npc · combat · mission · skeleton"]
    Scene --> Systems["cheat · save · player · atmosphere"]
    Scene --> UI["src/input · src/ui · src/audio · src/vfx"]
    Asset --> Euv["euv PBR runtime"]
    UI --> Euv
```

---

## Quick Start

```sh
# Launch desktop client
cargo run --release

# Run headless verification & screenshot capture
cargo run --release -- --headless --autoplay --screenshot vice_coast.png

# Run full unit & regression test suite
cargo test -- --test-threads=1

# Run release performance & frame-budget stress gates
cargo test --release stress_ -- --test-threads=1 --nocapture

# Rebuild all 27 glTF/GLB assets with Blender 5.3
blender --background --python assets/blender/build_all_blender_5.py
```

Prebuilt installers and packages for Windows, macOS, Linux, Android (`.apk`), iOS Simulator (`.app`), and WebAssembly are published on the [Releases](https://github.com/vshengbro/euv-gta/releases) page.

---

## Controls

| Input                                   | Action                                                                                                                                                   |
| :-------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `W` `A` `S` `D` / `Shift` / `Space`     | Move / Sprint / Jump (or Handbrake in vehicle)                                                                                                           |
| `F` / `E` / `M` / `C` / `V`             | Enter/Exit vehicle · Interact · Start mission · Switch protagonist · Camera mode                                                                         |
| `Q` (hold) / `1`–`9` / `R` / Left Click | Radial Weapon Wheel (slow-mo) · Select weapon · Reload · Fire                                                                                            |
| `Home` / `` ` `` / `~` (or `F1` on Web) | Open 7-tab built-in Cheat Trainer (or type classic codes like `HESOYAM`, `BAGUVIX`, `AEZAKMI`, `ROCKETMAN`)                                              |
| `P`                                     | Toggle 6-DOF Free-Cam Photo Mode (`WASD`/`Space`/`C` fly · `Arrows` aim · `F` filter · `T` time · `Z`/`X` roll · `-`/`=` FOV · `H` hide HUD · `R` reset) |
| `Esc` / `/`                             | Steam Pause Menu (Save Slots, Settings, Achievements, Trainer) · Slash command console                                                                   |

---

## Workspace Architecture

| Path                                                          | Responsibility                                                                                                  |
| :------------------------------------------------------------ | :-------------------------------------------------------------------------------------------------------------- |
| `src/app/`                                                    | Native, headless CLI screenshot, mobile bridge, and WebAssembly entrypoints.                                    |
| `src/city/`                                                   | 3072m 10-district city, 12 landmarks, traffic signals, pickups, 16x16 chunks, and GPS routing.                  |
| `src/vehicle/`, `src/npc/`                                    | 10 vehicle classes (2/4/6 wheels, heli, boat), traffic AI, crowd, SWAT, roadblocks, and 1–5★ Wanted AI.         |
| `src/player/`, `src/combat/`, `src/mission/`                  | 3 protagonists, 12 weapons, ballistics, 10 rotating missions (incl. Rampage), and slash console.                |
| `src/cheat/`                                                  | 7-tab Cheat Trainer, 27 classic real-time cheat codes, and 6-DOF Photo Mode with 5 color filters.               |
| `src/save/`                                                   | CRC32-verified atomic save slots (`0` Autosave + `1–3` Manual), `.bak` recovery, settings, and 12 achievements. |
| `src/asset/`, `src/material/`, `src/skeleton/`, `src/render/` | 27 Blender GLBs + 5 procedural prototypes, 512px PBR textures, GPU skinning, frustum culling, and instancing.   |
| `src/input/`, `src/ui/`, `src/audio/`, `src/vfx/`             | Desktop/touch controls, Steam Lobby/Pause/Settings/Save/Achievements/Weapon Wheel HUD, audio, and VFX.          |
| `src/scene/`, `src/atmosphere/`                               | Central simulation orchestration, weather presets, and phase-aligned day/night atmosphere.                      |
| `scripts/ci/`                                                 | Signed Android APK and iOS Simulator `.app` bundle builders.                                                    |
| `tests/`                                                      | Modular unit, persistence, cheat, world, and release stress benchmark suites.                                   |

---

## Documentation

- [Live WebAssembly Build](https://vshengbro.github.io/euv-gta/)
- [Multi-Platform Releases](https://github.com/vshengbro/euv-gta/releases)
- [GitHub Actions Workflows](https://github.com/vshengbro/euv-gta/actions)

---

## Contributing

https://github.com/vshengbro/euv-gta/pulls

---

## License

MIT — see [LICENSE](./LICENSE).

---

## Contact

Maintained by [vshengbro](https://github.com/vshengbro).
