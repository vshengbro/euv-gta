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

/// Converts a world X or Z coordinate into a clamped spatial render chunk index.
///
/// # Arguments
///
/// - `f32` - World X or Z coordinate in meters.
///
/// # Returns
///
/// - `usize` - Chunk index in `0..CITY_CHUNK_DIM`.
pub(crate) fn world_to_chunk(coord: f32) -> usize {
    let norm: f32 = (coord + CITY_HALF_EXTENT) / CITY_CHUNK_SIZE;
    (norm.floor() as isize).clamp(0, (CITY_CHUNK_DIM as isize) - 1) as usize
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

/// Evaluates the Coastal Highway Overpass elevation at `(x, z)` if on its deck or approach ramps.
///
/// # Arguments
///
/// - `f32` - World X coordinate.
/// - `f32` - World Z coordinate.
///
/// # Returns
///
/// - `Option<f32>` - Overpass surface height when on the deck or ramps.
fn coastal_overpass_height(x: f32, z: f32) -> Option<f32> {
    if (z - OVERPASS_Z).abs() > OVERPASS_HALF_WIDTH {
        return None;
    }
    let west_start: f32 = OVERPASS_X_MIN - OVERPASS_RAMP_LEN;
    let east_end: f32 = OVERPASS_X_MAX + OVERPASS_RAMP_LEN;
    if (OVERPASS_X_MIN..=OVERPASS_X_MAX).contains(&x) {
        Some(OVERPASS_DECK_Y)
    } else if (west_start..OVERPASS_X_MIN).contains(&x) {
        let t: f32 = ((x - west_start) / OVERPASS_RAMP_LEN).clamp(0.0, 1.0);
        Some(0.02 + t * (OVERPASS_DECK_Y - 0.02))
    } else if (OVERPASS_X_MAX..=east_end).contains(&x) {
        let t: f32 = ((east_end - x) / OVERPASS_RAMP_LEN).clamp(0.0, 1.0);
        Some(0.02 + t * (OVERPASS_DECK_Y - 0.02))
    } else {
        None
    }
}

/// Computes ground surface elevation at `(x, z)` accounting for roads, overpass, piers, causeway bridge, island, beach, and stunt ramps.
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
    let mut on_pier: bool = false;
    if (BEACH_START_X + 6.0..=OCEAN_START_X + 120.0).contains(&x) {
        for pier_z in PIER_Z_COORDS {
            if (z - pier_z).abs() <= 7.0 {
                on_pier = true;
                break;
            }
        }
    }
    let mut base_y: f32 = if let Some(overpass_y) = coastal_overpass_height(x, z) {
        overpass_y
    } else if on_causeway {
        let t: f32 = ((x - 710.0) / 290.0).clamp(0.0, 1.0);
        SIDEWALK_HEIGHT + 0.16 + (t * PI).sin() * 2.4
    } else if on_island {
        if z.abs() <= ROAD_HALF_WIDTH || (x - 1180.0).abs() <= ROAD_HALF_WIDTH {
            0.22
        } else {
            SIDEWALK_HEIGHT + 0.12
        }
    } else if on_pier {
        0.42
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

/// Finds the nearest avenue coordinate in `road_coords` to a scalar world coordinate.
///
/// # Arguments
///
/// - `&[f32]` - Sorted avenue coordinates.
/// - `f32` - Query coordinate in meters.
///
/// # Returns
///
/// - `f32` - Nearest avenue coordinate (or `coord` if `road_coords` is empty).
fn nearest_road_coord(road_coords: &[f32], coord: f32) -> f32 {
    let mut best: f32 = coord;
    let mut best_d: f32 = f32::MAX;
    for &rc in road_coords {
        let d: f32 = (rc - coord).abs();
        if d < best_d {
            best_d = d;
            best = rc;
        }
    }
    best
}

/// Appends a waypoint to a GPS polyline when it is sufficiently distinct from the previous point.
///
/// # Arguments
///
/// - `&mut Vec<[f32; 2]>` - Destination waypoint polyline.
/// - `[f32; 2]` - Candidate `[x, z]` waypoint.
fn push_gps_point(points: &mut Vec<[f32; 2]>, pt: [f32; 2]) {
    if points.len() >= 6 {
        return;
    }
    if let Some(&last) = points.last() {
        let dx: f32 = pt[0] - last[0];
        let dz: f32 = pt[1] - last[1];
        if dx * dx + dz * dz < 36.0 {
            return;
        }
    }
    points.push(pt);
}

/// Builds a compact 2-to-6 point street-aligned GPS polyline between two world coordinates.
///
/// # Arguments
///
/// - `&CityWorld` - City road grid reference.
/// - `[f32; 2]` - Start `[x, z]` coordinate.
/// - `[f32; 2]` - Destination `[x, z]` coordinate.
///
/// # Returns
///
/// - `Vec<[f32; 2]>` - Compact street-aligned navigation polyline (up to 6 points).
pub(crate) fn build_gps_route(
    city: &CityWorld,
    from_xz: [f32; 2],
    to_xz: [f32; 2],
) -> Vec<[f32; 2]> {
    let mut route: Vec<[f32; 2]> = Vec::with_capacity(6);
    route.push(from_xz);
    let dx: f32 = to_xz[0] - from_xz[0];
    let dz: f32 = to_xz[1] - from_xz[1];
    let dist: f32 = (dx * dx + dz * dz).sqrt();
    let coords: &[f32] = city.get_road_coords().as_slice();
    if dist < 40.0 || coords.is_empty() {
        route.push(to_xz);
        return route;
    }
    let from_island: bool = from_xz[0] > 840.0;
    let to_island: bool = to_xz[0] > 840.0;
    if from_island != to_island {
        if from_island {
            push_gps_point(&mut route, [1000.0, 0.0]);
            push_gps_point(&mut route, [710.0, 0.0]);
            let end_rx: f32 = nearest_road_coord(coords, to_xz[0]);
            push_gps_point(&mut route, [end_rx, 0.0]);
            push_gps_point(&mut route, [end_rx, to_xz[1]]);
        } else {
            let start_rx: f32 = nearest_road_coord(coords, from_xz[0]);
            push_gps_point(&mut route, [start_rx, from_xz[1]]);
            push_gps_point(&mut route, [start_rx, 0.0]);
            push_gps_point(&mut route, [710.0, 0.0]);
            push_gps_point(&mut route, [1000.0, 0.0]);
        }
        if route.len() >= 6 {
            route[5] = to_xz;
        } else {
            push_gps_point(&mut route, to_xz);
        }
        return route;
    }
    let start_rx: f32 = nearest_road_coord(coords, from_xz[0]);
    let start_rz: f32 = nearest_road_coord(coords, from_xz[1]);
    let end_rx: f32 = nearest_road_coord(coords, to_xz[0]);
    let end_rz: f32 = nearest_road_coord(coords, to_xz[1]);
    if (from_xz[0] - start_rx).abs() <= (from_xz[1] - start_rz).abs() {
        push_gps_point(&mut route, [start_rx, from_xz[1]]);
        push_gps_point(&mut route, [start_rx, end_rz]);
        push_gps_point(&mut route, [end_rx, end_rz]);
    } else {
        push_gps_point(&mut route, [from_xz[0], start_rz]);
        push_gps_point(&mut route, [end_rx, start_rz]);
        push_gps_point(&mut route, [end_rx, end_rz]);
    }
    if route.len() >= 6 {
        route[5] = to_xz;
    } else if let Some(&last) = route.last() {
        let ldx: f32 = to_xz[0] - last[0];
        let ldz: f32 = to_xz[1] - last[1];
        if ldx * ldx + ldz * ldz > 1.0 {
            route.push(to_xz);
        }
    }
    route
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

/// Constructs a knockable or explosive [`StreetProp`] instance with zero initial velocity.
///
/// # Arguments
///
/// - `StreetPropKind` - Street prop archetype.
/// - `[f32; 3]` - World position `[x, y, z]`.
/// - `f32` - Initial yaw angle in radians.
/// - `[f32; 3]` - Visual box scale `[sx, sy, sz]`.
/// - `[f32; 4]` - RGBA base tint.
///
/// # Returns
///
/// - `StreetProp` - Initialized upright street prop.
fn make_street_prop(
    kind: StreetPropKind,
    pos: [f32; 3],
    rot_y: f32,
    scale: [f32; 3],
    color: [f32; 4],
) -> StreetProp {
    StreetProp {
        pos,
        vel: [0.0; 3],
        rot_y,
        tilt: 0.0,
        scale,
        color,
        knocked: false,
        kind,
        exploded: false,
    }
}

/// Populates Downtown Central Park and Fountain Plaza (`bx == 0 && bz == 0`) while keeping the helipad flight corridor clear.
///
/// # Arguments
///
/// - `f32` - Block center X coordinate (`48.0`).
/// - `f32` - Block center Z coordinate (`48.0`).
/// - `&mut Vec<StaticCityBox>` - Static terrain/architecture box list.
/// - `&mut Vec<PropInstance>` - Static prop list.
/// - `&mut Vec<StreetProp>` - Dynamic knockable street props list.
/// - `&mut Vec<StreetLightNode>` - City point light list.
/// - `(&mut Vec<BuildingCollider>, &mut [Vec<usize>])` - Solid collider list and spatial grid.
fn add_downtown_fountain_plaza(
    cx: f32,
    cz: f32,
    static_boxes: &mut Vec<StaticCityBox>,
    props: &mut Vec<PropInstance>,
    street_props: &mut Vec<StreetProp>,
    street_lights: &mut Vec<StreetLightNode>,
    col: (&mut Vec<BuildingCollider>, &mut [Vec<usize>]),
) {
    let (colliders, collider_grid): (&mut Vec<BuildingCollider>, &mut [Vec<usize>]) = col;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [cx - 34.0, SIDEWALK_HEIGHT, cz - 34.0],
        [cx + 34.0, SIDEWALK_HEIGHT + 0.25, cz + 34.0],
        6.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::ParkGrass,
        [cx - 33.0, SIDEWALK_HEIGHT + 0.25, cz - 33.0],
        [cx - 18.0, SIDEWALK_HEIGHT + 0.42, cz - 18.0],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::ParkGrass,
        [cx + 18.0, SIDEWALK_HEIGHT + 0.25, cz + 18.0],
        [cx + 33.0, SIDEWALK_HEIGHT + 0.42, cz + 33.0],
        4.0,
    ));
    let fx: f32 = cx + 16.0;
    let fz: f32 = cz - 18.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [fx - 8.5, SIDEWALK_HEIGHT + 0.25, fz - 8.5],
        [fx + 8.5, SIDEWALK_HEIGHT + 1.25, fz - 7.1],
        3.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [fx - 8.5, SIDEWALK_HEIGHT + 0.25, fz + 7.1],
        [fx + 8.5, SIDEWALK_HEIGHT + 1.25, fz + 8.5],
        3.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [fx - 8.5, SIDEWALK_HEIGHT + 0.25, fz - 7.1],
        [fx - 7.1, SIDEWALK_HEIGHT + 1.25, fz + 7.1],
        3.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [fx + 7.1, SIDEWALK_HEIGHT + 0.25, fz - 7.1],
        [fx + 8.5, SIDEWALK_HEIGHT + 1.25, fz + 7.1],
        3.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::OceanWater,
        [fx - 7.1, SIDEWALK_HEIGHT + 0.35, fz - 7.1],
        [fx + 7.1, SIDEWALK_HEIGHT + 1.08, fz + 7.1],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [fx - 2.2, SIDEWALK_HEIGHT + 0.35, fz - 2.2],
        [fx + 2.2, SIDEWALK_HEIGHT + 2.10, fz + 2.2],
        2.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::NeonCyan,
        [fx - 0.85, SIDEWALK_HEIGHT + 2.10, fz - 0.85],
        [fx + 0.85, SIDEWALK_HEIGHT + 6.40, fz + 0.85],
        2.0,
    ));
    push_collider(
        colliders,
        collider_grid,
        [fx - 8.5, 0.0, fz - 8.5],
        [fx + 8.5, SIDEWALK_HEIGHT + 2.2, fz + 8.5],
    );
    street_lights.push(StreetLightNode::new(
        [fx, SIDEWALK_HEIGHT + 6.6, fz],
        [0.14, 0.92, 1.0],
        18.0,
        46.0,
        false,
    ));
    for &(tx, tz) in &[
        (cx - 26.0, cz - 26.0),
        (cx - 26.0, cz + 26.0),
        (cx + 26.0, cz + 26.0),
        (cx + 26.0, cz - 28.0),
    ] {
        props.push(PropInstance::new(
            MeshAssetId::PalmTree,
            [tx, SIDEWALK_HEIGHT + 0.28, tz],
            tx * 0.13,
            1.15,
        ));
        push_collider(
            colliders,
            collider_grid,
            [tx - 0.45, 0.0, tz - 0.45],
            [tx + 0.45, SIDEWALK_HEIGHT + 9.0, tz + 0.45],
        );
    }
    for &(bx_p, bz_p, rot) in &[
        (fx - 11.2, fz, FRAC_PI_2),
        (fx + 11.2, fz, -FRAC_PI_2),
        (fx, fz + 11.2, 0.0),
        (cx - 28.0, cz, FRAC_PI_2),
    ] {
        street_props.push(make_street_prop(
            StreetPropKind::Bench,
            [bx_p, SIDEWALK_HEIGHT + 0.65, bz_p],
            rot,
            [1.90, 0.72, 0.62],
            [0.52, 0.34, 0.20, 1.0],
        ));
    }
}

