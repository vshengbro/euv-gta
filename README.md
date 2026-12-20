<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="EuvGTA logo" height="140">

# EuvGTA

**Open-world 3D coastal metropolis sandbox in pure Rust with Euv and Blender 5.3**

_Multi-district city · OBB collision & vehicles · Desktop, mobile, and WebAssembly_

[![CI Status](https://img.shields.io/github/actions/workflow/status/vshengbro/euv-gta/pages.yml?style=flat-square&label=Pages)](https://github.com/vshengbro/euv-gta/actions)
[![Release](https://img.shields.io/github/v/release/vshengbro/euv-gta?style=flat-square)](https://github.com/vshengbro/euv-gta/releases)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Live Web Demo](https://vshengbro.github.io/euv-gta/) · [Releases](https://github.com/vshengbro/euv-gta/releases) · [Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture)

</div>

---

## Overview

EuvGTA is a native Rust open-world action sandbox powered by the `euv` UI and 3D rendering runtime. Its 3D vehicles, characters, architecture, and coastal props are authored with a Blender 5.3.0 Principled BSDF glTF pipeline. The runtime supports multi-district free roam, OBB vehicle and rotated-building collision, traffic and wanted escalation, missions, adaptive mobile culling, safe-area HUD layout, and swipe controls across desktop, mobile, and WebAssembly browsers.

```mermaid
flowchart LR
    Blender["assets/blender: Blender 5.3"] --> GLB["assets/models: .glb PBR"]
    GLB --> Asset["src/asset & src/render"]
    App["src/app: native, mobile, web"] --> Scene["src/scene: game loop"]
    Scene --> World["city · vehicle · npc · combat · mission"]
    Scene --> UI["src/input & src/ui"]
    Asset --> Euv["euv runtime"]
    UI --> Euv
```

---

## Quick Start

Ensure the `euv` workspace is checked out alongside this repository at `../euv`.

```sh
# Launch desktop client
cargo run --release

# Run headless verification and tests
cargo run -- --headless
cargo test -- --test-threads=1

# Rebuild all 27 glTF/GLB assets with Blender 5.3
blender --background --python assets/blender/build_all_blender_5.py
```

Prebuilt installers and packages for Windows, macOS, Linux, Android (`.apk`), iOS Simulator (`.app`), and WebAssembly are published on the [Releases](https://github.com/vshengbro/euv-gta/releases) page.

---

## Workspace Architecture

| Path                                              | Responsibility                                                           |
| :------------------------------------------------ | :----------------------------------------------------------------------- |
| `src/app/`                                        | Native, mobile bridge, and WebAssembly entrypoints.                      |
| `src/city/`                                       | District layout, rotated building/prop colliders, and spatial grid.      |
| `src/vehicle/`, `src/npc/`                        | Vehicle dynamics, OBB collision, traffic, pedestrians, and wanted level. |
| `src/player/`, `src/combat/`, `src/mission/`      | Protagonist profiles, weapons, ballistics, and missions.                 |
| `src/asset/`, `src/material/`, `src/render/`      | glTF loader, PBR materials, culling, light budgets, and GPU passes.      |
| `src/input/`, `src/ui/`, `src/audio/`, `src/vfx/` | Desktop/swipe controls, safe-area responsive HUD, audio, and effects.    |
| `src/scene/`, `src/atmosphere/`                   | Scene orchestration, weather, and day-night lighting.                    |
| `assets/blender/`, `assets/models/`               | Blender 5.3.0 modeling script and exported `.glb` assets.                |
| `scripts/ci/`                                     | Signed Android APK and iOS Simulator `.app` bundle builders.             |
| `tests/`                                          | Collision, simulation, and gameplay regression test suites.              |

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
