use super::*;

/// Constructs the initial 3072m Vice Coast fleet including hero supercars, sportbikes, heavy trucks, helicopters, speedboats, traffic, and police.
///
/// # Arguments
///
/// - `&CityWorld` - Generated city world.
///
/// # Returns
///
/// - `VehicleSystem` - Populated fleet.
pub(crate) fn build_initial_fleet(city: &CityWorld) -> VehicleSystem {
    let mut vehicles: Vec<Vehicle> = Vec::with_capacity(112);
    let mut next_id: u32 = 1;
    let hero_spawns: [(VehicleKind, VehicleRole, [f32; 3], f32); 18] = [
        (
            VehicleKind::Lambo,
            VehicleRole::PlayerSpawn,
            [4.5, 0.1, 12.0],
            0.0,
        ),
        (
            VehicleKind::Mustang,
            VehicleRole::PlayerSpawn,
            [-4.5, 0.1, 8.0],
            0.0,
        ),
        (
            VehicleKind::Bike,
            VehicleRole::PlayerSpawn,
            [8.5, 0.1, 14.0],
            0.0,
        ),
        (
            VehicleKind::Truck,
            VehicleRole::PlayerSpawn,
            [-12.0, 0.1, -14.0],
            0.0,
        ),
        (
            VehicleKind::Police,
            VehicleRole::Parked,
            [96.0, 0.1, 20.0],
            FRAC_PI_2,
        ),
        (
            VehicleKind::Helicopter,
            VehicleRole::PlayerSpawn,
            [48.0, 0.65, 48.0],
            0.0,
        ),
        (
            VehicleKind::Speedboat,
            VehicleRole::PlayerSpawn,
            [OCEAN_START_X + 34.0, WATER_LEVEL_Y + 0.1, 64.0],
            0.0,
        ),
        (
            VehicleKind::Speedboat,
            VehicleRole::PlayerSpawn,
            [OCEAN_START_X + 34.0, WATER_LEVEL_Y + 0.1, 320.0],
            0.0,
        ),
        (
            VehicleKind::Lambo,
            VehicleRole::Parked,
            [384.0, 0.1, -80.0],
            0.0,
        ),
        (
            VehicleKind::Bike,
            VehicleRole::Parked,
            [376.0, 0.1, -18.0],
            0.0,
        ),
        (
            VehicleKind::Truck,
            VehicleRole::Parked,
            [466.0, 0.1, 560.0],
            FRAC_PI_2,
        ),
        (
            VehicleKind::Suv,
            VehicleRole::Parked,
            [-96.0, 0.1, -18.0],
            PI,
        ),
        (
            VehicleKind::Mustang,
            VehicleRole::Parked,
            [-520.0, 0.25, 560.0],
            0.0,
        ),
        (
            VehicleKind::Helicopter,
            VehicleRole::Parked,
            [-480.0, 0.45, 620.0],
            0.0,
        ),
        (
            VehicleKind::Helicopter,
            VehicleRole::Parked,
            [-960.0, 0.45, -96.0],
            FRAC_PI_2,
        ),
        (
            VehicleKind::Lambo,
            VehicleRole::Parked,
            [1170.0, 0.36, 18.0],
            0.0,
        ),
        (
            VehicleKind::Helicopter,
            VehicleRole::Parked,
            [1180.0, 0.65, -26.0],
            0.0,
        ),
        (
            VehicleKind::Mustang,
            VehicleRole::Parked,
            [-480.0, 0.25, -840.0],
            0.0,
        ),
    ];
    for (kind, role, pos, yaw) in hero_spawns {
        vehicles.push(Vehicle::create(next_id, kind, role, pos, yaw, 0));
        next_id += 1;
    }
    let lanes_len: usize = city.get_road_lanes().len().max(1);
    let traffic_kinds: [VehicleKind; 8] = [
        VehicleKind::Sedan,
        VehicleKind::Coupe,
        VehicleKind::Suv,
        VehicleKind::Mustang,
        VehicleKind::Bike,
        VehicleKind::Truck,
        VehicleKind::Police,
        VehicleKind::Lambo,
    ];
    for i in 0..86_usize {
        let lane_idx: usize = (i * 3) % lanes_len;
        let lane: RoadLane = city.get_road_lanes()[lane_idx];
        let t: f32 = ((i as f32 * 0.173) % 1.0) * 0.86 + 0.07;
        let span_pos: f32 = lane.get_min_span() + (lane.get_max_span() - lane.get_min_span()) * t;
        let (x, z, yaw): (f32, f32, f32) = if lane.get_axis_x() {
            (
                span_pos,
                lane.get_coord(),
                if lane.get_dir() > 0.0 {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                },
            )
        } else {
            (
                lane.get_coord(),
                span_pos,
                if lane.get_dir() > 0.0 { 0.0 } else { PI },
            )
        };
        let gy: f32 = city.ground_height_at(x, z) + 0.04;
        let kind: VehicleKind = traffic_kinds[i % traffic_kinds.len()];
        vehicles.push(Vehicle::create(
            next_id,
            kind,
            VehicleRole::Traffic,
            [x, gy, z],
            yaw,
            lane_idx,
        ));
        next_id += 1;
    }
    VehicleSystem { vehicles, next_id }
}

