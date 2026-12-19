use super::*;

/// Deterministic LCG pseudo-random helper returning `[0.0, 1.0)`.
///
/// # Arguments
///
/// - `&mut u64` - Mutable PRNG state.
///
/// # Returns
///
/// - `f32` - Uniform pseudo-random float in `[0.0, 1.0)`.
fn next_rng(seed: &mut u64) -> f32 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((*seed >> 40) as f32) / 16_777_216.0
}

/// Converts a world X or Z coordinate into a clamped spatial collision grid cell index.
///
/// # Arguments
///
/// - `f32` - World X or Z coordinate in meters.
///
/// # Returns
///
/// - `usize` - Grid cell index in `0..COLLIDER_GRID_DIM`.
pub(crate) fn world_to_cell(coord: f32) -> usize {
    let norm: f32 = (coord + CITY_HALF_EXTENT) / COLLIDER_CELL_SIZE;
    (norm.floor() as isize).clamp(0, (COLLIDER_GRID_DIM as isize) - 1) as usize
}

/// Classifies world coordinates `(x, z)` into one of the ten Vice Coast districts.
///
/// # Arguments
///
/// - `f32` - World X coordinate.
/// - `f32` - World Z coordinate.
///
/// # Returns
///
/// - `District` - Geographic district.
pub(crate) fn detect_district(x: f32, z: f32) -> District {
    if x >= 960.0 && z.abs() <= 280.0 {
        return District::StarfishIsland;
    }
    if x >= BEACH_START_X - 24.0 {
        return District::ViceBeach;
    }
    if x <= -800.0 && (-580.0..=320.0).contains(&z) {
        return District::MilitaryBase;
    }
    if z <= -720.0 && x < 0.0 {
        return District::VinewoodHills;
    }
    if z <= -720.0 {
        return District::CoastalHighway;
    }
    if z >= 480.0 && x >= 180.0 {
        return District::HarborDocks;
    }
    if z >= 380.0 && x <= -240.0 {
        return District::SunsetAirport;
    }
    if x >= 280.0 {
        return District::NeonStrip;
    }
    if x <= -240.0 && z <= 120.0 {
        return District::PalmHills;
    }
    District::Downtown
}

/// Computes ground surface elevation at `(x, z)` accounting for roads, causeway bridge, island, beach, and stunt ramps.
///
/// # Arguments
///
/// - `&CityWorld` - City world dataset.
/// - `f32` - World X coordinate.
/// - `f32` - World Z coordinate.
///
/// # Returns
///
/// - `f32` - Surface height in meters.
pub(crate) fn compute_ground_height(city: &CityWorld, x: f32, z: f32) -> f32 {
    let on_causeway: bool = (710.0..=1000.0).contains(&x) && z.abs() <= 16.0;
    let on_island: bool = (980.0..=1380.0).contains(&x) && z.abs() <= 260.0;
    let mut base_y: f32 = if on_causeway {
        let t: f32 = ((x - 710.0) / 290.0).clamp(0.0, 1.0);
        SIDEWALK_HEIGHT + 0.16 + (t * PI).sin() * 2.4
    } else if on_island {
        if z.abs() <= ROAD_HALF_WIDTH || (x - 1180.0).abs() <= ROAD_HALF_WIDTH {
            0.22
        } else {
            SIDEWALK_HEIGHT + 0.12
        }
    } else if x >= OCEAN_START_X {
        WATER_LEVEL_Y
    } else if x >= BEACH_START_X {
        let t: f32 = ((x - BEACH_START_X) / (OCEAN_START_X - BEACH_START_X)).clamp(0.0, 1.0);
        SIDEWALK_HEIGHT * (1.0 - t) + WATER_LEVEL_Y * t
    } else {
        let mut on_road: bool = false;
        for &rc in city.get_road_coords() {
            if (x - rc).abs() <= ROAD_HALF_WIDTH || (z - rc).abs() <= ROAD_HALF_WIDTH {
                on_road = true;
                break;
            }
        }
        let in_airport: bool = (-1300.0..=-320.0).contains(&x) && (420.0..=1260.0).contains(&z);
        let in_military: bool = (-1380.0..=-820.0).contains(&x) && (-560.0..=300.0).contains(&z);
        let is_flat_pad: bool = in_airport || in_military;
        if on_road || is_flat_pad {
            0.02
        } else {
            SIDEWALK_HEIGHT
        }
    };
    for ramp in city.get_stunt_ramps() {
        let rp: [f32; 3] = ramp.get_pos();
        let dx: f32 = x - rp[0];
        let dz: f32 = z - rp[2];
        let sy: f32 = ramp.get_yaw().sin();
        let cy: f32 = ramp.get_yaw().cos();
        let local_f: f32 = dx * sy + dz * cy;
        let local_r: f32 = dx * cy - dz * sy;
        if local_r.abs() <= RAMP_HALF_WIDTH && (0.0..=RAMP_LENGTH).contains(&local_f) {
            let t: f32 = local_f / RAMP_LENGTH;
            let ry: f32 = rp[1] + t * RAMP_HEIGHT;
            if ry > base_y {
                base_y = ry;
            }
        }
    }
    base_y
}