/// Builds the scenic elevated Coastal Highway Overpass (`z = -768.0`) with ramps, piers, arches, and Downtown skyline skybridges.
///
/// # Arguments
///
/// - `&mut Vec<StaticCityBox>` - Static terrain/architecture box list.
/// - `&mut Vec<PropInstance>` - Static prop list.
/// - `&mut Vec<StreetLightNode>` - City point light list.
/// - `(&mut Vec<BuildingCollider>, &mut [Vec<usize>])` - Solid collider list and spatial grid.
fn add_coastal_overpass_and_skybridges(
    static_boxes: &mut Vec<StaticCityBox>,
    props: &mut Vec<PropInstance>,
    street_lights: &mut Vec<StreetLightNode>,
    col: (&mut Vec<BuildingCollider>, &mut [Vec<usize>]),
) {
    let (colliders, collider_grid): (&mut Vec<BuildingCollider>, &mut [Vec<usize>]) = col;
    let z0: f32 = OVERPASS_Z - OVERPASS_HALF_WIDTH;
    let z1: f32 = OVERPASS_Z + OVERPASS_HALF_WIDTH;
    static_boxes.push(StaticCityBox::new(
        MaterialId::AsphaltRoad,
        [OVERPASS_X_MIN, OVERPASS_DECK_Y - 0.65, z0],
        [OVERPASS_X_MAX, OVERPASS_DECK_Y, z1],
        8.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::SidewalkConcrete,
        [OVERPASS_X_MIN, OVERPASS_DECK_Y, z0 - 1.4],
        [OVERPASS_X_MAX, OVERPASS_DECK_Y + 1.15, z0],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::SidewalkConcrete,
        [OVERPASS_X_MIN, OVERPASS_DECK_Y, z1],
        [OVERPASS_X_MAX, OVERPASS_DECK_Y + 1.15, z1 + 1.4],
        4.0,
    ));
    push_collider(
        colliders,
        collider_grid,
        [OVERPASS_X_MIN, OVERPASS_DECK_Y, z0 - 1.4],
        [OVERPASS_X_MAX, OVERPASS_DECK_Y + 1.8, z0],
    );
    push_collider(
        colliders,
        collider_grid,
        [OVERPASS_X_MIN, OVERPASS_DECK_Y, z1],
        [OVERPASS_X_MAX, OVERPASS_DECK_Y + 1.8, z1 + 1.4],
    );
    let ramp_steps: usize = 10;
    let seg_len: f32 = OVERPASS_RAMP_LEN / ramp_steps as f32;
    for s in 0..ramp_steps {
        let t: f32 = (s as f32 + 0.5) / ramp_steps as f32;
        let wy: f32 = 0.02 + t * (OVERPASS_DECK_Y - 0.02);
        let wx0: f32 = OVERPASS_X_MIN - OVERPASS_RAMP_LEN + s as f32 * seg_len;
        let wx1: f32 = wx0 + seg_len + 0.4;
        static_boxes.push(StaticCityBox::new(
            MaterialId::AsphaltRoad,
            [wx0, wy - 0.65, z0],
            [wx1, wy, z1],
            6.0,
        ));
        let ey: f32 = 0.02 + (1.0 - t) * (OVERPASS_DECK_Y - 0.02);
        let ex0: f32 = OVERPASS_X_MAX + s as f32 * seg_len;
        let ex1: f32 = ex0 + seg_len + 0.4;
        static_boxes.push(StaticCityBox::new(
            MaterialId::AsphaltRoad,
            [ex0, ey - 0.65, z0],
            [ex1, ey, z1],
            6.0,
        ));
    }
    let mut pier_x: f32 = OVERPASS_X_MIN + 24.0;
    while pier_x <= OVERPASS_X_MAX - 16.0 {
        for &pz in &[z0 + 1.4, z1 - 1.4] {
            static_boxes.push(StaticCityBox::new(
                MaterialId::SidewalkConcrete,
                [pier_x - 1.3, 0.0, pz - 1.3],
                [pier_x + 1.3, OVERPASS_DECK_Y - 0.6, pz + 1.3],
                4.0,
            ));
            push_collider(
                colliders,
                collider_grid,
                [pier_x - 1.3, 0.0, pz - 1.3],
                [pier_x + 1.3, OVERPASS_DECK_Y - 0.6, pz + 1.3],
            );
        }
        props.push(PropInstance::new(
            MeshAssetId::StreetLamp,
            [pier_x, OVERPASS_DECK_Y + 0.1, z0 - 0.6],
            0.0,
            1.0,
        ));
        street_lights.push(StreetLightNode::new(
            [pier_x, OVERPASS_DECK_Y + 7.6, z0 - 0.6],
            [1.0, 0.84, 0.56],
            11.0,
            40.0,
            true,
        ));
        pier_x += 64.0;
    }
    for &arch_x in &[0.0_f32, 120.0_f32, 240.0_f32] {
        static_boxes.push(StaticCityBox::new(
            MaterialId::ChromeAlloy,
            [arch_x - 1.1, OVERPASS_DECK_Y, z0 - 1.4],
            [arch_x + 1.1, OVERPASS_DECK_Y + 10.5, z0 + 0.2],
            3.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::ChromeAlloy,
            [arch_x - 1.1, OVERPASS_DECK_Y, z1 - 0.2],
            [arch_x + 1.1, OVERPASS_DECK_Y + 10.5, z1 + 1.4],
            3.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::NeonCyan,
            [arch_x - 0.9, OVERPASS_DECK_Y + 9.6, z0 - 1.4],
            [arch_x + 0.9, OVERPASS_DECK_Y + 11.2, z1 + 1.4],
            3.0,
        ));
        street_lights.push(StreetLightNode::new(
            [arch_x, OVERPASS_DECK_Y + 9.4, OVERPASS_Z],
            [0.10, 0.90, 1.0],
            14.0,
            44.0,
            false,
        ));
    }
    for &(sx0, sx1, sz0, sz1, sy, neon_mat) in &[
        (
            -32.0_f32,
            32.0_f32,
            -148.0_f32,
            -140.0_f32,
            34.0_f32,
            MaterialId::NeonCyan,
        ),
        (-128.0, -64.0, -52.0, -44.0, 38.0, MaterialId::NeonPink),
        (-52.0, -44.0, -32.0, 32.0, 36.0, MaterialId::NeonCyan),
        (140.0, 148.0, -32.0, 32.0, 34.0, MaterialId::NeonGold),
    ] {
        static_boxes.push(StaticCityBox::new(
            MaterialId::GlassSkyscraper,
            [sx0, sy, sz0],
            [sx1, sy + 4.4, sz1],
            4.0,
        ));
        static_boxes.push(StaticCityBox::new(
            neon_mat,
            [sx0, sy - 0.55, sz0],
            [sx1, sy, sz1],
            4.0,
        ));
    }
}