/// Evaluates red-light stopping and anti-pileup following flags for every autonomous traffic vehicle.
///
/// # Arguments
///
/// - `&[Vehicle]` - Current snapshot of all vehicles in the world.
/// - `&CityWorld` - City road grid and traffic signal timing source.
/// - `f32` - Simulation clock in seconds.
///
/// # Returns
///
/// - `Vec<bool>` - Per-vehicle flag (`true` when the traffic vehicle should smoothly brake to a stop).
pub(crate) fn compute_traffic_stop_flags(
    vehicles: &[Vehicle],
    city: &CityWorld,
    sim_time: f32,
) -> Vec<bool> {
    let n: usize = vehicles.len();
    let mut stop_flags: Vec<bool> = vec![false; n];
    let lanes: &[RoadLane] = city.get_road_lanes().as_slice();
    let road_coords: &[f32] = city.get_road_coords().as_slice();
    for i in 0..n {
        let v: &Vehicle = &vehicles[i];
        if v.get_destroyed() || v.get_role() != VehicleRole::Traffic || !v.get_kind().has_wheels() {
            continue;
        }
        let vp: [f32; 3] = v.get_pos();
        let fx: f32 = v.get_yaw().sin();
        let fz: f32 = v.get_yaw().cos();
        let rx: f32 = v.get_yaw().cos();
        let rz: f32 = -v.get_yaw().sin();
        let mut should_stop: bool = false;
        if !lanes.is_empty() {
            let lane: RoadLane = lanes[v.get_lane_index() % lanes.len()];
            let is_green: bool = CityWorld::is_green_for_axis(sim_time, lane.get_axis_x());
            if !is_green {
                let travel_coord: f32 = if lane.get_axis_x() { vp[0] } else { vp[2] };
                let dir: f32 = lane.get_dir();
                for &cross in road_coords {
                    let ahead: f32 = (cross - travel_coord) * dir;
                    if (9.5..=17.5).contains(&ahead) {
                        should_stop = true;
                        break;
                    }
                }
            }
        }
        if !should_stop {
            for (j, other) in vehicles.iter().enumerate() {
                if i == j || other.get_kind() == VehicleKind::Helicopter {
                    continue;
                }
                let op: [f32; 3] = other.get_pos();
                if (op[1] - vp[1]).abs() > 2.4 {
                    continue;
                }
                let dx: f32 = op[0] - vp[0];
                let dz: f32 = op[2] - vp[2];
                if dx * dx + dz * dz > TRAFFIC_FOLLOW_DIST * TRAFFIC_FOLLOW_DIST {
                    continue;
                }
                let fwd_d: f32 = dx * fx + dz * fz;
                let lat_d: f32 = (dx * rx + dz * rz).abs();
                if (0.5..=TRAFFIC_FOLLOW_DIST).contains(&fwd_d) && lat_d < 2.6 {
                    should_stop = true;
                    break;
                }
            }
        }
        stop_flags[i] = should_stop;
    }
    stop_flags
}

/// Normalizes an angle in radians into `[-PI, PI]`.
///
/// # Arguments
///
/// - `f32` - Input angle in radians.
///
/// # Returns
///
/// - `f32` - Wrapped angle in `[-PI, PI]`.
fn wrap_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

