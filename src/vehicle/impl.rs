use super::*;

/// Default construction for [`VehicleStepConfig`].
impl Default for VehicleStepConfig {
    /// Returns a standard Earth-gravity, vulnerable-vehicle simulation configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default [`VehicleStepConfig`].
    fn default() -> Self {
        Self {
            sim_time: 0.0,
            gravity_scale: 1.0,
            player_indestructible: false,
            active_idx: None,
            wanted_stars: 0,
        }
    }
}

/// Inherent implementation of [`VehicleKind`].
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
            Self::Bike => VEHICLE_NAME_BIKE,
            Self::Truck => VEHICLE_NAME_TRUCK,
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
            Self::Bike => MeshAssetId::SportBike,
            Self::Truck => MeshAssetId::HeavyTruck,
        }
    }

    /// Returns whether this vehicle renders independently animated 3D alloy wheels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for wheeled road vehicles.
    pub fn has_wheels(self) -> bool {
        !matches!(self, Self::Helicopter | Self::Speedboat)
    }

    /// Returns whether this vehicle is a 2-wheel sport motorcycle with cornering lean dynamics.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`VehicleKind::Bike`].
    pub fn is_motorcycle(self) -> bool {
        matches!(self, Self::Bike)
    }

    /// Returns whether this vehicle is a 6-wheel heavy commercial or armored truck.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for [`VehicleKind::Truck`].
    pub fn is_six_wheeler(self) -> bool {
        matches!(self, Self::Truck)
    }

    /// Returns the total count of rendered wheels (`0`, `2`, `4`, or `6`).
    ///
    /// # Returns
    ///
    /// - `usize` - Number of wheels on this vehicle.
    pub fn wheel_count(self) -> usize {
        match self {
            Self::Helicopter | Self::Speedboat => 0,
            Self::Bike => 2,
            Self::Truck => 6,
            _ => 4,
        }
    }

    /// Returns whether the wheel at `wheel_idx` turns with steering input.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based wheel hub index inside [`Self::wheel_hubs_slice`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for front steered wheels.
    pub fn is_steered_wheel(self, wheel_idx: usize) -> bool {
        if self.is_motorcycle() {
            wheel_idx == 0
        } else {
            wheel_idx < 2
        }
    }

    /// Returns the primary four wheel hub local coordinates `[FL, FR, RL, RR]` in `+Z`-forward vehicle space.
    ///
    /// # Returns
    ///
    /// - `[[f32; 3]; 4]` - Local wheel hub positions `(x, y, z)`.
    pub fn wheel_hubs(self) -> [[f32; 3]; 4] {
        match self {
            Self::Lambo => WHEEL_HUBS_LAMBO,
            Self::Mustang => WHEEL_HUBS_MUSTANG,
            Self::Coupe => WHEEL_HUBS_COUPE,
            Self::Suv => WHEEL_HUBS_SUV,
            Self::Bike => [
                WHEEL_HUBS_BIKE[0],
                WHEEL_HUBS_BIKE[1],
                WHEEL_HUBS_BIKE[1],
                WHEEL_HUBS_BIKE[1],
            ],
            Self::Truck => [
                WHEEL_HUBS_TRUCK[0],
                WHEEL_HUBS_TRUCK[1],
                WHEEL_HUBS_TRUCK[2],
                WHEEL_HUBS_TRUCK[3],
            ],
            _ => WHEEL_HUBS_DEFAULT,
        }
    }

    /// Returns additional rear-axle wheel hubs beyond the primary four (used by 6-wheel trucks).
    ///
    /// # Returns
    ///
    /// - `&'static [[f32; 3]]` - Extra wheel hub coordinates in local vehicle space.
    pub fn extra_wheel_hubs(self) -> &'static [[f32; 3]] {
        match self {
            Self::Truck => &WHEEL_HUBS_TRUCK_EXTRA,
            _ => &[],
        }
    }

    /// Returns the exact slice of all wheel hubs (`0`, `2`, `4`, or `6` hubs) for this vehicle kind.
    ///
    /// # Returns
    ///
    /// - `&'static [[f32; 3]]` - Local wheel hub slice in `+Z`-forward vehicle space.
    pub fn wheel_hubs_slice(self) -> &'static [[f32; 3]] {
        match self {
            Self::Helicopter | Self::Speedboat => &[],
            Self::Bike => &WHEEL_HUBS_BIKE,
            Self::Truck => &WHEEL_HUBS_TRUCK,
            Self::Lambo => &WHEEL_HUBS_LAMBO,
            Self::Mustang => &WHEEL_HUBS_MUSTANG,
            Self::Coupe => &WHEEL_HUBS_COUPE,
            Self::Suv => &WHEEL_HUBS_SUV,
            _ => &WHEEL_HUBS_DEFAULT,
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
            Self::Bike => 0.34,
            Self::Truck => 0.50,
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
            Self::Bike => 64.0,
            Self::Mustang => 58.0,
            Self::Police => 55.0,
            Self::Helicopter => 52.0,
            Self::Coupe => 48.0,
            Self::Speedboat => 44.0,
            Self::Sedan => 40.0,
            Self::Suv => 38.0,
            Self::Truck => 34.0,
        }
    }

    /// Returns forward engine acceleration in meters per second squared.
    ///
    /// # Returns
    ///
    /// - `f32` - Engine acceleration in m/s^2.
    pub fn accel(self) -> f32 {
        match self {
            Self::Bike => 32.0,
            Self::Lambo => 28.0,
            Self::Mustang => 24.0,
            Self::Police => 22.0,
            Self::Coupe | Self::Helicopter => 20.0,
            Self::Speedboat => 17.0,
            Self::Sedan => 16.0,
            Self::Suv => 15.0,
            Self::Truck => 12.0,
        }
    }

    /// Returns maximum structural durability hit points.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum health.
    pub fn max_health(self) -> f32 {
        match self {
            Self::Truck => 520.0,
            Self::Helicopter => 320.0,
            Self::Suv | Self::Police => 280.0,
            Self::Speedboat => 240.0,
            Self::Bike => 160.0,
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
            Self::Truck => 3.35,
            Self::Helicopter => 2.9,
            Self::Speedboat => 2.5,
            Self::Suv => 2.25,
            Self::Bike => 1.25,
            _ => 2.05,
        }
    }

    /// Returns oriented bounding box half-extents `(half_width_x, half_length_z)` in meters.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Local OBB half-width and half-length matching prototype dimensions.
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
            Self::Bike => (0.44, 1.18),
            Self::Truck => (1.26, 3.22),
        }
    }
}