/// Builds Vice Beach lifeguard towers, beach cabanas, and the Ocean Pier Lighthouse beacon.
///
/// # Arguments
///
/// - `&mut Vec<StaticCityBox>` - Static terrain/architecture box list.
/// - `&mut Vec<StreetLightNode>` - City point light list.
/// - `(&mut Vec<BuildingCollider>, &mut [Vec<usize>])` - Solid collider list and spatial grid.
fn add_beach_and_lighthouse_landmarks(
    static_boxes: &mut Vec<StaticCityBox>,
    street_lights: &mut Vec<StreetLightNode>,
    col: (&mut Vec<BuildingCollider>, &mut [Vec<usize>]),
) {
    let (colliders, collider_grid): (&mut Vec<BuildingCollider>, &mut [Vec<usize>]) = col;
    let tower_x: f32 = BEACH_START_X + 18.0;
    for &tz in &[-360.0_f32, -120.0_f32, 120.0_f32, 360.0_f32] {
        for &(ox, oz) in &[(-1.7_f32, -1.7_f32), (1.7, -1.7), (-1.7, 1.7), (1.7, 1.7)] {
            static_boxes.push(StaticCityBox::new(
                MaterialId::WoodDock,
                [tower_x + ox - 0.18, 0.0, tz + oz - 0.18],
                [tower_x + ox + 0.18, 3.0, tz + oz + 0.18],
                2.0,
            ));
        }
        static_boxes.push(StaticCityBox::new(
            MaterialId::ArtDecoStucco,
            [tower_x - 2.1, 3.0, tz - 2.1],
            [tower_x + 2.1, 5.4, tz + 2.1],
            3.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::CarPaintCyan,
            [tower_x - 2.6, 5.4, tz - 2.6],
            [tower_x + 2.6, 6.0, tz + 2.6],
            3.0,
        ));
        push_collider(
            colliders,
            collider_grid,
            [tower_x - 2.1, 0.0, tz - 2.1],
            [tower_x + 2.1, 6.0, tz + 2.1],
        );
    }
    let cabana_x: f32 = BEACH_START_X + 46.0;
    let cabana_mats: [MaterialId; 3] = [
        MaterialId::CarPaintCrimson,
        MaterialId::CarPaintCyan,
        MaterialId::CarPaintGold,
    ];
    for i in 0..10_usize {
        let cz: f32 = -420.0 + i as f32 * 92.0;
        if cz.abs() < 36.0 {
            continue;
        }
        static_boxes.push(StaticCityBox::new(
            MaterialId::WoodDock,
            [cabana_x - 0.14, 0.0, cz - 0.14],
            [cabana_x + 0.14, 2.7, cz + 0.14],
            2.0,
        ));
        static_boxes.push(StaticCityBox::new(
            cabana_mats[i % cabana_mats.len()],
            [cabana_x - 2.2, 2.6, cz - 2.2],
            [cabana_x + 2.2, 3.05, cz + 2.2],
            2.0,
        ));
    }
    let lx: f32 = OCEAN_START_X + 112.0;
    let lz: f32 = 240.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [lx - 5.0, 0.42, lz - 5.0],
        [lx + 5.0, 4.0, lz + 5.0],
        4.0,
    ));
    let bands: [(f32, f32, f32, MaterialId); 5] = [
        (4.0, 8.8, 3.8, MaterialId::ArtDecoStucco),
        (8.8, 13.6, 3.4, MaterialId::CarPaintCrimson),
        (13.6, 18.4, 3.0, MaterialId::ArtDecoStucco),
        (18.4, 23.0, 2.6, MaterialId::CarPaintCrimson),
        (23.0, 26.2, 2.3, MaterialId::ArtDecoStucco),
    ];
    for (y0, y1, half, mat) in bands {
        static_boxes.push(StaticCityBox::new(
            mat,
            [lx - half, y0, lz - half],
            [lx + half, y1, lz + half],
            4.0,
        ));
    }
    static_boxes.push(StaticCityBox::new(
        MaterialId::CarGlass,
        [lx - 2.1, 26.2, lz - 2.1],
        [lx + 2.1, 29.8, lz + 2.1],
        2.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::NeonGold,
        [lx - 1.3, 26.6, lz - 1.3],
        [lx + 1.3, 29.4, lz + 1.3],
        2.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::CarPaintCrimson,
        [lx - 2.5, 29.8, lz - 2.5],
        [lx + 2.5, 31.4, lz + 2.5],
        2.0,
    ));
    push_collider(
        colliders,
        collider_grid,
        [lx - 5.0, 0.0, lz - 5.0],
        [lx + 5.0, 31.4, lz + 5.0],
    );
    street_lights.push(StreetLightNode::new(
        [lx, 28.2, lz],
        [1.0, 0.86, 0.34],
        28.0,
        92.0,
        false,
    ));
}