/// Resolves 2D SAT overlap between two oriented vehicle bounding boxes.
///
/// # Arguments
///
/// - `[f32; 3]` - Center of box A.
/// - `f32` - Yaw of box A in radians.
/// - `(f32, f32)` - Half-extents `(hx, hz)` of box A.
/// - `[f32; 3]` - Center of box B.
/// - `f32` - Yaw of box B in radians.
/// - `(f32, f32)` - Half-extents `(hx, hz)` of box B.
///
/// # Returns
///
/// - `Option<([f32; 2], f32)>` - Minimum translation normal `(nx, nz)` from A to B and penetration depth.
fn sat_obb_pair_2d(
    pa: [f32; 3],
    ya: f32,
    ea: (f32, f32),
    pb: [f32; 3],
    yb: f32,
    eb: (f32, f32),
) -> Option<([f32; 2], f32)> {
    let (sa, ca): (f32, f32) = ya.sin_cos();
    let (sb, cb): (f32, f32) = yb.sin_cos();
    let ax: [f32; 2] = [ca, -sa];
    let az: [f32; 2] = [sa, ca];
    let bx: [f32; 2] = [cb, -sb];
    let bz: [f32; 2] = [sb, cb];
    let dx: f32 = pb[0] - pa[0];
    let dz: f32 = pb[2] - pa[2];
    let axes: [[f32; 2]; 4] = [ax, az, bx, bz];
    let mut min_pen: f32 = f32::MAX;
    let mut best_axis: [f32; 2] = [1.0, 0.0];
    for axis in axes {
        let proj_d: f32 = dx * axis[0] + dz * axis[1];
        let ra: f32 = ea.0 * (ax[0] * axis[0] + ax[1] * axis[1]).abs()
            + ea.1 * (az[0] * axis[0] + az[1] * axis[1]).abs();
        let rb: f32 = eb.0 * (bx[0] * axis[0] + bx[1] * axis[1]).abs()
            + eb.1 * (bz[0] * axis[0] + bz[1] * axis[1]).abs();
        let pen: f32 = ra + rb - proj_d.abs();
        if pen <= 0.0 {
            return None;
        }
        if pen < min_pen {
            min_pen = pen;
            let sign: f32 = if proj_d >= 0.0 { 1.0 } else { -1.0 };
            best_axis = [axis[0] * sign, axis[1] * sign];
        }
    }
    Some((best_axis, min_pen))
}

/// Resolves elastic OBB-vs-OBB vehicle collisions across all active ground and marine vehicles.
///
/// # Arguments
///
/// - `&mut [Vehicle]` - Mutable vehicle slice.
/// - `Option<usize>` - Active player vehicle index.
/// - `bool` - Whether the player's occupied vehicle is indestructible.
/// - `&mut VehicleStepEvents` - Event accumulator for crash/explosion notifications.
pub(crate) fn resolve_vehicle_pair_collisions(
    vehicles: &mut [Vehicle],
    active_idx: Option<usize>,
    player_indestructible: bool,
    events: &mut VehicleStepEvents,
) {
    let n: usize = vehicles.len();
    for i in 0..n {
        if vehicles[i].get_kind() == VehicleKind::Helicopter {
            continue;
        }
        for j in (i + 1)..n {
            if vehicles[j].get_kind() == VehicleKind::Helicopter {
                continue;
            }
            let pi: [f32; 3] = vehicles[i].get_pos();
            let pj: [f32; 3] = vehicles[j].get_pos();
            if (pi[1] - pj[1]).abs() > 2.4 {
                continue;
            }
            let ei: (f32, f32) = vehicles[i].get_kind().half_extents();
            let ej: (f32, f32) = vehicles[j].get_kind().half_extents();
            let broad_r: f32 = ei.0 + ei.1 + ej.0 + ej.1;
            let dx: f32 = pj[0] - pi[0];
            let dz: f32 = pj[2] - pi[2];
            if dx * dx + dz * dz >= broad_r * broad_r {
                continue;
            }
            let Some(([nx, nz], pen)): Option<([f32; 2], f32)> =
                sat_obb_pair_2d(pi, vehicles[i].get_yaw(), ei, pj, vehicles[j].get_yaw(), ej)
            else {
                continue;
            };
            let overlap: f32 = pen * 0.52;
            vehicles[i].set_pos([pi[0] - nx * overlap, pi[1], pi[2] - nz * overlap]);
            vehicles[j].set_pos([pj[0] + nx * overlap, pj[1], pj[2] + nz * overlap]);
            let vi: [f32; 3] = vehicles[i].get_vel();
            let vj: [f32; 3] = vehicles[j].get_vel();
            let rvx: f32 = vj[0] - vi[0];
            let rvz: f32 = vj[2] - vi[2];
            let vel_along: f32 = rvx * nx + rvz * nz;
            if vel_along < 0.0 {
                let restitution: f32 = 0.42;
                let impulse: f32 = -(1.0 + restitution) * vel_along * 0.5;
                vehicles[i].set_vel([vi[0] - nx * impulse, vi[1], vi[2] - nz * impulse]);
                vehicles[j].set_vel([vj[0] + nx * impulse, vj[1], vj[2] + nz * impulse]);
                let impact: f32 = -vel_along;
                if impact > 9.0 {
                    let dmg: f32 = (impact - 8.0) * 1.4;
                    let i_immune: bool = player_indestructible && active_idx == Some(i);
                    let j_immune: bool = player_indestructible && active_idx == Some(j);
                    if !i_immune {
                        let hi: f32 = (vehicles[i].get_health() - dmg * 0.65).max(0.0);
                        vehicles[i].set_health(hi);
                        if hi < vehicles[i].get_max_health() * 0.25 && !vehicles[i].get_destroyed()
                        {
                            vehicles[i].set_on_fire(true);
                        }
                        if hi <= 0.0 && !vehicles[i].get_destroyed() {
                            vehicles[i].set_destroyed(true);
                            vehicles[i].set_on_fire(false);
                            events.set_exploded(true);
                        }
                    }
                    if !j_immune {
                        let hj: f32 = (vehicles[j].get_health() - dmg).max(0.0);
                        vehicles[j].set_health(hj);
                        if hj < vehicles[j].get_max_health() * 0.25 && !vehicles[j].get_destroyed()
                        {
                            vehicles[j].set_on_fire(true);
                        }
                        if hj <= 0.0 && !vehicles[j].get_destroyed() {
                            vehicles[j].set_destroyed(true);
                            vehicles[j].set_on_fire(false);
                            events.set_exploded(true);
                        }
                    }
                    if active_idx == Some(i) || active_idx == Some(j) {
                        events.set_crashed(true);
                        if impact > events.get_collision_impact() {
                            events.set_collision_impact(impact);
                        }
                    }
                }
            }
        }
    }
}

