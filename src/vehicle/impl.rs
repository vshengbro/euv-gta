use super::*;

impl VehicleKind {
    /// Returns the human-readable model name of this vehicle kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display name string.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lambo => VEHICLE_NAME_LAMBO,
            Self::Mustang => VEHICLE_NAME_MUSTANG,
            Self::Police => VEHICLE_NAME_POLICE,
            Self::Sedan => VEHICLE_NAME_SEDAN,
            Self::Coupe => VEHICLE_NAME_COUPE,
            Self::Suv => VEHICLE_NAME_SUV,
            Self::Helicopter => VEHICLE_NAME_HELI,
            Self::Speedboat => VEHICLE_NAME_BOAT,
        }
    }

    /// Maps this vehicle kind to its GPU mesh prototype identifier.
    ///
    /// # Returns
    ///
    /// - `MeshAssetId` - Resident mesh prototype.
    pub fn prototype(self) -> MeshAssetId {
        match self {
            Self::Lambo => MeshAssetId::LamboSupercar,
            Self::Mustang => MeshAssetId::MustangMuscle,
            Self::Police => MeshAssetId::PoliceCruiser,
            Self::Sedan => MeshAssetId::NpcSedan,
            Self::Coupe => MeshAssetId::NpcCoupe,
            Self::Suv => MeshAssetId::NpcSuv,
            Self::Helicopter => MeshAssetId::Helicopter,
            Self::Speedboat => MeshAssetId::Speedboat,
        }
    }

    /// Returns whether this vehicle renders four independently animated 3D alloy wheels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for wheeled road vehicles.
    pub fn has_wheels(self) -> bool {
        !matches!(self, Self::Helicopter | Self::Speedboat)
    }

    /// Returns the four wheel hub local coordinates `[FL, FR, RL, RR]` in `+Z`-forward vehicle space.
    ///
    /// # Returns
    ///
    /// - `[[f32; 3]; 4]` - Local wheel hub positions `(x, y, z)`.
    pub fn wheel_hubs(self) -> [[f32; 3]; 4] {
        match self {
            Self::Lambo => [
                [0.87, 0.35, 1.39],
                [-0.87, 0.35, 1.39],
                [0.88, 0.35, -1.39],
                [-0.88, 0.35, -1.39],
            ],
            Self::Mustang => [
                [0.82, 0.355, 1.36],
                [-0.82, 0.355, 1.36],
                [0.835, 0.355, -1.36],
                [-0.835, 0.355, -1.36],
            ],
            Self::Coupe => [
                [0.815, 0.345, 1.32],
                [-0.815, 0.345, 1.32],
                [0.815, 0.345, -1.32],
                [-0.815, 0.345, -1.32],
            ],
            Self::Suv => [
                [0.84, 0.39, 1.43],
                [-0.84, 0.39, 1.43],
                [0.84, 0.39, -1.43],
                [-0.84, 0.39, -1.43],
            ],
            _ => [
                [0.80, 0.34, 1.38],
                [-0.80, 0.34, 1.38],
                [0.80, 0.34, -1.38],
                [-0.80, 0.34, -1.38],
            ],
        }
    }

    /// Returns the wheel tire radius in meters for rolling spin and scale calculation.
    ///
    /// # Returns
    ///
    /// - `f32` - Tire outer radius in meters.
    pub fn wheel_radius(self) -> f32 {
        match self {
            Self::Lambo => 0.35,
            Self::Mustang => 0.355,
            Self::Coupe => 0.345,
            Self::Suv => 0.39,
            _ => 0.34,
        }
    }

    /// Returns maximum forward speed in meters per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Top speed in m/s.
    pub fn top_speed(self) -> f32 {
        match self {
            Self::Lambo => 68.0,
            Self::Mustang => 58.0,
            Self::Police => 55.0,
            Self::Coupe => 48.0,
            Self::Sedan => 40.0,
            Self::Suv => 38.0,
            Self::Helicopter => 52.0,
            Self::Speedboat => 44.0,
        }
    }

    /// Returns forward engine acceleration in meters per second squared.
    ///
    /// # Returns
    ///
    /// - `f32` - Engine acceleration in m/s^2.
    pub fn accel(self) -> f32 {
        match self {
            Self::Lambo => 28.0,
            Self::Mustang => 24.0,
            Self::Police => 22.0,
            Self::Coupe => 20.0,
            Self::Sedan => 16.0,
            Self::Suv => 15.0,
            Self::Helicopter => 20.0,
            Self::Speedboat => 17.0,
        }
    }

    /// Returns maximum structural durability hit points.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum health.
    pub fn max_health(self) -> f32 {
        match self {
            Self::Suv | Self::Police => 280.0,
            Self::Helicopter => 320.0,
            Self::Speedboat => 240.0,
            _ => 220.0,
        }
    }

    /// Returns horizontal collision radius in meters.
    ///
    /// # Returns
    ///
    /// - `f32` - Bounding circle radius.
    pub fn radius(self) -> f32 {
        match self {
            Self::Helicopter => 2.9,
            Self::Speedboat => 2.5,
            Self::Suv => 2.25,
            _ => 2.05,
        }
    }

    /// Returns oriented bounding box half-extents `(half_width_x, half_length_z)` in meters.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Local OBB half-width and half-length matching Blender `.glb` dimensions.
    pub fn half_extents(self) -> (f32, f32) {
        match self {
            Self::Lambo => (1.17, 2.56),
            Self::Mustang => (0.91, 2.24),
            Self::Police => (0.98, 2.36),
            Self::Sedan => (0.98, 2.26),
            Self::Coupe => (0.98, 2.26),
            Self::Suv => (0.94, 2.33),
            Self::Helicopter => (1.25, 4.95),
            Self::Speedboat => (1.14, 3.57),
        }
    }
}