/// Builds towering Harbor Docks gantry cranes and explosive hazard fuel barrel clusters.
///
/// # Arguments
///
/// - `&mut Vec<StaticCityBox>` - Static terrain/architecture box list.
/// - `&mut Vec<StreetProp>` - Dynamic knockable/explosive street props list.
/// - `&mut Vec<StreetLightNode>` - City point light list.
/// - `(&mut Vec<BuildingCollider>, &mut [Vec<usize>])` - Solid collider list and spatial grid.
fn add_harbor_gantry_and_barrels(
    static_boxes: &mut Vec<StaticCityBox>,
    street_props: &mut Vec<StreetProp>,
    street_lights: &mut Vec<StreetLightNode>,
    col: (&mut Vec<BuildingCollider>, &mut [Vec<usize>]),
) {
    let (colliders, collider_grid): (&mut Vec<BuildingCollider>, &mut [Vec<usize>]) = col;
    for &(gx, gz) in &[(336.0_f32, 576.0_f32), (432.0, 672.0), (528.0, 576.0)] {
        for &(ox, oz) in &[(-9.5_f32, -5.5_f32), (9.5, -5.5), (-9.5, 5.5), (9.5, 5.5)] {
            static_boxes.push(StaticCityBox::new(
                MaterialId::CarPaintCrimson,
                [gx + ox - 1.1, SIDEWALK_HEIGHT, gz + oz - 1.1],
                [gx + ox + 1.1, 28.0, gz + oz + 1.1],
                4.0,
            ));
            push_collider(
                colliders,
                collider_grid,
                [gx + ox - 1.1, 0.0, gz + oz - 1.1],
                [gx + ox + 1.1, 28.0, gz + oz + 1.1],
            );
        }
        static_boxes.push(StaticCityBox::new(
            MaterialId::CarPaintGold,
            [gx - 12.0, 24.5, gz - 6.8],
            [gx + 26.0, 27.2, gz + 6.8],
            5.0,
        ));
        static_boxes.push(StaticCityBox::new(
            MaterialId::CarGlass,
            [gx + 6.0, 21.0, gz - 2.6],
            [gx + 11.5, 24.5, gz + 2.6],
            3.0,
        ));
        street_lights.push(StreetLightNode::new(
            [gx + 24.0, 28.2, gz],
            [1.0, 0.72, 0.22],
            16.0,
            56.0,
            false,
        ));
    }
    let barrel_clusters: [[f32; 2]; 10] = [
        [324.0, 562.0],
        [420.0, 658.0],
        [516.0, 562.0],
        [468.0, 592.0],
        [360.0, 640.0],
        [-508.0, 540.0],
        [-1015.0, -172.0],
        [-1065.0, -210.0],
        [114.0, -110.0],
        [366.0, 118.0],
    ];
    for [bx_c, bz_c] in barrel_clusters {
        for &(ox, oz) in &[(0.0_f32, 0.0_f32), (1.15, 0.45), (-0.85, 1.05)] {
            street_props.push(make_street_prop(
                StreetPropKind::FuelBarrel,
                [bx_c + ox, SIDEWALK_HEIGHT + 0.54, bz_c + oz],
                ox * 0.6,
                [0.76, 1.08, 0.76],
                [0.92, 0.14, 0.10, 1.0],
            ));
        }
    }
}