/// Steps helicopter 3D flight physics (player flight or 4-5 star police aerial pursuit orbit).
///
/// # Arguments
///
/// - `&mut Vehicle` - Helicopter instance.
/// - `f32` - Delta time in seconds.
/// - `&CityWorld` - City world.
/// - `bool` - Whether the player is piloting this helicopter.
/// - `DriveInput` - Player control input.
/// - `[f32; 3]` - Current player position for police helicopter pursuit.
/// - `u8` - Current Wanted stars.
fn step_helicopter(
    v: &mut Vehicle,
    dt: f32,
    city: &CityWorld,
    is_player: bool,
    input: DriveInput,
    player_pos: [f32; 3],
    wanted_stars: u8,
) {
    let ground: f32 = city.ground_height_at(v.get_pos()[0], v.get_pos()[2]) + 0.12;
    if is_player {
        v.set_rotor_angle(v.get_rotor_angle() + dt * 28.0);
        let new_yaw: f32 = v.get_yaw() - input.get_steer() * 1.65 * dt;
        v.set_yaw(new_yaw);
        let fwd_x: f32 = new_yaw.sin();
        let fwd_z: f32 = new_yaw.cos();
        let boost: f32 = if input.get_nitro() { 1.45 } else { 1.0 };
        let mut vel: [f32; 3] = v.get_vel();
        let target_vx: f32 = fwd_x * input.get_throttle() * v.get_kind().top_speed() * boost;
        let target_vz: f32 = fwd_z * input.get_throttle() * v.get_kind().top_speed() * boost;
        let blend: f32 = (dt * 3.2).min(1.0);
        vel[0] += (target_vx - vel[0]) * blend;
        vel[2] += (target_vz - vel[2]) * blend;
        let target_vy: f32 = input.get_ascend() * 18.0;
        vel[1] += (target_vy - vel[1]) * (dt * 4.0).min(1.0);
        let mut pos: [f32; 3] = v.get_pos();
        pos[0] = (pos[0] + vel[0] * dt).clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        pos[1] = (pos[1] + vel[1] * dt).clamp(ground, 185.0);
        pos[2] = (pos[2] + vel[2] * dt).clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let ([rx, rz], hit): ([f32; 2], bool) = city.resolve_obb_collision(
            pos[0],
            pos[2],
            v.get_yaw(),
            v.get_kind().half_extents(),
            pos[1],
        );
        pos[0] = rx;
        pos[2] = rz;
        if hit {
            vel[0] *= -0.3;
            vel[2] *= -0.3;
        }
        v.set_pos(pos);
        v.set_vel(vel);
        v.set_pitch(input.get_throttle() * 0.22);
        v.set_roll(-input.get_steer() * 0.28);
        v.set_speed((vel[0] * vel[0] + vel[2] * vel[2]).sqrt());
    } else if v.get_role() == VehicleRole::PolicePursuit && wanted_stars >= 4 {
        v.set_siren_on(true);
        v.set_rotor_angle(v.get_rotor_angle() + dt * 30.0);
        let phase_offset: f32 = (v.get_id() % 2) as f32 * PI;
        let orbit_ang: f32 = v.get_siren_phase() * 0.25 + phase_offset;
        let target_x: f32 = player_pos[0] + orbit_ang.cos() * 32.0;
        let target_z: f32 = player_pos[2] + orbit_ang.sin() * 32.0;
        let target_y: f32 = (player_pos[1] + 38.0).clamp(38.0, 95.0);
        let mut pos: [f32; 3] = v.get_pos();
        let dx: f32 = target_x - pos[0];
        let dy: f32 = target_y - pos[1];
        let dz: f32 = target_z - pos[2];
        let vel: [f32; 3] = [
            (dx * 1.4).clamp(-34.0, 34.0),
            (dy * 1.5).clamp(-14.0, 14.0),
            (dz * 1.4).clamp(-34.0, 34.0),
        ];
        pos[0] += vel[0] * dt;
        pos[1] = (pos[1] + vel[1] * dt).max(ground + 16.0);
        pos[2] += vel[2] * dt;
        v.set_pos(pos);
        v.set_vel(vel);
        v.set_yaw((player_pos[0] - pos[0]).atan2(player_pos[2] - pos[2]));
        v.set_pitch(0.14);
        v.set_roll(0.18);
        v.set_speed((vel[0] * vel[0] + vel[2] * vel[2]).sqrt());
    } else {
        let mut pos: [f32; 3] = v.get_pos();
        let mut vel: [f32; 3] = v.get_vel();
        vel[0] *= (1.0 - dt * 2.0).max(0.0);
        vel[2] *= (1.0 - dt * 2.0).max(0.0);
        if pos[1] > ground {
            vel[1] -= GRAVITY_ACCEL * 0.4 * dt;
            pos[1] = (pos[1] + vel[1] * dt).max(ground);
            v.set_rotor_angle(v.get_rotor_angle() + dt * 10.0);
        } else {
            vel[1] = 0.0;
            pos[1] = ground;
        }
        v.set_pos(pos);
        v.set_vel(vel);
        v.set_pitch(0.0);
        v.set_roll(0.0);
        v.set_speed(0.0);
    }
}

