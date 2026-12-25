use super::*;

/// Inherent implementation of [`District`].
impl District {
    /// Returns the human-readable display name for this Vice Coast district.
    ///
    /// # Returns
    ///
    /// - `&'static str` - District display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Downtown => DISTRICT_DOWNTOWN,
            Self::ViceBeach => DISTRICT_VICE_BEACH,
            Self::NeonStrip => DISTRICT_NEON_STRIP,
            Self::HarborDocks => DISTRICT_HARBOR_DOCKS,
            Self::PalmHills => DISTRICT_PALM_HILLS,
            Self::SunsetAirport => DISTRICT_SUNSET_AIRPORT,
            Self::CoastalHighway => DISTRICT_COASTAL_HIGHWAY,
            Self::MilitaryBase => DISTRICT_MILITARY_BASE,
            Self::StarfishIsland => DISTRICT_STARFISH_ISLAND,
            Self::VinewoodHills => DISTRICT_VINEWOOD_HILLS,
        }
    }

    /// Returns a safe street-level spawn point inside this district for lobby start or fast travel.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Spawn coordinates `[x, y, z]`.
    pub fn spawn_point(self) -> [f32; 3] {
        match self {
            Self::Downtown => [0.0, 0.25, 22.0],
            Self::NeonStrip => [480.0, 0.25, 0.0],
            Self::ViceBeach => [696.0, 0.25, 96.0],
            Self::StarfishIsland => [1140.0, 0.65, 0.0],
            Self::HarborDocks => [480.0, 0.25, 576.0],
            Self::PalmHills => [-384.0, 0.25, -480.0],
            Self::VinewoodHills => [-192.0, 0.25, -960.0],
            Self::SunsetAirport => [-640.0, 0.25, 640.0],
            Self::CoastalHighway => [192.0, 6.45, -768.0],
            Self::MilitaryBase => [-1040.0, 0.25, -192.0],
        }
    }
}

/// Inherent implementation of [`CityWorld`].
impl CityWorld {
    /// Generates the complete 3072m x 3072m Vice Coast metropolis with 10 districts, landmarks, spatial chunks, and pickups.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated [`CityWorld`] ready for GPU baking and simulation.
    pub fn generate() -> Self {
        build_city_world()
    }

    /// Evaluates whether intersection traffic signals are currently green for travel along the requested axis.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation time in seconds.
    /// - `bool` - `true` for East-West (`X`) avenues, `false` for North-South (`Z`) avenues.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` during the 7-second green phase for that axis (`false` during red or 1-second yellow).
    pub fn is_green_for_axis(sim_time: f32, axis_x: bool) -> bool {
        let phase: f32 = sim_time.rem_euclid(TRAFFIC_SIGNAL_CYCLE_SECS);
        if axis_x {
            (8.0..8.0 + TRAFFIC_SIGNAL_GREEN_SECS).contains(&phase)
        } else {
            phase < TRAFFIC_SIGNAL_GREEN_SECS
        }
    }

    /// Returns the clamped `(x0, x1, z0, z1)` spatial chunk coordinate bounds overlapping the circle `(cx, cz, radius)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Query center X coordinate.
    /// - `f32` - Query center Z coordinate.
    /// - `f32` - Query cull radius in meters.
    ///
    /// # Returns
    ///
    /// - `(usize, usize, usize, usize)` - Inclusive clamped chunk bounds `(x0, x1, z0, z1)`.
    pub fn query_chunks_in_radius(
        &self,
        cx: f32,
        cz: f32,
        radius: f32,
    ) -> (usize, usize, usize, usize) {
        let r: f32 = radius.max(0.0);
        let x0: usize = world_to_chunk(cx - r);
        let x1: usize = world_to_chunk(cx + r);
        let z0: usize = world_to_chunk(cz - r);
        let z1: usize = world_to_chunk(cz + r);
        (x0, x1, z0, z1)
    }

    /// Fetches a spatial render chunk by grid coordinates `(cx, cz)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Chunk X coordinate (`0..CITY_CHUNK_DIM`).
    /// - `usize` - Chunk Z coordinate (`0..CITY_CHUNK_DIM`).
    ///
    /// # Returns
    ///
    /// - `Option<&CityChunk>` - Borrowed chunk cell if coordinates are in range.
    pub fn chunk_at(&self, cx: usize, cz: usize) -> Option<&CityChunk> {
        if cx >= CITY_CHUNK_DIM || cz >= CITY_CHUNK_DIM {
            return None;
        }
        self.get_chunks().get(cz * CITY_CHUNK_DIM + cx)
    }