/// Pushes a circle `(px, pz, radius)` out of an axis-aligned 2D rectangle `[bmin, bmax]`.
///
/// # Arguments
///
/// - `f32` - Circle X center.
/// - `f32` - Circle Z center.
/// - `f32` - Circle radius.
/// - `[f32; 3]` - Box minimum corner.
/// - `[f32; 3]` - Box maximum corner.
///
/// # Returns
///
/// - `(f32, f32, bool)` - Resolved `(x, z)` and whether an overlap was resolved.
pub(crate) fn resolve_aabb_circle(
    px: f32,
    pz: f32,
    radius: f32,
    bmin: [f32; 3],
    bmax: [f32; 3],
) -> (f32, f32, bool) {
    let cx: f32 = px.clamp(bmin[0], bmax[0]);
    let cz: f32 = pz.clamp(bmin[2], bmax[2]);
    let dx: f32 = px - cx;
    let dz: f32 = pz - cz;
    let d2: f32 = dx * dx + dz * dz;
    if d2 >= radius * radius {
        return (px, pz, false);
    }
    if d2 > 1e-6 {
        let d: f32 = d2.sqrt();
        let push: f32 = radius - d;
        (px + (dx / d) * push, pz + (dz / d) * push, true)
    } else {
        let left: f32 = (px - bmin[0]).abs();
        let right: f32 = (bmax[0] - px).abs();
        let front: f32 = (pz - bmin[2]).abs();
        let back: f32 = (bmax[2] - pz).abs();
        let m: f32 = left.min(right).min(front).min(back);
        if (m - left).abs() < 1e-4 {
            (bmin[0] - radius, pz, true)
        } else if (m - right).abs() < 1e-4 {
            (bmax[0] + radius, pz, true)
        } else if (m - front).abs() < 1e-4 {
            (px, bmin[2] - radius, true)
        } else {
            (px, bmax[2] + radius, true)
        }
    }
}