impl Vehicle {
    /// Creates a new intact vehicle instance at `(pos, yaw)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Unique vehicle identifier.
    /// - `VehicleKind` - Vehicle model archetype.
    /// - `VehicleRole` - Behavioral ownership role.
    /// - `[f32; 3]` - Spawn world position.
    /// - `f32` - Spawn heading yaw in radians.
    /// - `usize` - Assigned road lane index for traffic AI.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`Vehicle`].
    pub fn create(
        id: u32,
        kind: VehicleKind,
        role: VehicleRole,
        pos: [f32; 3],
        yaw: f32,
        lane_index: usize,
    ) -> Self {
        let mh: f32 = kind.max_health();
        Self {
            id,
            kind,
            role,
            pos,
            vel: [0.0, 0.0, 0.0],
            yaw,
            pitch: 0.0,
            roll: 0.0,
            speed: 0.0,
            wheel_spin: 0.0,
            wheel_steer: 0.0,
            suspension_offset: 0.0,
            braking: false,
            reversing: false,
            on_fire: false,
            health: mh,
            max_health: mh,
            nitro: MAX_NITRO,
            drifting: false,
            siren_on: kind == VehicleKind::Police && role == VehicleRole::PolicePursuit,
            siren_phase: 0.0,
            rotor_angle: 0.0,
            lane_index,
            destroyed: false,
            air_time: 0.0,
            launch_pos: pos,
        }
    }

    /// Returns current vehicle speed converted to kilometers per hour for the HUD speedometer.
    ///
    /// # Returns
    ///
    /// - `f32` - Speed in km/h.
    pub fn speed_kmh(&self) -> f32 {
        let v: [f32; 3] = self.get_vel();
        (v[0] * v[0] + v[2] * v[2]).sqrt() * 3.6
    }

    /// Returns the estimated automatic transmission gear label (`R`, `N`, `1`..`6`) for HUD display.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Gear indicator string.
    pub fn gear_label(&self) -> &'static str {
        if self.get_reversing() {
            return "R";
        }
        let kmh: f32 = self.speed_kmh();
        if kmh < 2.0 {
            "N"
        } else if kmh < 35.0 {
            "1"
        } else if kmh < 72.0 {
            "2"
        } else if kmh < 115.0 {
            "3"
        } else if kmh < 162.0 {
            "4"
        } else if kmh < 210.0 {
            "5"
        } else {
            "6"
        }
    }
}

impl VehicleSystem {
    /// Populates Vice Coast with hero supercars, helicopters, speedboats, NPC traffic, and police patrols.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - Generated city layout and road lanes.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated [`VehicleSystem`].
    pub fn spawn_initial_fleet(city: &CityWorld) -> Self {
        build_initial_fleet(city)
    }