/// Inherent implementation of [`Vehicle`].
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

/// Inherent implementation of [`VehicleSystem`].
impl VehicleSystem {
    /// Populates Vice Coast with hero supercars, sportbikes, heavy trucks, helicopters, speedboats, traffic, and police patrols.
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

    /// Places a two-cruiser angled Vice PD roadblock roughly 68 meters ahead of the player's travel heading.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - City collision and terrain world.
    /// - `[f32; 3]` - Current player position.
    /// - `f32` - Player heading yaw in radians (`+Z` forward).
    ///
    /// # Returns
    ///
    /// - `usize` - Number of police roadblock cruisers spawned (`0` or `2`).
    pub fn spawn_police_roadblock(
        &mut self,
        city: &CityWorld,
        player_pos: [f32; 3],
        heading_yaw: f32,
    ) -> usize {
        if self.active_police_count() >= MAX_ROADBLOCK_POLICE {
            return 0;
        }
        let fx: f32 = heading_yaw.sin();
        let fz: f32 = heading_yaw.cos();
        let rx_dir: f32 = heading_yaw.cos();
        let rz_dir: f32 = -heading_yaw.sin();
        let base_x: f32 = (player_pos[0] + fx * ROADBLOCK_AHEAD_DIST)
            .clamp(-CITY_HALF_EXTENT + 32.0, OCEAN_START_X - 32.0);
        let base_z: f32 = (player_pos[2] + fz * ROADBLOCK_AHEAD_DIST)
            .clamp(-CITY_HALF_EXTENT + 32.0, CITY_HALF_EXTENT - 32.0);
        if city.is_water(base_x, base_z) {
            return 0;
        }
        let mut spawned: usize = 0;
        for &(lat, angle_bias) in &[(-3.6_f32, 0.24_f32), (3.6_f32, -0.24_f32)] {
            let cx: f32 = base_x + rx_dir * lat;
            let cz: f32 = base_z + rz_dir * lat;
            if city.is_water(cx, cz) {
                continue;
            }
            let ([px, pz], _): ([f32; 2], bool) = city.resolve_circle_collision(cx, cz, 2.8, 0.25);
            let gy: f32 = city.ground_height_at(px, pz) + 0.06;
            let rb_yaw: f32 = heading_yaw + FRAC_PI_2 + angle_bias;
            let idx: usize = self.spawn_vehicle(
                VehicleKind::Police,
                VehicleRole::PolicePursuit,
                [px, gy, pz],
                rb_yaw,
            );
            if let Some(v) = self.get_mut_vehicles().get_mut(idx) {
                v.set_siren_on(true);
            }
            spawned += 1;
        }
        spawned
    }

