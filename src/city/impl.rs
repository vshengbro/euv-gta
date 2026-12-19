use super::*;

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
            Self::CoastalHighway => [192.0, 0.25, -768.0],
            Self::MilitaryBase => [-1040.0, 0.25, -192.0],
        }
    }
}

impl CityWorld {
    /// Generates the complete 3072m x 3072m Vice Coast metropolis with 10 districts, sculpted skyscrapers, and spatial index.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated [`CityWorld`] ready for GPU baking and simulation.
    pub fn generate() -> Self {
        build_city_world()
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

    /// Computes the walkable/drivable ground surface height at `(x, z)`, including stunt ramps, bridges, and beach slope.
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

    /// Returns whether `(x, z)` lies in the navigable Atlantic ocean water zone (excluding Starfish Island and causeway bridge).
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