/// Steps speedboat marine physics in the Atlantic ocean zone.
///
/// # Arguments
///
/// - `&mut Vehicle` - Speedboat instance.
/// - `f32` - Delta time in seconds.
/// - `bool` - Whether the player is piloting this boat.
/// - `DriveInput` - Player input.
fn step_speedboat(v: &mut Vehicle, dt: f32, is_player: bool, input: DriveInput) {
    let mut pos: [f32; 3] = v.get_pos();
    let mut vel: [f32; 3] = v.get_vel();
    if is_player {
        let steer_rate: f32 = 1.9 * (0.35 + (v.get_speed() / 20.0).min(1.0));
        let new_yaw: f32 = v.get_yaw() - input.get_steer() * steer_rate * dt;
        v.set_yaw(new_yaw);
        let boost: f32 = if input.get_nitro() { 1.35 } else { 1.0 };
        let accel: f32 = input.get_throttle() * v.get_kind().accel() * boost;
        let fx: f32 = new_yaw.sin();
        let fz: f32 = new_yaw.cos();
        vel[0] += fx * accel * dt;
        vel[2] += fz * accel * dt;
        let drag: f32 = (1.0 - dt * 1.15).max(0.0);
        vel[0] *= drag;
        vel[2] *= drag;
        let spd: f32 = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
        let max_s: f32 = v.get_kind().top_speed() * boost;
        if spd > max_s {
            let s: f32 = max_s / spd;
            vel[0] *= s;
            vel[2] *= s;
        }
        v.set_speed(spd.min(max_s));
        v.set_pitch(-0.08 * (spd / max_s));
        v.set_roll(-input.get_steer() * 0.22 * (spd / max_s));
    } else {
        vel[0] *= (1.0 - dt * 2.5).max(0.0);
        vel[2] *= (1.0 - dt * 2.5).max(0.0);
        v.set_speed((vel[0] * vel[0] + vel[2] * vel[2]).sqrt());
        v.set_pitch(0.0);
        v.set_roll(0.0);
    }
    pos[0] = (pos[0] + vel[0] * dt).clamp(OCEAN_START_X - 2.0, CITY_HALF_EXTENT - 16.0);
    pos[2] = (pos[2] + vel[2] * dt).clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
    pos[1] = WATER_LEVEL_Y + 0.12 + (pos[2] * 0.12 + v.get_siren_phase() * 2.0).sin() * 0.08;
    v.set_pos(pos);
    v.set_vel(vel);
}