    /// Spawns a new vehicle at `(pos, yaw)` and returns its vector index.
    ///
    /// # Arguments
    ///
    /// - `VehicleKind` - Vehicle archetype.
    /// - `VehicleRole` - Behavioral role.
    /// - `[f32; 3]` - Spawn world position.
    /// - `f32` - Heading yaw in radians.
    ///
    /// # Returns
    ///
    /// - `usize` - Index inside `vehicles`.
    pub fn spawn_vehicle(
        &mut self,
        kind: VehicleKind,
        role: VehicleRole,
        pos: [f32; 3],
        yaw: f32,
    ) -> usize {
        let id: u32 = self.get_next_id();
        self.set_next_id(id + 1);
        let idx: usize = self.get_vehicles().len();
        self.get_mut_vehicles()
            .push(Vehicle::create(id, kind, role, pos, yaw, idx % 32));
        idx
    }

    /// Advances physics, wheel animation, traffic AI, police pursuit, aerial chase, and vehicle-vs-vehicle collisions.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&CityWorld` - City collision and ground height source.
    /// - `Option<usize>` - Index of the player's currently occupied vehicle, if any.
    /// - `DriveInput` - Player control input for the occupied vehicle.
    /// - `[f32; 3]` - Current player world position for police pursuit targeting.
    /// - `u8` - Current Wanted star level (`0..=5`).
    ///
    /// # Returns
    ///
    /// - `VehicleStepEvents` - Aggregated gameplay events for this frame.
    pub fn step_all(
        &mut self,
        dt: f32,
        city: &CityWorld,
        active_idx: Option<usize>,
        input: DriveInput,
        player_pos: [f32; 3],
        wanted_stars: u8,
    ) -> VehicleStepEvents {
        let mut events: VehicleStepEvents = VehicleStepEvents::default();
        let count: usize = self.get_vehicles().len();
        for i in 0..count {
            let is_player: bool = active_idx == Some(i);
            let veh: &mut Vehicle = &mut self.get_mut_vehicles()[i];
            let ev: VehicleStepEvents =
                step_vehicle_physics(veh, dt, city, is_player, input, player_pos, wanted_stars);
            if ev.get_crashed() {
                events.set_crashed(true);
            }
            if ev.get_exploded() {
                events.set_exploded(true);
            }
            if ev.get_stunt_completed() {
                events.set_stunt_completed(true);
                events.set_stunt_air_time(ev.get_stunt_air_time());
                events.set_stunt_distance(ev.get_stunt_distance());
            }
            if ev.get_nitro_active() {
                events.set_nitro_active(true);
            }
            if ev.get_drifting_active() {
                events.set_drifting_active(true);
            }
            if ev.get_collision_impact() > events.get_collision_impact() {
                events.set_collision_impact(ev.get_collision_impact());
            }
        }
        resolve_vehicle_pair_collisions(self.get_mut_vehicles(), active_idx, &mut events);
        events
    }