    /// Computes a lightweight street-grid-aligned GPS route polyline from `from_xz` to `to_xz`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 2]` - Starting world `[x, z]` coordinate.
    /// - `[f32; 2]` - Destination world `[x, z]` coordinate.
    ///
    /// # Returns
    ///
    /// - `Vec<[f32; 2]>` - Clean 2-to-6 point street-aligned polyline for minimap GPS rendering.
    pub fn compute_gps_route(&self, from_xz: [f32; 2], to_xz: [f32; 2]) -> Vec<[f32; 2]> {
        build_gps_route(self, from_xz, to_xz)
    }

    /// Determines which Vice Coast district contains world coordinates `(x, z)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `District` - District classification.
    pub fn district_at(&self, x: f32, z: f32) -> District {
        detect_district(x, z)
    }

    /// Computes the walkable/drivable ground surface height at `(x, z)`, including stunt ramps, overpass, piers, bridges, and beach slope.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Ground surface Y coordinate in meters.
    pub fn ground_height_at(&self, x: f32, z: f32) -> f32 {
        compute_ground_height(self, x, z)
    }

    /// Returns whether `(x, z)` lies in the navigable Atlantic ocean water zone (excluding Starfish Island, piers, and causeway bridge).
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate.
    /// - `f32` - World Z coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when in open ocean water.
    pub fn is_water(&self, x: f32, z: f32) -> bool {
        if (710.0..=1340.0).contains(&x) && z.abs() <= 16.0 {
            return false;
        }
        if (980.0..=1380.0).contains(&x) && z.abs() <= 260.0 {
            return false;
        }
        if (BEACH_START_X + 6.0..=OCEAN_START_X + 120.0).contains(&x) {
            for pier_z in PIER_Z_COORDS {
                if (z - pier_z).abs() <= 7.0 {
                    return false;
                }
            }
        }
        x >= OCEAN_START_X - 4.0
    }