/// Advances a single vehicle by `dt` seconds with GTA5 brake/reverse, sportbike lean/wheelie, traffic signals, and damage.
///
/// # Arguments
///
/// - `&mut Vehicle` - Vehicle to update.
/// - `f32` - Delta time in seconds.
/// - `&CityWorld` - City collision and terrain source.
/// - `VehicleStepConfig` - Step configuration with gravity scale, sim time, and cheat flags.
/// - `(bool, bool)` - `(is_player, traffic_stop)` control flags.
/// - `DriveInput` - Player driving input.
/// - `[f32; 3]` - Player world position for police AI.
///
/// # Returns
///
/// - `VehicleStepEvents` - Events triggered by this vehicle.
pub(crate) fn step_vehicle_physics(
    v: &mut Vehicle,
    dt: f32,
    city: &CityWorld,
    cfg: VehicleStepConfig,
    flags: (bool, bool),
    input: DriveInput,
    player_pos: [f32; 3],
) -> VehicleStepEvents {
    let (is_player, traffic_stop): (bool, bool) = flags;
    let wanted_stars: u8 = cfg.get_wanted_stars();
    let grav_scale: f32 = if cfg.get_gravity_scale() > 0.01 {
        cfg.get_gravity_scale().clamp(0.15, 2.5)
    } else {
        1.0
    };
    let grav: f32 = GRAVITY_ACCEL * grav_scale;
    let indestructible: bool = is_player && cfg.get_player_indestructible();
    let mut events: VehicleStepEvents = VehicleStepEvents::default();
    v.set_siren_phase(v.get_siren_phase() + dt * 6.5);
    if v.get_destroyed() {
        let mut vel: [f32; 3] = v.get_vel();
        let mut pos: [f32; 3] = v.get_pos();
        vel[0] *= (1.0 - dt * 3.0).max(0.0);
        vel[2] *= (1.0 - dt * 3.0).max(0.0);
        let g: f32 = city.ground_height_at(pos[0], pos[2]);
        if pos[1] > g {
            vel[1] -= grav * dt;
            pos[1] = (pos[1] + vel[1] * dt).max(g);
        } else {
            vel[1] = 0.0;
            pos[1] = g;
        }
        v.set_pos(pos);
        v.set_vel(vel);
        v.set_siren_on(false);
        return events;
    }
    if v.get_on_fire() {
        if indestructible {
            v.set_on_fire(false);
        } else {
            let nh: f32 = (v.get_health() - dt * 11.0).max(0.0);
            v.set_health(nh);
            if nh <= 0.0 {
                v.set_destroyed(true);
                v.set_on_fire(false);
                v.set_vel([0.0, 6.0, 0.0]);
                events.set_exploded(true);
                return events;
            }
        }
    }
    if v.get_kind() == VehicleKind::Helicopter {
        step_helicopter(v, dt, city, is_player, input, player_pos, wanted_stars);
        return events;
    }
    if v.get_kind() == VehicleKind::Speedboat {
        step_speedboat(v, dt, is_player, input);
        return events;
    }
    let mut throttle: f32 = 0.0;
    let mut steer: f32 = 0.0;
    let mut handbrake: bool = false;
    let mut nitro_on: bool = false;
    if is_player {
        throttle = input.get_throttle();
        steer = input.get_steer();
        handbrake = input.get_handbrake();
        if input.get_nitro() && v.get_nitro() > 1.0 && throttle > 0.1 {
            nitro_on = true;
            v.set_nitro((v.get_nitro() - dt * 26.0).max(0.0));
            events.set_nitro_active(true);
        } else {
            v.set_nitro((v.get_nitro() + dt * 8.0).min(MAX_NITRO));
        }
    } else if v.get_role() == VehicleRole::PolicePursuit && wanted_stars > 0 {
        v.set_siren_on(true);
        let dx: f32 = player_pos[0] - v.get_pos()[0];
        let dz: f32 = player_pos[2] - v.get_pos()[2];
        let dist: f32 = (dx * dx + dz * dz).sqrt();
        let desired_yaw: f32 = dx.atan2(dz);
        let diff: f32 = wrap_angle(desired_yaw - v.get_yaw());
        steer = (-diff * 2.2).clamp(-1.0, 1.0);
        throttle = if dist > 7.5 { 0.92 } else { 0.15 };
    } else if v.get_role() == VehicleRole::Traffic {
        v.set_siren_on(false);
        let lanes: &Vec<RoadLane> = city.get_road_lanes();
        if !lanes.is_empty() {
            let lane: RoadLane = lanes[v.get_lane_index() % lanes.len()];
            let p: [f32; 3] = v.get_pos();
            let (tx, tz, target_yaw): (f32, f32, f32) = if lane.get_axis_x() {
                let nx: f32 = p[0] + lane.get_dir() * 20.0;
                (
                    nx,
                    lane.get_coord(),
                    if lane.get_dir() > 0.0 {
                        FRAC_PI_2
                    } else {
                        -FRAC_PI_2
                    },
                )
            } else {
                let nz: f32 = p[2] + lane.get_dir() * 20.0;
                (
                    lane.get_coord(),
                    nz,
                    if lane.get_dir() > 0.0 { 0.0 } else { PI },
                )
            };
            let diff: f32 = wrap_angle((tx - p[0]).atan2(tz - p[2]) - v.get_yaw());
            steer = (-diff * 1.8).clamp(-0.7, 0.7);
            if traffic_stop {
                throttle = if v.get_speed() > 0.9 { -0.85 } else { 0.0 };
                handbrake = v.get_speed() <= 0.9;
            } else {
                throttle = if v.get_speed() < 15.0 { 0.48 } else { 0.0 };
            }
            if lane.get_axis_x() && (p[0] > lane.get_max_span() || p[0] < lane.get_min_span()) {
                let wrap_x: f32 = if lane.get_dir() > 0.0 {
                    lane.get_min_span() + 4.0
                } else {
                    lane.get_max_span() - 4.0
                };
                v.set_pos([wrap_x, p[1], lane.get_coord()]);
                v.set_yaw(target_yaw);
            } else if !lane.get_axis_x()
                && (p[2] > lane.get_max_span() || p[2] < lane.get_min_span())
            {
                let wrap_z: f32 = if lane.get_dir() > 0.0 {
                    lane.get_min_span() + 4.0
                } else {
                    lane.get_max_span() - 4.0
                };
                v.set_pos([lane.get_coord(), p[1], wrap_z]);
                v.set_yaw(target_yaw);
            }
        }
    }
    let mut pos: [f32; 3] = v.get_pos();
    let mut vel: [f32; 3] = v.get_vel();
    let prev_g: f32 = city.ground_height_at(pos[0], pos[2]);
    let grounded: bool = pos[1] <= prev_g + 0.28;
    let fx: f32 = v.get_yaw().sin();
    let fz: f32 = v.get_yaw().cos();
    let rx: f32 = v.get_yaw().cos();
    let rz: f32 = -v.get_yaw().sin();
    let fwd_speed: f32 = vel[0] * fx + vel[2] * fz;
    let lat_speed: f32 = vel[0] * rx + vel[2] * rz;
    let target_wsteer: f32 = -steer * 0.48;
    let cur_wsteer: f32 = v.get_wheel_steer();
    v.set_wheel_steer(cur_wsteer + (target_wsteer - cur_wsteer) * (dt * 11.0).min(1.0));
    if !handbrake {
        let w_rad: f32 = v.get_kind().wheel_radius().max(0.25);
        let next_spin: f32 = (v.get_wheel_spin() + (fwd_speed / w_rad) * dt).rem_euclid(TAU);
        v.set_wheel_spin(next_spin);
    }
    let is_bike: bool = v.get_kind().is_motorcycle();
    let mut is_braking: bool = false;
    let mut bike_wheelie_pitch: f32 = 0.0;
    if grounded {
        let boost_mul: f32 = if nitro_on { 1.44 } else { 1.0 };
        let base_steer: f32 = if is_bike { 2.70 } else { 2.25 };
        let steer_scale: f32 = if handbrake { 2.75 } else { base_steer };
        let steer_dir: f32 = if fwd_speed >= -0.4 { 1.0 } else { -1.0 };
        let turn_eff: f32 = (fwd_speed.abs() / 3.2).clamp(0.0, 1.0);
        let new_yaw: f32 = v.get_yaw() - steer * steer_scale * turn_eff * steer_dir * dt;
        v.set_yaw(new_yaw);
        let nfx: f32 = new_yaw.sin();
        let nfz: f32 = new_yaw.cos();
        let nrx: f32 = new_yaw.cos();
        let nrz: f32 = -new_yaw.sin();
        let mut next_fwd: f32 = fwd_speed;
        if throttle < -0.1 && fwd_speed > 1.2 {
            is_braking = true;
            next_fwd = (fwd_speed - 38.0 * dt).max(0.0);
        } else if throttle > 0.1 && fwd_speed < -1.2 {
            is_braking = true;
            next_fwd = (fwd_speed + 38.0 * dt).min(0.0);
        } else if throttle.abs() >= 0.05 {
            let accel_rate: f32 = if throttle > 0.0 {
                v.get_kind().accel() * boost_mul
            } else {
                v.get_kind().accel() * 0.65
            };
            next_fwd += throttle * accel_rate * dt;
        } else {
            next_fwd *= (1.0 - dt * 1.25).max(0.0);
        }
        if handbrake {
            is_braking = true;
            next_fwd *= (1.0 - dt * 2.1).max(0.0);
        }
        let max_s: f32 = v.get_kind().top_speed() * boost_mul;
        next_fwd = next_fwd.clamp(-16.0, max_s);
        let grip: f32 = if handbrake {
            2.2
        } else if is_bike {
            12.5
        } else {
            9.8
        };
        let next_lat: f32 = lat_speed * (1.0 - (dt * grip).min(1.0));
        vel[0] = nfx * next_fwd + nrx * next_lat;
        vel[2] = nfz * next_fwd + nrz * next_lat;
        let is_drifting: bool =
            is_player && (handbrake || next_lat.abs() > 4.0) && next_fwd.abs() > 8.0;
        v.set_drifting(is_drifting);
        v.set_braking(is_braking);
        v.set_reversing(next_fwd < -0.6);
        if is_drifting {
            events.set_drifting_active(true);
        }
        let target_roll: f32 = if is_bike {
            (-steer * turn_eff * 0.46).clamp(-0.46, 0.46)
        } else {
            (-steer * turn_eff * 0.085).clamp(-0.15, 0.15)
        };
        let cur_roll: f32 = v.get_roll();
        v.set_roll(cur_roll + (target_roll - cur_roll) * (dt * 10.0).min(1.0));
        if is_bike && is_player && throttle > 0.7 {
            if nitro_on {
                bike_wheelie_pitch = -0.32;
            } else if next_fwd > 2.0 && next_fwd < 24.0 {
                bike_wheelie_pitch = -0.22;
            }
        }
        let road_vib: f32 =
            (v.get_wheel_spin() * 2.0).sin() * 0.012 * (next_fwd.abs() / 30.0).min(1.0);
        v.set_suspension_offset(road_vib);
    } else {
        v.set_drifting(false);
        v.set_braking(false);
        v.set_suspension_offset(-0.06);
        vel[1] -= grav * dt;
    }
    let old_x: f32 = pos[0];
    let old_z: f32 = pos[2];
    pos[0] += vel[0] * dt;
    pos[2] += vel[2] * dt;
    pos[1] += vel[1] * dt;
    let next_g: f32 = city.ground_height_at(pos[0], pos[2]);
    let slope_dy: f32 = next_g - prev_g;
    if grounded && slope_dy > 0.03 && fwd_speed > 10.0 {
        vel[1] = (slope_dy / dt.max(0.005)).clamp(0.0, 19.0);
    }
    if pos[1] <= next_g {
        if is_player && v.get_air_time() >= MIN_STUNT_AIR_TIME {
            let lp: [f32; 3] = v.get_launch_pos();
            let dist: f32 = ((pos[0] - lp[0]).powi(2) + (pos[2] - lp[2]).powi(2)).sqrt();
            if dist >= MIN_STUNT_DISTANCE {
                events.set_stunt_completed(true);
                events.set_stunt_air_time(v.get_air_time());
                events.set_stunt_distance(dist);
            }
        }
        pos[1] = next_g;
        vel[1] = 0.0;
        v.set_air_time(0.0);
        v.set_launch_pos(pos);
        let target_pitch: f32 = (slope_dy * 3.0 + bike_wheelie_pitch).clamp(-0.36, 0.28);
        let cur_pitch: f32 = v.get_pitch();
        v.set_pitch(cur_pitch + (target_pitch - cur_pitch) * (dt * 9.0).min(1.0));
    } else {
        v.set_air_time(v.get_air_time() + dt);
        v.set_pitch((-vel[1] * 0.025).clamp(-0.35, 0.35));
    }
    if city.is_water(pos[0], pos[2]) {
        pos[0] = old_x;
        pos[2] = old_z;
        vel[0] *= -0.35;
        vel[2] *= -0.35;
    }
    let ([rx_p, rz_p], hit): ([f32; 2], bool) = city.resolve_obb_collision(
        pos[0],
        pos[2],
        v.get_yaw(),
        v.get_kind().half_extents(),
        pos[1],
    );
    if hit {
        let impact: f32 = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
        pos[0] = rx_p;
        pos[2] = rz_p;
        vel[0] *= -0.32;
        vel[2] *= -0.32;
        if impact > 14.0 && is_player {
            events.set_crashed(true);
            events.set_collision_impact(impact);
            if !indestructible {
                let dmg: f32 = (impact - 12.0) * 1.1;
                let nh: f32 = (v.get_health() - dmg).max(0.0);
                v.set_health(nh);
                if nh < v.get_max_health() * 0.25 {
                    v.set_on_fire(true);
                }
                if nh <= 0.0 {
                    v.set_destroyed(true);
                    v.set_on_fire(false);
                    events.set_exploded(true);
                }
            }
        }
        if (pos[0] - old_x).abs() < 1e-4 && (pos[2] - old_z).abs() < 1e-4 && !is_player {
            v.set_yaw(v.get_yaw() + FRAC_PI_2);
        }
    }
    v.set_pos(pos);
    v.set_vel(vel);
    v.set_speed((vel[0] * vel[0] + vel[2] * vel[2]).sqrt());
    events
}