    /// Finds the nearest intact vehicle within `max_dist` meters of `pos`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Query position.
    /// - `f32` - Maximum search radius in meters.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Index of the closest enterable vehicle.
    pub fn nearest_enterable(&self, pos: [f32; 3], max_dist: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, v) in self.get_vehicles().iter().enumerate() {
            if v.get_destroyed() {
                continue;
            }
            let vp: [f32; 3] = v.get_pos();
            let dx: f32 = vp[0] - pos[0];
            let dy: f32 = vp[1] - pos[1];
            let dz: f32 = vp[2] - pos[2];
            let d: f32 = (dx * dx + dy * dy + dz * dz).sqrt();
            if d <= max_dist {
                let better: bool = match best {
                    Some((_, bd)) => d < bd,
                    None => true,
                };
                if better {
                    best = Some((i, d));
                }
            }
        }
        best.map(|(idx, _): (usize, f32)| idx)
    }

    /// Fully repairs a vehicle's health, extinguishes engine fire, and refills its nitrous tank.
    ///
    /// # Arguments
    ///
    /// - `usize` - Vehicle index.
    pub fn repair_vehicle(&mut self, idx: usize) {
        if let Some(v) = self.get_mut_vehicles().get_mut(idx) {
            let mh: f32 = v.get_max_health();
            v.set_health(mh);
            v.set_nitro(MAX_NITRO);
            v.set_on_fire(false);
            v.set_destroyed(false);
        }
    }

    /// Applies structural damage to a vehicle and returns `true` if it newly exploded.
    ///
    /// # Arguments
    ///
    /// - `usize` - Vehicle index.
    /// - `f32` - Damage amount.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the vehicle transitioned to destroyed on this hit.
    pub fn apply_damage(&mut self, idx: usize, amount: f32) -> bool {
        if let Some(v) = self.get_mut_vehicles().get_mut(idx) {
            if v.get_destroyed() {
                return false;
            }
            let next: f32 = (v.get_health() - amount).max(0.0);
            v.set_health(next);
            if next < v.get_max_health() * 0.25 {
                v.set_on_fire(true);
            }
            if next <= 0.0 {
                v.set_destroyed(true);
                v.set_on_fire(false);
                v.set_vel([0.0, 6.5, 0.0]);
                v.set_speed(0.0);
                return true;
            }
        }
        false
    }

    /// Counts how many active non-destroyed police pursuit ground cruisers are currently spawned.
    ///
    /// # Returns
    ///
    /// - `usize` - Active police pursuit cruiser count.
    pub fn active_police_count(&self) -> usize {
        self.get_vehicles()
            .iter()
            .filter(|v: &&Vehicle| {
                !v.get_destroyed()
                    && v.get_role() == VehicleRole::PolicePursuit
                    && matches!(v.get_kind(), VehicleKind::Police | VehicleKind::Suv)
            })
            .count()
    }

    /// Counts how many active police pursuit helicopters are currently airborne.
    ///
    /// # Returns
    ///
    /// - `usize` - Active police helicopter count.
    pub fn active_police_heli_count(&self) -> usize {
        self.get_vehicles()
            .iter()
            .filter(|v: &&Vehicle| {
                !v.get_destroyed()
                    && v.get_role() == VehicleRole::PolicePursuit
                    && v.get_kind() == VehicleKind::Helicopter
            })
            .count()
    }

    /// Resolves an on-foot character circle `(px, pz, radius)` against every vehicle's oriented bounding box.
    ///
    /// # Arguments
    ///
    /// - `f32` - Character world X coordinate.
    /// - `f32` - Character world Z coordinate.
    /// - `f32` - Character horizontal body radius in meters.
    /// - `f32` - Character foot Y elevation in meters.
    ///
    /// # Returns
    ///
    /// - `([f32; 2], bool)` - Pushed-out `(x, z)` coordinates and whether any vehicle OBB was hit.
    pub fn resolve_foot_collision(
        &self,
        px: f32,
        pz: f32,
        radius: f32,
        foot_y: f32,
    ) -> ([f32; 2], bool) {
        let mut x: f32 = px;
        let mut z: f32 = pz;
        let mut collided: bool = false;
        for v in self.get_vehicles() {
            let vp: [f32; 3] = v.get_pos();
            if (foot_y - vp[1]).abs() > 2.2 {
                continue;
            }
            let (hx, hz): (f32, f32) = v.get_kind().half_extents();
            let max_r: f32 = hx + hz + radius + 0.5;
            let dx: f32 = x - vp[0];
            let dz: f32 = z - vp[2];
            if dx * dx + dz * dz > max_r * max_r {
                continue;
            }
            let sy: f32 = v.get_yaw().sin();
            let cy: f32 = v.get_yaw().cos();
            let local_x: f32 = dx * cy - dz * sy;
            let local_z: f32 = dx * sy + dz * cy;
            let cx: f32 = local_x.clamp(-hx, hx);
            let cz: f32 = local_z.clamp(-hz, hz);
            let ex: f32 = local_x - cx;
            let ez: f32 = local_z - cz;
            let d2: f32 = ex * ex + ez * ez;
            if d2 >= radius * radius {
                continue;
            }
            let (next_lx, next_lz): (f32, f32) = if d2 > 1e-6 {
                let d: f32 = d2.sqrt();
                let push: f32 = radius - d;
                (local_x + (ex / d) * push, local_z + (ez / d) * push)
            } else {
                let pen_x: f32 = hx - local_x.abs();
                let pen_z: f32 = hz - local_z.abs();
                if pen_x < pen_z {
                    let sign_x: f32 = if local_x >= 0.0 { 1.0 } else { -1.0 };
                    (sign_x * (hx + radius), local_z)
                } else {
                    let sign_z: f32 = if local_z >= 0.0 { 1.0 } else { -1.0 };
                    (local_x, sign_z * (hz + radius))
                }
            };
            x = vp[0] + next_lx * cy + next_lz * sy;
            z = vp[2] - next_lx * sy + next_lz * cy;
            collided = true;
        }
        ([x, z], collided)
    }
}