    /// Advances physics, wheel animation, traffic-light AI, anti-pileup braking, police pursuit, and OBB collisions with full configuration.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&CityWorld` - City collision, traffic signal, and ground height source.
    /// - `VehicleStepConfig` - Simulation configuration including sim time, gravity scale, and cheat toggles.
    /// - `DriveInput` - Player control input for the occupied vehicle.
    /// - `[f32; 3]` - Current player world position for police pursuit targeting.
    ///
    /// # Returns
    ///
    /// - `VehicleStepEvents` - Aggregated gameplay events for this frame.
    pub fn step_all_with_config(
        &mut self,
        dt: f32,
        city: &CityWorld,
        cfg: VehicleStepConfig,
        input: DriveInput,
        player_pos: [f32; 3],
    ) -> VehicleStepEvents {
        let mut events: VehicleStepEvents = VehicleStepEvents::default();
        let stop_flags: Vec<bool> =
            compute_traffic_stop_flags(self.get_vehicles(), city, cfg.get_sim_time());
        let count: usize = self.get_vehicles().len();
        let active_idx: Option<usize> = cfg.get_active_idx();
        for i in 0..count {
            let is_player: bool = active_idx == Some(i);
            let traffic_stop: bool = stop_flags.get(i).copied().unwrap_or(false);
            let veh: &mut Vehicle = &mut self.get_mut_vehicles()[i];
            let ev: VehicleStepEvents = step_vehicle_physics(
                veh,
                dt,
                city,
                cfg,
                (is_player, traffic_stop),
                input,
                player_pos,
            );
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
        resolve_vehicle_pair_collisions(
            self.get_mut_vehicles(),
            active_idx,
            cfg.get_player_indestructible(),
            &mut events,
        );
        events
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
        let cfg: VehicleStepConfig =
            VehicleStepConfig::new(0.0, 1.0, false, active_idx, wanted_stars);
        self.step_all_with_config(dt, city, cfg, input, player_pos)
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

    /// Fully repairs a vehicle, clears engine fire, refills nitro, and applies a strong forward velocity boost impulse.
    ///
    /// # Arguments
    ///
    /// - `usize` - Vehicle index.
    pub fn repair_and_boost(&mut self, idx: usize) {
        self.repair_vehicle(idx);
        if let Some(v) = self.get_mut_vehicles().get_mut(idx) {
            let yaw: f32 = v.get_yaw();
            let fx: f32 = yaw.sin();
            let fz: f32 = yaw.cos();
            let mut vel: [f32; 3] = v.get_vel();
            let boost_impulse: f32 = 22.0;
            vel[0] += fx * boost_impulse;
            vel[2] += fz * boost_impulse;
            let spd: f32 = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
            let max_s: f32 = v.get_kind().top_speed() * 1.44;
            if spd > max_s && spd > 1e-4 {
                let scale: f32 = max_s / spd;
                vel[0] *= scale;
                vel[2] *= scale;
            }
            v.set_vel(vel);
            v.set_speed(spd.min(max_s));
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

    /// Counts how many active non-destroyed police pursuit ground units are currently spawned.
    ///
    /// # Returns
    ///
    /// - `usize` - Active police pursuit ground vehicle count.
    pub fn active_police_count(&self) -> usize {
        self.get_vehicles()
            .iter()
            .filter(|v: &&Vehicle| {
                !v.get_destroyed()
                    && v.get_role() == VehicleRole::PolicePursuit
                    && matches!(
                        v.get_kind(),
                        VehicleKind::Police | VehicleKind::Suv | VehicleKind::Truck
                    )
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