/// Builds Neon Strip Art-Deco glowing portal archways and the monumental Vinewood Hills `VICE` sign.
///
/// # Arguments
///
/// - `&mut Vec<StaticCityBox>` - Static terrain/architecture box list.
/// - `&mut Vec<StreetLightNode>` - City point light list.
/// - `(&mut Vec<BuildingCollider>, &mut [Vec<usize>])` - Solid collider list and spatial grid.
fn add_neon_archways_and_vinewood_sign(
    static_boxes: &mut Vec<StaticCityBox>,
    street_lights: &mut Vec<StreetLightNode>,
    col: (&mut Vec<BuildingCollider>, &mut [Vec<usize>]),
) {
    let (colliders, collider_grid): (&mut Vec<BuildingCollider>, &mut [Vec<usize>]) = col;
    let strip_x: f32 = 384.0;
    for (idx, &az) in [-240.0_f32, -48.0_f32, 144.0_f32, 336.0_f32]
        .iter()
        .enumerate()
    {
        let neon_mat: MaterialId = if idx % 2 == 0 {
            MaterialId::NeonPink
        } else {
            MaterialId::NeonCyan
        };
        let light_col: [f32; 3] = if idx % 2 == 0 {
            [1.0, 0.16, 0.68]
        } else {
            [0.10, 0.94, 1.0]
        };
        for &side in &[-11.2_f32, 11.2_f32] {
            let px: f32 = strip_x + side;
            static_boxes.push(StaticCityBox::new(
                MaterialId::ArtDecoStucco,
                [px - 1.3, SIDEWALK_HEIGHT, az - 1.5],
                [px + 1.3, 10.6, az + 1.5],
                3.0,
            ));
            static_boxes.push(StaticCityBox::new(
                neon_mat,
                [px - 1.45, 2.0, az - 0.55],
                [px + 1.45, 9.8, az + 0.55],
                2.0,
            ));
            push_collider(
                colliders,
                collider_grid,
                [px - 1.4, 0.0, az - 1.5],
                [px + 1.4, 10.6, az + 1.5],
            );
        }
        static_boxes.push(StaticCityBox::new(
            MaterialId::ArtDecoStucco,
            [strip_x - 12.6, 9.6, az - 1.5],
            [strip_x + 12.6, 11.5, az + 1.5],
            4.0,
        ));
        static_boxes.push(StaticCityBox::new(
            neon_mat,
            [strip_x - 11.8, 9.3, az - 1.7],
            [strip_x + 11.8, 10.2, az + 1.7],
            4.0,
        ));
        street_lights.push(StreetLightNode::new(
            [strip_x, 9.0, az],
            light_col,
            20.0,
            50.0,
            false,
        ));
    }
    let sign_z: f32 = -1040.0;
    let base_y: f32 = 2.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::SidewalkConcrete,
        [-278.0, 0.0, sign_z - 5.0],
        [-106.0, base_y, sign_z + 5.0],
        6.0,
    ));
    let vx: f32 = -252.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [vx - 11.0, base_y + 11.0, sign_z - 1.8],
        [vx - 6.0, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [vx - 7.5, base_y + 4.0, sign_z - 1.8],
        [vx - 2.5, base_y + 13.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [vx - 3.5, base_y, sign_z - 1.8],
        [vx + 3.5, base_y + 6.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [vx + 2.5, base_y + 4.0, sign_z - 1.8],
        [vx + 7.5, base_y + 13.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [vx + 6.0, base_y + 11.0, sign_z - 1.8],
        [vx + 11.0, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    let ix: f32 = -212.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [ix - 3.2, base_y, sign_z - 1.8],
        [ix + 3.2, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    let cx_l: f32 = -172.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [cx_l - 9.5, base_y, sign_z - 1.8],
        [cx_l - 4.0, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [cx_l - 9.5, base_y + 17.2, sign_z - 1.8],
        [cx_l + 9.5, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [cx_l - 9.5, base_y, sign_z - 1.8],
        [cx_l + 9.5, base_y + 4.8, sign_z + 1.8],
        4.0,
    ));
    let ex: f32 = -132.0;
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [ex - 9.5, base_y, sign_z - 1.8],
        [ex - 4.0, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [ex - 9.5, base_y + 17.2, sign_z - 1.8],
        [ex + 9.5, base_y + 22.0, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [ex - 9.5, base_y + 8.8, sign_z - 1.8],
        [ex + 7.0, base_y + 13.2, sign_z + 1.8],
        4.0,
    ));
    static_boxes.push(StaticCityBox::new(
        MaterialId::MarblePlaza,
        [ex - 9.5, base_y, sign_z - 1.8],
        [ex + 9.5, base_y + 4.8, sign_z + 1.8],
        4.0,
    ));
    push_collider(
        colliders,
        collider_grid,
        [-278.0, 0.0, sign_z - 5.0],
        [-106.0, base_y + 22.0, sign_z + 5.0],
    );
    for &lx in &[vx, ix, cx_l, ex] {
        street_lights.push(StreetLightNode::new(
            [lx, base_y + 14.0, sign_z + 9.0],
            [1.0, 0.88, 0.56],
            22.0,
            64.0,
            false,
        ));
    }
}

/// Builds the 24 collectible open-world [`WorldPickup`] placements distributed across Vice Coast landmarks.
///
/// # Returns
///
/// - `Vec<WorldPickup>` - Initial active pickups ready for scene simulation.
fn build_initial_pickups() -> Vec<WorldPickup> {
    let entries: [([f32; 3], PickupKind); 24] = [
        ([64.0, 1.45, 44.0], PickupKind::Health),
        ([-86.0, 1.22, 12.0], PickupKind::Armor),
        ([18.0, 1.22, -88.0], PickupKind::Cash),
        ([108.0, 1.22, 84.0], PickupKind::Nitro),
        ([384.0, 1.22, -24.0], PickupKind::Nitro),
        ([396.0, 1.22, 144.0], PickupKind::Cash),
        ([472.0, 1.22, -96.0], PickupKind::Health),
        ([368.0, 1.22, -220.0], PickupKind::Armor),
        ([712.0, 1.38, 120.0], PickupKind::Health),
        ([712.0, 1.38, -120.0], PickupKind::Nitro),
        ([932.0, 1.44, 240.0], PickupKind::Cash),
        ([780.0, 1.44, -240.0], PickupKind::Armor),
        ([1156.0, 1.40, 0.0], PickupKind::Cash),
        ([1204.0, 1.40, -110.0], PickupKind::Health),
        ([480.0, 1.22, 576.0], PickupKind::Armor),
        ([350.0, 1.22, 590.0], PickupKind::Nitro),
        ([532.0, 1.22, 650.0], PickupKind::Cash),
        ([-384.0, 1.22, -460.0], PickupKind::Health),
        ([-340.0, 1.22, -288.0], PickupKind::Nitro),
        ([-192.0, 1.22, -960.0], PickupKind::Cash),
        ([-520.0, 1.25, 560.0], PickupKind::Armor),
        ([-660.0, 1.25, 720.0], PickupKind::Nitro),
        ([160.0, 7.22, -768.0], PickupKind::Health),
        ([-1020.0, 1.25, -180.0], PickupKind::Armor),
    ];
    let mut pickups: Vec<WorldPickup> = Vec::with_capacity(entries.len());
    for (pos, kind) in entries {
        pickups.push(WorldPickup::new(pos, kind, 0.0, true));
    }
    pickups
}

/// Partitions all buildings, instanced props, and city point lights into the `16 x 16` spatial chunk grid.
///
/// # Arguments
///
/// - `&[BuildingInstance]` - All instanced city buildings.
/// - `&[PropInstance]` - All instanced city props.
/// - `&[StreetLightNode]` - All static city point light emitters.
///
/// # Returns
///
/// - `Vec<CityChunk>` - Flattened `CITY_CHUNK_DIM * CITY_CHUNK_DIM` spatial render chunks.
fn build_city_chunks(
    buildings: &[BuildingInstance],
    props: &[PropInstance],
    lights: &[StreetLightNode],
) -> Vec<CityChunk> {
    let total: usize = CITY_CHUNK_DIM * CITY_CHUNK_DIM;
    let mut chunks: Vec<CityChunk> = Vec::with_capacity(total);
    for cz in 0..CITY_CHUNK_DIM {
        let z0: f32 = -CITY_HALF_EXTENT + cz as f32 * CITY_CHUNK_SIZE;
        let z1: f32 = z0 + CITY_CHUNK_SIZE;
        for cx in 0..CITY_CHUNK_DIM {
            let x0: f32 = -CITY_HALF_EXTENT + cx as f32 * CITY_CHUNK_SIZE;
            let x1: f32 = x0 + CITY_CHUNK_SIZE;
            chunks.push(CityChunk {
                bounds_min: [x0, -4.0, z0],
                bounds_max: [x1, 24.0, z1],
                building_indices: Vec::new(),
                prop_indices: Vec::new(),
                light_indices: Vec::new(),
            });
        }
    }
    for (idx, b) in buildings.iter().enumerate() {
        let p: [f32; 3] = b.get_pos();
        let s: [f32; 3] = b.get_scale();
        let cx: usize = world_to_chunk(p[0]);
        let cz: usize = world_to_chunk(p[2]);
        let c: &mut CityChunk = &mut chunks[cz * CITY_CHUNK_DIM + cx];
        c.building_indices.push(idx);
        let half_r: f32 = s[0].max(s[2]) * 0.6;
        c.bounds_min[0] = c.bounds_min[0].min(p[0] - half_r);
        c.bounds_min[2] = c.bounds_min[2].min(p[2] - half_r);
        c.bounds_max[0] = c.bounds_max[0].max(p[0] + half_r);
        c.bounds_max[1] = c.bounds_max[1].max(p[1] + s[1] * 1.05);
        c.bounds_max[2] = c.bounds_max[2].max(p[2] + half_r);
    }
    for (idx, p) in props.iter().enumerate() {
        let pos: [f32; 3] = p.get_pos();
        let cx: usize = world_to_chunk(pos[0]);
        let cz: usize = world_to_chunk(pos[2]);
        let c: &mut CityChunk = &mut chunks[cz * CITY_CHUNK_DIM + cx];
        c.prop_indices.push(idx);
        c.bounds_max[1] = c.bounds_max[1].max(pos[1] + 12.0 * p.get_scale());
    }
    for (idx, l) in lights.iter().enumerate() {
        let pos: [f32; 3] = l.get_pos();
        let cx: usize = world_to_chunk(pos[0]);
        let cz: usize = world_to_chunk(pos[2]);
        let c: &mut CityChunk = &mut chunks[cz * CITY_CHUNK_DIM + cx];
        c.light_indices.push(idx);
        c.bounds_max[1] = c.bounds_max[1].max(pos[1] + 2.0);
    }
    chunks
}

/// Builds the complete 3072m x 3072m Vice Coast open world with 10 districts, landmarks, spatial chunks, traffic signals, and pickups.
///
/// # Returns
///
/// - `CityWorld` - Generated city layout ready for rendering and physics.
pub(crate) fn build_city_world() -> CityWorld {
    let mut seed: u64 = 0x5649_4345_3072_u64;
    let mut static_boxes: Vec<StaticCityBox> = Vec::with_capacity(1024);
    let mut buildings: Vec<BuildingInstance> = Vec::with_capacity(440);
    let mut props: Vec<PropInstance> = Vec::with_capacity(1100);
    let mut initial_street_props: Vec<StreetProp> = Vec::with_capacity(280);
    let mut traffic_signals: Vec<TrafficSignalNode> = Vec::with_capacity(48);
    let mut colliders: Vec<BuildingCollider> = Vec::with_capacity(680);
    let mut collider_grid: Vec<Vec<usize>> =
        vec![Vec::new(); COLLIDER_GRID_DIM * COLLIDER_GRID_DIM];
    let mut road_lanes: Vec<RoadLane> = Vec::with_capacity(80);
    let mut street_lights: Vec<StreetLightNode> = Vec::with_capacity(300);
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
    for pier_z in PIER_Z_COORDS {
        static_boxes.push(StaticCityBox::new(
            MaterialId::WoodDock,
            [BEACH_START_X + 6.0, 0.12, pier_z - 7.0],
            [OCEAN_START_X + 120.0, 0.42, pier_z + 7.0],
            4.0,
        ));
        for bx_i in 0..4_usize {
            let bollard_x: f32 = BEACH_START_X + 26.0 + bx_i as f32 * 38.0;
            initial_street_props.push(make_street_prop(
                StreetPropKind::Bollard,
                [bollard_x, 0.72, pier_z - 6.1],
                0.0,
                [0.34, 0.62, 0.34],
                [0.22, 0.24, 0.28, 1.0],
            ));
            initial_street_props.push(make_street_prop(
                StreetPropKind::Bollard,
                [bollard_x, 0.72, pier_z + 6.1],
                0.0,
                [0.34, 0.62, 0.34],
                [0.22, 0.24, 0.28, 1.0],
            ));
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
            let grid_ix: i32 = (rx / BLOCK_PITCH).round() as i32;
            let grid_iz: i32 = (rz / BLOCK_PITCH).round() as i32;
            if (grid_ix + grid_iz).rem_euclid(2) == 0 {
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
            let in_signal_core: bool =
                (-192.0..=480.0).contains(&rx) && (-288.0..=288.0).contains(&rz);
            if in_signal_core && (grid_ix + grid_iz).rem_euclid(2) == 0 {
                let sig_pos: [f32; 3] = [
                    rx - ROAD_HALF_WIDTH - 1.2,
                    SIDEWALK_HEIGHT,
                    rz - ROAD_HALF_WIDTH - 1.2,
                ];
                props.push(PropInstance::new(
                    MeshAssetId::TrafficLight,
                    sig_pos,
                    0.0,
                    1.0,
                ));
                traffic_signals.push(TrafficSignalNode::new(sig_pos, 0.0, false));
                let opp_pos: [f32; 3] = [
                    rx + ROAD_HALF_WIDTH + 1.2,
                    SIDEWALK_HEIGHT,
                    rz + ROAD_HALF_WIDTH + 1.2,
                ];
                props.push(PropInstance::new(
                    MeshAssetId::TrafficLight,
                    opp_pos,
                    PI,
                    1.0,
                ));
                traffic_signals.push(TrafficSignalNode::new(opp_pos, PI, true));
            }
            if (grid_ix.abs() + grid_iz.abs()) % 3 == 0 {
                initial_street_props.push(make_street_prop(
                    StreetPropKind::Hydrant,
                    [
                        rx - ROAD_HALF_WIDTH - 1.5,
                        SIDEWALK_HEIGHT + 0.45,
                        rz + ROAD_HALF_WIDTH + 3.0,
                    ],
                    0.0,
                    [0.38, 0.90, 0.38],
                    [0.92, 0.16, 0.12, 1.0],
                ));
                initial_street_props.push(make_street_prop(
                    StreetPropKind::TrafficCone,
                    [
                        rx + ROAD_HALF_WIDTH + 1.5,
                        SIDEWALK_HEIGHT + 0.32,
                        rz - ROAD_HALF_WIDTH - 4.0,
                    ],
                    0.4,
                    [0.46, 0.64, 0.46],
                    [1.0, 0.48, 0.05, 1.0],
                ));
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
                add_downtown_fountain_plaza(
                    cx,
                    cz,
                    &mut static_boxes,
                    &mut props,
                    &mut initial_street_props,
                    &mut street_lights,
                    (&mut colliders, &mut collider_grid),
                );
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
    add_coastal_overpass_and_skybridges(
        &mut static_boxes,
        &mut props,
        &mut street_lights,
        (&mut colliders, &mut collider_grid),
    );
    add_beach_and_lighthouse_landmarks(
        &mut static_boxes,
        &mut street_lights,
        (&mut colliders, &mut collider_grid),
    );
    add_harbor_gantry_and_barrels(
        &mut static_boxes,
        &mut initial_street_props,
        &mut street_lights,
        (&mut colliders, &mut collider_grid),
    );
    add_neon_archways_and_vinewood_sign(
        &mut static_boxes,
        &mut street_lights,
        (&mut colliders, &mut collider_grid),
    );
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
        StuntRampZone::new(
            [120.0, OVERPASS_DECK_Y, OVERPASS_Z],
            FRAC_PI_2,
            RAMP_NAME_HIGHWAY,
        ),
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
    let initial_pickups: Vec<WorldPickup> = build_initial_pickups();
    let chunks: Vec<CityChunk> = build_city_chunks(&buildings, &props, &street_lights);
    CityWorld {
        static_boxes,
        buildings,
        props,
        initial_street_props,
        initial_pickups,
        traffic_signals,
        chunks,
        colliders,
        collider_grid,
        road_lanes,
        services,
        stunt_ramps,
        street_lights,
        road_coords,
    }
}