    /// Resolves horizontal circle-vs-building collisions in O(1) via the spatial grid.
    ///
    /// # Arguments
    ///
    /// - `f32` - Entity X coordinate.
    /// - `f32` - Entity Z coordinate.
    /// - `f32` - Collision radius in meters.
    /// - `f32` - Entity vertical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `([f32; 2], bool)` - Corrected `[x, z]` position and whether a collision occurred.
    pub fn resolve_circle_collision(
        &self,
        x: f32,
        z: f32,
        radius: f32,
        y: f32,
    ) -> ([f32; 2], bool) {
        let mut px: f32 = x.clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let mut pz: f32 = z.clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let mut hit: bool = false;
        let cx0: usize = world_to_cell(px - radius - 2.0);
        let cx1: usize = world_to_cell(px + radius + 2.0);
        let cz0: usize = world_to_cell(pz - radius - 2.0);
        let cz1: usize = world_to_cell(pz + radius + 2.0);
        let colliders: &[BuildingCollider] = self.get_colliders().as_slice();
        let grid: &[Vec<usize>] = self.get_collider_grid().as_slice();
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                let cell_idx: usize = cz * COLLIDER_GRID_DIM + cx;
                if let Some(indices) = grid.get(cell_idx) {
                    for &ci in indices {
                        let c: BuildingCollider = colliders[ci];
                        if y > c.get_max()[1] + 0.2 || y + 1.8 < c.get_min()[1] {
                            continue;
                        }
                        let (nx, nz, collided): (f32, f32, bool) =
                            resolve_aabb_circle(px, pz, radius, c.get_min(), c.get_max());
                        if collided {
                            px = nx;
                            pz = nz;
                            hit = true;
                        }
                    }
                }
            }
        }
        ([px, pz], hit)
    }

    /// Resolves horizontal rotated OBB-vs-building collisions in O(1) via the spatial grid.
    ///
    /// # Arguments
    ///
    /// - `f32` - Entity center X coordinate.
    /// - `f32` - Entity center Z coordinate.
    /// - `f32` - Entity heading yaw in radians.
    /// - `(f32, f32)` - OBB half-extents `(half_width_x, half_length_z)`.
    /// - `f32` - Entity vertical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `([f32; 2], bool)` - Corrected `[x, z]` position and whether a collision occurred.
    pub fn resolve_obb_collision(
        &self,
        x: f32,
        z: f32,
        yaw: f32,
        half_ext: (f32, f32),
        y: f32,
    ) -> ([f32; 2], bool) {
        let (hx, hz): (f32, f32) = half_ext;
        let bound_r: f32 = (hx * hx + hz * hz).sqrt();
        let mut px: f32 = x.clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let mut pz: f32 = z.clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let mut hit: bool = false;
        let cx0: usize = world_to_cell(px - bound_r - 2.0);
        let cx1: usize = world_to_cell(px + bound_r + 2.0);
        let cz0: usize = world_to_cell(pz - bound_r - 2.0);
        let cz1: usize = world_to_cell(pz + bound_r + 2.0);
        let colliders: &[BuildingCollider] = self.get_colliders().as_slice();
        let grid: &[Vec<usize>] = self.get_collider_grid().as_slice();
        for _ in 0..2_usize {
            for cz in cz0..=cz1 {
                for cx in cx0..=cx1 {
                    let cell_idx: usize = cz * COLLIDER_GRID_DIM + cx;
                    if let Some(indices) = grid.get(cell_idx) {
                        for &ci in indices {
                            let c: BuildingCollider = colliders[ci];
                            if y > c.get_max()[1] + 0.2 || y + 2.2 < c.get_min()[1] {
                                continue;
                            }
                            let (nx, nz, collided): (f32, f32, bool) =
                                resolve_aabb_obb(px, pz, yaw, hx, hz, c.get_min(), c.get_max());
                            if collided {
                                px = nx;
                                pz = nz;
                                hit = true;
                            }
                        }
                    }
                }
            }
        }
        ([px, pz], hit)
    }

    /// Casts a ray against solid building colliders and returns the nearest hit distance.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Ray origin.
    /// - `[f32; 3]` - Unit ray direction.
    /// - `f32` - Maximum raycast distance in meters.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Distance to the closest building intersection if any.
    pub fn raycast_building(&self, origin: [f32; 3], dir: [f32; 3], max_dist: f32) -> Option<f32> {
        let mut best: f32 = max_dist;
        let mut found: bool = false;
        let end_x: f32 = origin[0] + dir[0] * max_dist;
        let end_z: f32 = origin[2] + dir[2] * max_dist;
        let cx0: usize = world_to_cell(origin[0].min(end_x) - 4.0);
        let cx1: usize = world_to_cell(origin[0].max(end_x) + 4.0);
        let cz0: usize = world_to_cell(origin[2].min(end_z) - 4.0);
        let cz1: usize = world_to_cell(origin[2].max(end_z) + 4.0);
        let colliders: &[BuildingCollider] = self.get_colliders().as_slice();
        let grid: &[Vec<usize>] = self.get_collider_grid().as_slice();
        for cz in cz0..=cz1 {
            for cx in cx0..=cx1 {
                let cell_idx: usize = cz * COLLIDER_GRID_DIM + cx;
                if let Some(indices) = grid.get(cell_idx) {
                    for &ci in indices {
                        let c: BuildingCollider = colliders[ci];
                        if let Some(t) = ray_vs_aabb(origin, dir, c.get_min(), c.get_max(), best) {
                            best = t;
                            found = true;
                        }
                    }
                }
            }
        }
        if found { Some(best) } else { None }
    }

    /// Finds the nearest interactive city service zone to `pos`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Query world position.
    ///
    /// # Returns
    ///
    /// - `Option<(ServiceZone, f32)>` - Closest service zone and horizontal distance in meters.
    pub fn nearest_service(&self, pos: [f32; 3]) -> Option<(ServiceZone, f32)> {
        let mut best: Option<(ServiceZone, f32)> = None;
        for svc in self.get_services() {
            let sp: [f32; 3] = svc.get_pos();
            let dx: f32 = pos[0] - sp[0];
            let dz: f32 = pos[2] - sp[2];
            let d: f32 = (dx * dx + dz * dz).sqrt();
            let replace: bool = match best {
                Some((_, bd)) => d < bd,
                None => true,
            };
            if replace {
                best = Some((*svc, d));
            }
        }
        best
    }
}