/// Performs slab-method ray vs AABB intersection test.
///
/// # Arguments
///
/// - `[f32; 3]` - Ray origin.
/// - `[f32; 3]` - Ray direction.
/// - `[f32; 3]` - Box minimum corner.
/// - `[f32; 3]` - Box maximum corner.
/// - `f32` - Maximum ray distance.
///
/// # Returns
///
/// - `Option<f32>` - Nearest hit distance `t` if intersected within `[0.0, max_t]`.
pub(crate) fn ray_vs_aabb(
    origin: [f32; 3],
    dir: [f32; 3],
    bmin: [f32; 3],
    bmax: [f32; 3],
    max_t: f32,
) -> Option<f32> {
    let mut tmin: f32 = 0.0;
    let mut tmax: f32 = max_t;
    for axis in 0..3_usize {
        if dir[axis].abs() < 1e-6 {
            if origin[axis] < bmin[axis] || origin[axis] > bmax[axis] {
                return None;
            }
        } else {
            let inv: f32 = 1.0 / dir[axis];
            let mut t1: f32 = (bmin[axis] - origin[axis]) * inv;
            let mut t2: f32 = (bmax[axis] - origin[axis]) * inv;
            if t1 > t2 {
                swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

/// Computes a conservative world-space AABB collider matching rotated building footprints and GLB overhangs.
///
/// # Arguments
///
/// - `MeshAssetId` - Building prototype asset.
/// - `[f32; 3]` - Building base world position `[x, y, z]`.
/// - `[f32; 3]` - Building scale `[foot_w, height, foot_d]`.
/// - `f32` - Building yaw rotation in radians.
///
/// # Returns
///
/// - `([f32; 3], [f32; 3])` - Conservative `(bmin, bmax)` world-space collider bounds.
pub(crate) fn building_collider_bounds(
    mesh: MeshAssetId,
    pos: [f32; 3],
    scale: [f32; 3],
    yaw: f32,
) -> ([f32; 3], [f32; 3]) {
    let ext_mult: f32 = match mesh {
        MeshAssetId::BuildingTwisted
        | MeshAssetId::BuildingArtDeco
        | MeshAssetId::BuildingBoutique => 0.55,
        MeshAssetId::BuildingCantilever => 0.53,
        MeshAssetId::BuildingChamfered => 0.52,
        _ => 0.50,
    };
    let h_mult: f32 = match mesh {
        MeshAssetId::BuildingArtDeco
        | MeshAssetId::BuildingCylindrical
        | MeshAssetId::BuildingTwisted => 1.03,
        _ => 1.00,
    };
    let quarter_turns: i32 = (yaw / FRAC_PI_2).round() as i32;
    let (local_hx, local_hz): (f32, f32) = (scale[0] * ext_mult, scale[2] * ext_mult);
    let (hx, hz): (f32, f32) = if quarter_turns.abs() % 2 == 1 {
        (local_hz, local_hx)
    } else {
        (local_hx, local_hz)
    };
    (
        [pos[0] - hx, 0.0, pos[2] - hz],
        [pos[0] + hx, pos[1] + scale[1] * h_mult, pos[2] + hz],
    )
}

/// Resolves 2D SAT overlap between a yaw-rotated vehicle OBB and an axis-aligned building AABB.
///
/// # Arguments
///
/// - `f32` - OBB center X.
/// - `f32` - OBB center Z.
/// - `f32` - OBB yaw angle in radians (`+Z` forward).
/// - `f32` - OBB local half-width along local `+X`.
/// - `f32` - OBB local half-length along local `+Z`.
/// - `[f32; 3]` - AABB minimum corner.
/// - `[f32; 3]` - AABB maximum corner.
///
/// # Returns
///
/// - `(f32, f32, bool)` - Resolved OBB center `(x, z)` and whether an overlap was resolved.
pub(crate) fn resolve_aabb_obb(
    px: f32,
    pz: f32,
    yaw: f32,
    hx: f32,
    hz: f32,
    bmin: [f32; 3],
    bmax: [f32; 3],
) -> (f32, f32, bool) {
    let sy: f32 = yaw.sin();
    let cy: f32 = yaw.cos();
    let ux: [f32; 2] = [cy, -sy];
    let uz: [f32; 2] = [sy, cy];
    let bcx: f32 = (bmin[0] + bmax[0]) * 0.5;
    let bcz: f32 = (bmin[2] + bmax[2]) * 0.5;
    let bhx: f32 = (bmax[0] - bmin[0]) * 0.5;
    let bhz: f32 = (bmax[2] - bmin[2]) * 0.5;
    let dx: f32 = px - bcx;
    let dz: f32 = pz - bcz;
    let axes: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], ux, uz];
    let mut min_overlap: f32 = f32::MAX;
    let mut best_axis: [f32; 2] = [1.0, 0.0];
    for axis in axes {
        let proj_d: f32 = dx * axis[0] + dz * axis[1];
        let r_aabb: f32 = bhx * axis[0].abs() + bhz * axis[1].abs();
        let r_obb: f32 = hx * (ux[0] * axis[0] + ux[1] * axis[1]).abs()
            + hz * (uz[0] * axis[0] + uz[1] * axis[1]).abs();
        let overlap: f32 = r_aabb + r_obb - proj_d.abs();
        if overlap <= 0.0 {
            return (px, pz, false);
        }
        if overlap < min_overlap {
            min_overlap = overlap;
            let sign: f32 = if proj_d >= 0.0 { 1.0 } else { -1.0 };
            best_axis = [axis[0] * sign, axis[1] * sign];
        }
    }
    (
        px + best_axis[0] * min_overlap,
        pz + best_axis[1] * min_overlap,
        true,
    )
}

/// Inserts a solid collider into the collider list and spatial grid buckets.
///
/// # Arguments
///
/// - `&mut Vec<BuildingCollider>` - Master collider list.
/// - `&mut [Vec<usize>]` - Flattened `COLLIDER_GRID_DIM x COLLIDER_GRID_DIM` spatial index.
/// - `[f32; 3]` - Collider AABB minimum.
/// - `[f32; 3]` - Collider AABB maximum.
fn push_collider(
    colliders: &mut Vec<BuildingCollider>,
    grid: &mut [Vec<usize>],
    bmin: [f32; 3],
    bmax: [f32; 3],
) {
    let idx: usize = colliders.len();
    colliders.push(BuildingCollider::new(bmin, bmax));
    let cx0: usize = world_to_cell(bmin[0]);
    let cx1: usize = world_to_cell(bmax[0]);
    let cz0: usize = world_to_cell(bmin[2]);
    let cz1: usize = world_to_cell(bmax[2]);
    for cz in cz0..=cz1 {
        for cx in cx0..=cx1 {
            grid[cz * COLLIDER_GRID_DIM + cx].push(idx);
        }
    }
}

/// Chooses a sculpted skyscraper archetype and architectural color tint for a district plot.
///
/// # Arguments
///
/// - `District` - District classification.
/// - `&mut u64` - Deterministic PRNG state.
///
/// # Returns
///
/// - `(MeshAssetId, f32, [f32; 4])` - `(archetype_mesh, height_meters, facade_tint)`.
fn pick_district_building(district: District, seed: &mut u64) -> (MeshAssetId, f32, [f32; 4]) {
    let r: f32 = next_rng(seed);
    let h_rand: f32 = next_rng(seed);
    match district {
        District::Downtown => {
            let mesh: MeshAssetId = if r < 0.28 {
                MeshAssetId::BuildingChamfered
            } else if r < 0.52 {
                MeshAssetId::BuildingTwisted
            } else if r < 0.76 {
                MeshAssetId::BuildingCantilever
            } else {
                MeshAssetId::BuildingCylindrical
            };
            let h: f32 = 64.0 + h_rand * 86.0;
            let tint: [f32; 4] = [0.88 + r * 0.12, 0.92 + r * 0.08, 1.0, 1.0];
            (mesh, h, tint)
        }
        District::NeonStrip => {
            let mesh: MeshAssetId = if r < 0.55 {
                MeshAssetId::BuildingArtDeco
            } else if r < 0.80 {
                MeshAssetId::BuildingCylindrical
            } else {
                MeshAssetId::BuildingBoutique
            };
            let h: f32 = 30.0 + h_rand * 40.0;
            let tint: [f32; 4] = if r < 0.33 {
                [1.0, 0.90, 0.94, 1.0]
            } else if r < 0.66 {
                [0.88, 0.98, 1.0, 1.0]
            } else {
                [1.0, 0.96, 0.86, 1.0]
            };
            (mesh, h, tint)
        }
        District::PalmHills | District::VinewoodHills | District::StarfishIsland => {
            let mesh: MeshAssetId = if r < 0.75 {
                MeshAssetId::BuildingBoutique
            } else {
                MeshAssetId::BuildingArtDeco
            };
            let h: f32 = 12.0 + h_rand * 16.0;
            let tint: [f32; 4] = [0.98, 0.95, 0.90, 1.0];
            (mesh, h, tint)
        }
        District::CoastalHighway => {
            let mesh: MeshAssetId = if r < 0.55 {
                MeshAssetId::BuildingBoutique
            } else {
                MeshAssetId::BuildingCylindrical
            };
            let h: f32 = 18.0 + h_rand * 28.0;
            let tint: [f32; 4] = [0.94, 0.96, 1.0, 1.0];
            (mesh, h, tint)
        }
        _ => {
            let mesh: MeshAssetId = MeshAssetId::BuildingBoutique;
            let h: f32 = 14.0 + h_rand * 18.0;
            let tint: [f32; 4] = [0.90, 0.90, 0.92, 1.0];
            (mesh, h, tint)
        }
    }
}

/// Builds the complete 3072m x 3072m Vice Coast open world with 10 districts, Starfish Island causeway, airport, military base, and spatial grid.
///
/// # Returns
///
/// - `CityWorld` - Generated city layout ready for rendering and physics.
pub(crate) fn build_city_world() -> CityWorld {
    let mut seed: u64 = 0x5649_4345_3072_u64;
    let mut static_boxes: Vec<StaticCityBox> = Vec::with_capacity(768);
    let mut buildings: Vec<BuildingInstance> = Vec::with_capacity(440);
    let mut props: Vec<PropInstance> = Vec::with_capacity(960);
    let mut initial_street_props: Vec<StreetProp> = Vec::with_capacity(220);
    let mut colliders: Vec<BuildingCollider> = Vec::with_capacity(560);
    let mut collider_grid: Vec<Vec<usize>> =
        vec![Vec::new(); COLLIDER_GRID_DIM * COLLIDER_GRID_DIM];
    let mut road_lanes: Vec<RoadLane> = Vec::with_capacity(80);
    let mut street_lights: Vec<StreetLightNode> = Vec::with_capacity(240);
    let road_coords: Vec<f32> = (-8..=7)
        .map(|i: i32| i as f32 * BLOCK_PITCH)
        .collect::<Vec<f32>>();
    let urban_min_x: f32 = -768.0;
    let urban_max_x: f32 = 672.0;
    let urban_min_z: f32 = -768.0;
    let urban_max_z: f32 = 768.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::ParkGrass,
        [-CITY_HALF_EXTENT, -1.6, -CITY_HALF_EXTENT],
        [BEACH_START_X, 0.0, CITY_HALF_EXTENT],
        14.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::SidewalkConcrete,
        [urban_min_x - 36.0, -0.4, urban_min_z - 36.0],
        [BEACH_START_X, SIDEWALK_HEIGHT, urban_max_z + 36.0],
        8.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::BeachSand,
        [BEACH_START_X, -0.5, -CITY_HALF_EXTENT],
        [OCEAN_START_X + 24.0, 0.14, CITY_HALF_EXTENT],
        10.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::OceanWater,
        [
            OCEAN_START_X - 8.0,
            WATER_LEVEL_Y - 0.6,
            -CITY_HALF_EXTENT - 240.0,
        ],
        [
            CITY_HALF_EXTENT + 240.0,
            WATER_LEVEL_Y,
            CITY_HALF_EXTENT + 240.0,
        ],
        24.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::WoodDock,
        [BEACH_START_X - 14.0, 0.16, -860.0],
        [BEACH_START_X + 8.0, 0.34, 860.0],
        4.0,
    ));
    for pier_z in [-540.0_f32, -240.0_f32, 240.0_f32, 580.0_f32] {
        static_boxes.push(StaticCityBox::new(
            MaterialId::WoodDock,
            [BEACH_START_X + 6.0, 0.12, pier_z - 7.0],
            [OCEAN_START_X + 120.0, 0.42, pier_z + 7.0],
            4.0,
        ));
        for bx_i in 0..4_usize {
            let bollard_x: f32 = BEACH_START_X + 26.0 + bx_i as f32 * 38.0;
            initial_street_props.push(StreetProp {
                pos: [bollard_x, 0.72, pier_z - 6.1],
                vel: [0.0; 3],
                rot_y: 0.0,
                tilt: 0.0,
                scale: [0.34, 0.62, 0.34],
                color: [0.22, 0.24, 0.28, 1.0],
                knocked: false,
            });
            initial_street_props.push(StreetProp {
                pos: [bollard_x, 0.72, pier_z + 6.1],
                vel: [0.0; 3],
                rot_y: 0.0,
                tilt: 0.0,
                scale: [0.34, 0.62, 0.34],
                color: [0.22, 0.24, 0.28, 1.0],
                knocked: false,
            });
        }
    }
    for median_x in [-288.0_f32, -96.0_f32, 96.0_f32, 288.0_f32] {
        static_boxes.push(StaticCityBox::new(
            MaterialId::SidewalkConcrete,
            [median_x - 0.55, 0.18, -560.0],
            [median_x + 0.55, 0.36, 560.0],
            6.0,
        ));
    }
    for seg in 0..10_usize {
        let x0: f32 = 710.0 + seg as f32 * 29.0;
        let x1: f32 = x0 + 30.0;
        let mid_t: f32 = ((seg as f32 + 0.5) / 10.0).clamp(0.0, 1.0);
        let deck_y: f32 = SIDEWALK_HEIGHT + 0.16 + (mid_t * PI).sin() * 2.4;
        static_boxes.push(StaticCityBox::new(
            MaterialId::AsphaltRoad,
            [x0, deck_y - 0.5, -13.0],
            [x1, deck_y, 13.0],
            6.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::SidewalkConcrete,
            [x0, deck_y, -15.5],
            [x1, deck_y + 1.05, -13.0],
            4.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::SidewalkConcrete,
            [x0, deck_y, 13.0],
            [x1, deck_y + 1.05, 15.5],
            4.0,
        ));
        push_collider(
            &mut colliders,
            &mut collider_grid,
            [x0, deck_y, -15.5],
            [x1, deck_y + 1.8, -13.0],
        );
        push_collider(
            &mut colliders,
            &mut collider_grid,
            [x0, deck_y, 13.0],
            [x1, deck_y + 1.8, 15.5],
        );
        if seg % 2 == 1 {
            props.push(PropInstance::new(
                MeshAssetId::StreetLamp,
                [x0 + 14.0, deck_y + 0.1, -13.8],
                0.0,
                1.0,
            ));
            push_collider(
                &mut colliders,
                &mut collider_grid,
                [x0 + 14.0 - 0.30, deck_y, -13.8 - 0.30],
                [x0 + 14.0 + 0.30, deck_y + 7.8, -13.8 + 0.30],
            );
            street_lights.push(StreetLightNode::new(
                [x0 + 14.0, deck_y + 7.5, -13.8],
                [1.0, 0.82, 0.52],
                10.0,
                38.0,
                true,
            ));
        }
    }
    static_boxes.push(StaticCityBox::new(
        MaterialId::BeachSand,
        [972.0, -0.6, -276.0],
        [1396.0, 0.24, 276.0],
        10.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::ParkGrass,
        [988.0, 0.0, -256.0],
        [1376.0, SIDEWALK_HEIGHT + 0.12, 256.0],
        10.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::AsphaltRoad,
        [990.0, 0.02, -ROAD_HALF_WIDTH],
        [1360.0, 0.26, ROAD_HALF_WIDTH],
        8.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::AsphaltRoad,
        [1180.0 - ROAD_HALF_WIDTH, 0.02, -230.0],
        [1180.0 + ROAD_HALF_WIDTH, 0.26, 230.0],
        8.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [1146.0, SIDEWALK_HEIGHT + 0.12, -34.0],
        [1214.0, SIDEWALK_HEIGHT + 0.36, 34.0],
        6.0,
    ));
    for &(vx, vz) in &[
        (1065.0_f32, -130.0_f32),
        (1065.0, 130.0),
        (1290.0, -130.0),
        (1290.0, 130.0),
        (1180.0, -190.0),
        (1180.0, 190.0),
    ] {
        let (mesh, h, tint): (MeshAssetId, f32, [f32; 4]) =
            pick_district_building(District::StarfishIsland, &mut seed);
        let b_pos: [f32; 3] = [vx, SIDEWALK_HEIGHT + 0.12, vz];
        let b_scale: [f32; 3] = [28.0, h + 6.0, 26.0];
        buildings.push(BuildingInstance::new(mesh, b_pos, b_scale, 0.0, tint));
        let (bmin, bmax): ([f32; 3], [f32; 3]) =
            building_collider_bounds(mesh, b_pos, b_scale, 0.0);
        push_collider(&mut colliders, &mut collider_grid, bmin, bmax);
        props.push(PropInstance::new(
            MeshAssetId::PalmTree,
            [vx - 20.0, SIDEWALK_HEIGHT + 0.12, vz + 16.0],
            next_rng(&mut seed) * TAU,
            1.2,
        ));
        push_collider(
            &mut colliders,
            &mut collider_grid,
            [vx - 20.0 - 0.50, 0.0, vz + 16.0 - 0.50],
            [vx - 20.0 + 0.50, SIDEWALK_HEIGHT + 9.0, vz + 16.0 + 0.50],
        );
    }
    for &rc in &road_coords {
        static_boxes.push(StaticCityBox::new(
            MaterialId::AsphaltRoad,
            [urban_min_x - 36.0, 0.0, rc - ROAD_HALF_WIDTH],
            [urban_max_x + 48.0, 0.20, rc + ROAD_HALF_WIDTH],
            8.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::AsphaltRoad,
            [rc - ROAD_HALF_WIDTH, 0.0, urban_min_z - 36.0],
            [rc + ROAD_HALF_WIDTH, 0.20, urban_max_z + 36.0],
            8.0,
        ));
        road_lanes.push(RoadLane::new(true, rc + 4.2, 1.0, urban_min_x, urban_max_x));
        road_lanes.push(RoadLane::new(
            true,
            rc - 4.2,
            -1.0,
            urban_min_x,
            urban_max_x,
        ));
        road_lanes.push(RoadLane::new(
            false,
            rc + 4.2,
            1.0,
            urban_min_z,
            urban_max_z,
        ));
        road_lanes.push(RoadLane::new(
            false,
            rc - 4.2,
            -1.0,
            urban_min_z,
            urban_max_z,
        ));
    }
    for &rx in &road_coords {
        for &rz in &road_coords {
            static_boxes.push(StaticCityBox::new(
                MaterialId::AsphaltCrosswalk,
                [rx - ROAD_HALF_WIDTH, 0.01, rz - ROAD_HALF_WIDTH],
                [rx + ROAD_HALF_WIDTH, 0.21, rz + ROAD_HALF_WIDTH],
                8.0,
            ));
            let lamp_x: f32 = rx + ROAD_HALF_WIDTH + 1.8;
            let lamp_z: f32 = rz + ROAD_HALF_WIDTH + 1.8;
            if ((rx as i32 / 96) + (rz as i32 / 96)).rem_euclid(2) == 0 {
                props.push(PropInstance::new(
                    MeshAssetId::StreetLamp,
                    [lamp_x, SIDEWALK_HEIGHT, lamp_z],
                    0.0,
                    1.0,
                ));
                street_lights.push(StreetLightNode::new(
                    [lamp_x, 7.6, lamp_z],
                    [1.0, 0.84, 0.56],
                    9.0,
                    36.0,
                    true,
                ));
            }
            if ((rx as i32 / 96).abs() + (rz as i32 / 96).abs()) % 3 == 0 {
                initial_street_props.push(StreetProp {
                    pos: [
                        rx - ROAD_HALF_WIDTH - 1.5,
                        SIDEWALK_HEIGHT + 0.45,
                        rz + ROAD_HALF_WIDTH + 3.0,
                    ],
                    vel: [0.0; 3],
                    rot_y: 0.0,
                    tilt: 0.0,
                    scale: [0.38, 0.90, 0.38],
                    color: [0.92, 0.16, 0.12, 1.0],
                    knocked: false,
                });
                initial_street_props.push(StreetProp {
                    pos: [
                        rx + ROAD_HALF_WIDTH + 1.5,
                        SIDEWALK_HEIGHT + 0.32,
                        rz - ROAD_HALF_WIDTH - 4.0,
                    ],
                    vel: [0.0; 3],
                    rot_y: 0.4,
                    tilt: 0.0,
                    scale: [0.46, 0.64, 0.46],
                    color: [1.0, 0.48, 0.05, 1.0],
                    knocked: false,
                });
            }
        }
    }
    for bx in -8..7_i32 {
        for bz in -8..7_i32 {
            let cx: f32 = (bx as f32 + 0.5) * BLOCK_PITCH;
            let cz: f32 = (bz as f32 + 0.5) * BLOCK_PITCH;
            let dist: District = detect_district(cx, cz);
            if matches!(
                dist,
                District::SunsetAirport
                    | District::MilitaryBase
                    | District::ViceBeach
                    | District::StarfishIsland
            ) {
                continue;
            }
            if bx == 0 && bz == 0 {
                static_boxes.push(StaticCityBox::new(
                    MaterialId::MarblePlaza,
                    [cx - 34.0, SIDEWALK_HEIGHT, cz - 34.0],
                    [cx + 34.0, SIDEWALK_HEIGHT + 0.25, cz + 34.0],
                    6.0,
                ));
                continue;
            }
            if matches!(dist, District::HarborDocks) {
                let w: f32 = 24.0;
                let d: f32 = 16.0;
                let h: f32 = 12.0 + next_rng(&mut seed) * 8.0;
                static_boxes.push(StaticCityBox::new(
                    MaterialId::BrickWarehouse,
                    [cx - w * 0.5, SIDEWALK_HEIGHT, cz - d * 0.5],
                    [cx + w * 0.5, SIDEWALK_HEIGHT + h, cz + d * 0.5],
                    5.0,
                ));
                push_collider(
                    &mut colliders,
                    &mut collider_grid,
                    [cx - w * 0.5, 0.0, cz - d * 0.5],
                    [cx + w * 0.5, SIDEWALK_HEIGHT + h, cz + d * 0.5],
                );
                for stack in 0..3_usize {
                    let sx: f32 = cx - 22.0 + stack as f32 * 15.0;
                    let sz: f32 = cz + 20.0;
                    let cmat: MaterialId = match stack {
                        0 => MaterialId::CarPaintCrimson,
                        1 => MaterialId::CarPaintCyan,
                        _ => MaterialId::CarPaintGold,
                    };
                    static_boxes.push(StaticCityBox::new(
                        cmat,
                        [sx - 6.0, SIDEWALK_HEIGHT, sz - 2.4],
                        [sx + 6.0, SIDEWALK_HEIGHT + 5.4, sz + 2.4],
                        4.0,
                    ));
                    push_collider(
                        &mut colliders,
                        &mut collider_grid,
                        [sx - 6.0, 0.0, sz - 2.4],
                        [sx + 6.0, SIDEWALK_HEIGHT + 5.4, sz + 2.4],
                    );
                }
                continue;
            }
            let sub_offsets: [(f32, f32); 2] = [(-17.0, -14.0), (17.0, 14.0)];
            for (ox, oz) in sub_offsets {
                let px: f32 = cx + ox;
                let pz: f32 = cz + oz;
                let (mesh, height, tint): (MeshAssetId, f32, [f32; 4]) =
                    pick_district_building(dist, &mut seed);
                let foot_w: f32 = 22.0 + next_rng(&mut seed) * 8.0;
                let foot_d: f32 = 22.0 + next_rng(&mut seed) * 8.0;
                let yaw: f32 = (next_rng(&mut seed) * 4.0).floor() * FRAC_PI_2;
                let b_pos: [f32; 3] = [px, SIDEWALK_HEIGHT, pz];
                let b_scale: [f32; 3] = [foot_w, height, foot_d];
                buildings.push(BuildingInstance::new(mesh, b_pos, b_scale, yaw, tint));
                let (bmin, bmax): ([f32; 3], [f32; 3]) =
                    building_collider_bounds(mesh, b_pos, b_scale, yaw);
                push_collider(&mut colliders, &mut collider_grid, bmin, bmax);
                if matches!(dist, District::NeonStrip | District::Downtown)
                    && next_rng(&mut seed) < 0.42
                {
                    let neon_col: [f32; 3] = if next_rng(&mut seed) < 0.5 {
                        [1.0, 0.14, 0.64]
                    } else {
                        [0.08, 0.92, 1.0]
                    };
                    street_lights.push(StreetLightNode::new(
                        [px, SIDEWALK_HEIGHT + 12.0, pz + foot_d * 0.5 + 2.5],
                        neon_col,
                        14.0,
                        42.0,
                        false,
                    ));
                }
            }
            if matches!(dist, District::PalmHills | District::VinewoodHills) {
                props.push(PropInstance::new(
                    MeshAssetId::PalmTree,
                    [cx - 24.0, SIDEWALK_HEIGHT, cz + 22.0],
                    next_rng(&mut seed) * TAU,
                    1.15,
                ));
                push_collider(
                    &mut colliders,
                    &mut collider_grid,
                    [cx - 24.0 - 0.46, 0.0, cz + 22.0 - 0.46],
                    [cx - 24.0 + 0.46, SIDEWALK_HEIGHT + 9.0, cz + 22.0 + 0.46],
                );
                props.push(PropInstance::new(
                    MeshAssetId::PalmTree,
                    [cx + 24.0, SIDEWALK_HEIGHT, cz - 22.0],
                    next_rng(&mut seed) * TAU,
                    1.10,
                ));
                push_collider(
                    &mut colliders,
                    &mut collider_grid,
                    [cx + 24.0 - 0.44, 0.0, cz - 22.0 - 0.44],
                    [cx + 24.0 + 0.44, SIDEWALK_HEIGHT + 9.0, cz - 22.0 + 0.44],
                );
            }
        }
    }
    static_boxes.push(StaticCityBox::new(
        MaterialId::AsphaltRoad,
        [-1300.0, 0.0, 420.0],
        [-320.0, 0.22, 1260.0],
        16.0,
    ));
    buildings.push(BuildingInstance::new(
        MeshAssetId::BuildingCantilever,
        [-420.0, 0.22, 520.0],
        [82.0, 32.0, 40.0],
        0.0,
        [0.92, 0.96, 1.0, 1.0],
    ));
    push_collider(
        &mut colliders,
        &mut collider_grid,
        [-461.0, 0.0, 500.0],
        [-379.0, 32.22, 540.0],
    );
    buildings.push(BuildingInstance::new(
        MeshAssetId::BuildingCylindrical,
        [-360.0, 0.22, 660.0],
        [20.0, 72.0, 20.0],
        0.0,
        [0.95, 0.95, 0.98, 1.0],
    ));
    push_collider(
        &mut colliders,
        &mut collider_grid,
        [-370.0, 0.0, 650.0],
        [-350.0, 72.22, 670.0],
    );
    static_boxes.push(StaticCityBox::new(
        MaterialId::AsphaltRoad,
        [-1380.0, 0.0, -560.0],
        [-820.0, 0.22, 300.0],
        14.0,
    ));
    buildings.push(BuildingInstance::new(
        MeshAssetId::BuildingArtDeco,
        [-1140.0, 0.22, -220.0],
        [52.0, 26.0, 36.0],
        0.0,
        [0.72, 0.76, 0.70, 1.0],
    ));
    push_collider(
        &mut colliders,
        &mut collider_grid,
        [-1166.0, 0.0, -238.0],
        [-1114.0, 26.22, -202.0],
    );
    for pz in (-840..=840).step_by(30) {
        let zf: f32 = pz as f32;
        if zf.abs() < 24.0 {
            continue;
        }
        props.push(PropInstance::new(
            MeshAssetId::PalmTree,
            [BEACH_START_X - 18.0, SIDEWALK_HEIGHT, zf],
            next_rng(&mut seed) * TAU,
            1.15 + next_rng(&mut seed) * 0.30,
        ));
        if pz % 60 == 0 {
            props.push(PropInstance::new(
                MeshAssetId::PalmTree,
                [BEACH_START_X + 26.0, 0.12, zf + 12.0],
                next_rng(&mut seed) * TAU,
                1.0 + next_rng(&mut seed) * 0.35,
            ));
        }
    }
    let stunt_ramps: Vec<StuntRampZone> = vec![
        StuntRampZone::new(
            [BEACH_START_X - 4.0, 0.20, 48.0],
            FRAC_PI_2,
            RAMP_NAME_BOARDWALK,
        ),
        StuntRampZone::new([0.0, 0.20, -96.0], 0.0, RAMP_NAME_DOWNTOWN),
        StuntRampZone::new([384.0, 0.20, 560.0], FRAC_PI_2, RAMP_NAME_HARBOR),
        StuntRampZone::new([-680.0, 0.22, 680.0], 0.0, RAMP_NAME_AIRPORT),
        StuntRampZone::new([384.0, 0.20, -48.0], 0.0, RAMP_NAME_NEON),
        StuntRampZone::new([-384.0, 0.20, -288.0], FRAC_PI_2, RAMP_NAME_PALMS),
        StuntRampZone::new([96.0, 0.20, -768.0], FRAC_PI_2, RAMP_NAME_HIGHWAY),
        StuntRampZone::new([-1040.0, 0.22, 40.0], 0.0, RAMP_NAME_MILITARY),
        StuntRampZone::new([1120.0, 0.26, -64.0], FRAC_PI_2, RAMP_NAME_ISLAND),
        StuntRampZone::new([-480.0, 0.20, -768.0], 0.0, RAMP_NAME_VINEWOOD),
    ];
    for ramp in &stunt_ramps {
        props.push(PropInstance::new(
            MeshAssetId::StuntRamp,
            ramp.get_pos(),
            ramp.get_yaw(),
            1.15,
        ));
    }
    let services: Vec<ServiceZone> = vec![
        ServiceZone::new(
            ServiceKind::PayNSpray,
            [96.0, 0.22, 96.0],
            11.0,
            SERVICE_PAY_N_SPRAY,
        ),
        ServiceZone::new(
            ServiceKind::AmmuNation,
            [-96.0, 0.22, 0.0],
            10.0,
            SERVICE_AMMU_NATION,
        ),
        ServiceZone::new(
            ServiceKind::Helipad,
            [48.0, 0.45, 48.0],
            14.0,
            SERVICE_HELIPAD,
        ),
        ServiceZone::new(
            ServiceKind::Safehouse,
            [384.0, 0.22, -96.0],
            11.0,
            SERVICE_SAFEHOUSE,
        ),
        ServiceZone::new(
            ServiceKind::MissionStart,
            [0.0, 0.22, 96.0],
            10.0,
            SERVICE_MISSION,
        ),
        ServiceZone::new(
            ServiceKind::PayNSpray,
            [-480.0, 0.22, 480.0],
            11.0,
            SERVICE_PAY_N_SPRAY,
        ),
        ServiceZone::new(
            ServiceKind::AmmuNation,
            [-960.0, 0.22, -96.0],
            11.0,
            SERVICE_AMMU_NATION,
        ),
        ServiceZone::new(
            ServiceKind::Safehouse,
            [1180.0, 0.36, 0.0],
            12.0,
            SERVICE_SAFEHOUSE,
        ),
        ServiceZone::new(
            ServiceKind::Safehouse,
            [-480.0, 0.22, -860.0],
            12.0,
            SERVICE_SAFEHOUSE,
        ),
    ];
    CityWorld {
        static_boxes,
        buildings,
        props,
        initial_street_props,
        colliders,
        collider_grid,
        road_lanes,
        services,
        stunt_ramps,
        street_lights,
        road_coords,
    }
}
