use super::*;

/// Populates the initial Vice Coast sidewalk civilian crowd and patrolling foot officers.
///
/// # Arguments
///
/// - `&CityWorld` - Generated city world.
///
/// # Returns
///
/// - `NpcSystem` - Initialized NPC system.
pub(crate) fn build_initial_crowd(city: &CityWorld) -> NpcSystem {
    let mut peds: Vec<Pedestrian> = Vec::with_capacity(INITIAL_PED_COUNT + 24);
    let palette: [[f32; 3]; 6] = [
        [0.95, 0.35, 0.65],
        [0.18, 0.85, 0.92],
        [0.96, 0.80, 0.25],
        [0.94, 0.94, 0.96],
        [0.25, 0.45, 0.88],
        [0.92, 0.48, 0.24],
    ];
    let mut next_id: u32 = 1;
    let coords: &[f32] = city.get_road_coords().as_slice();
    for i in 0..INITIAL_PED_COUNT {
        let (rx, rz): (f32, f32) = if i < 28 {
            let ang: f32 = (i as f32 / 28.0) * TAU;
            let rad: f32 = 16.0 + (i % 5) as f32 * 14.0;
            (ang.cos() * rad, ang.sin() * rad)
        } else {
            let side: f32 = if i % 2 == 0 { 11.8 } else { -11.8 };
            let cx: f32 = coords[i % coords.len()] + side;
            let cz: f32 = coords[(i * 5) % coords.len()] + ((i as f32 * 17.3) % 64.0) - 32.0;
            (cx, cz)
        };
        let ([sx, sz], _): ([f32; 2], bool) = city.resolve_circle_collision(rx, rz, 0.65, 0.25);
        let gy: f32 = city.ground_height_at(sx, sz);
        let yaw: f32 = (i as f32 * 1.17) % TAU;
        let is_officer: bool = i % 10 == 0;
        peds.push(Pedestrian {
            id: next_id,
            role: if is_officer {
                PedRole::Officer
            } else {
                PedRole::Civilian
            },
            pos: [sx, gy, sz],
            vel: [0.0, 0.0, 0.0],
            yaw,
            health: if is_officer { 100.0 } else { 60.0 },
            alive: true,
            fleeing: false,
            ragdoll_timer: 0.0,
            walk_phase: i as f32 * 0.4,
            shirt_color: if is_officer {
                [0.14, 0.22, 0.46]
            } else {
                palette[i % palette.len()]
            },
            shoot_cooldown: 0.0,
        });
        next_id += 1;
    }
    NpcSystem {
        peds,
        wanted: WantedState::default(),
        next_id,
    }
}

/// Steps all pedestrians, ragdoll physics, OBB anti-clipping, dynamic crowd re-anchoring, and police dispatch.
///
/// # Arguments
///
/// - `&mut NpcSystem` - NPC system state.
/// - `f32` - Frame delta time in seconds.
/// - `&CityWorld` - City collision world.
/// - `&mut VehicleSystem` - Fleet for spawning police pursuit cars and OBB anti-clipping.
/// - `[f32; 3]` - Player world position.
/// - `bool` - Whether gunfire occurred recently.
///
/// # Returns
///
/// - `f32` - Incoming hostile damage to the player.
pub(crate) fn step_pedestrian_and_wanted(
    sys: &mut NpcSystem,
    dt: f32,
    city: &CityWorld,
    vehicles: &mut VehicleSystem,
    player_pos: [f32; 3],
    gunfire_recent: bool,
) -> f32 {
    let mut incoming_damage: f32 = 0.0;
    let mut w: WantedState = sys.get_wanted();
    let stars: u8 = w.get_stars();
    if stars > 0 {
        let mut police_near: bool = false;
        for v in vehicles.get_vehicles() {
            if !v.get_destroyed() && v.get_role() == VehicleRole::PolicePursuit {
                let vp: [f32; 3] = v.get_pos();
                let d: f32 =
                    ((vp[0] - player_pos[0]).powi(2) + (vp[2] - player_pos[2]).powi(2)).sqrt();
                if d < 72.0 {
                    police_near = true;
                    break;
                }
            }
        }
        w.set_los_visible(police_near);
        if police_near {
            w.set_evade_timer(WANTED_EVADE_SECONDS);
        } else {
            let next_ev: f32 = (w.get_evade_timer() - dt).max(0.0);
            w.set_evade_timer(next_ev);
            if next_ev <= 0.0 {
                let next_s: u8 = stars.saturating_sub(1);
                w.set_stars(next_s);
                w.set_heat(next_s as f32 * 100.0);
                w.set_evade_timer(if next_s > 0 {
                    WANTED_EVADE_SECONDS
                } else {
                    0.0
                });
            }
        }
        let next_cd: f32 = (w.get_spawn_cooldown() - dt).max(0.0);
        w.set_spawn_cooldown(next_cd);
        let desired_units: usize = match stars {
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            _ => 5,
        };
        if next_cd <= 0.0 && vehicles.active_police_count() < desired_units {
            let angle: f32 = (w.get_total_crimes() as f32 * 1.7 + player_pos[0] * 0.03) % TAU;
            let sx: f32 = (player_pos[0] + angle.sin() * 78.0)
                .clamp(-CITY_HALF_EXTENT + 28.0, OCEAN_START_X - 28.0);
            let sz: f32 = (player_pos[2] + angle.cos() * 78.0)
                .clamp(-CITY_HALF_EXTENT + 28.0, CITY_HALF_EXTENT - 28.0);
            let ([rx, rz], _): ([f32; 2], bool) = city.resolve_circle_collision(sx, sz, 3.0, 0.2);
            let heading: f32 = (player_pos[0] - rx).atan2(player_pos[2] - rz);
            let unit_kind: VehicleKind = if stars >= 4 {
                VehicleKind::Suv
            } else {
                VehicleKind::Police
            };
            let _idx: usize = vehicles.spawn_vehicle(
                unit_kind,
                VehicleRole::PolicePursuit,
                [rx, 0.1, rz],
                heading,
            );
            w.set_spawn_cooldown(POLICE_SPAWN_INTERVAL);
        }
        if stars >= 4 && vehicles.active_police_heli_count() < 1 {
            let hx: f32 =
                (player_pos[0] - 85.0).clamp(-CITY_HALF_EXTENT + 40.0, CITY_HALF_EXTENT - 40.0);
            let hz: f32 =
                (player_pos[2] - 85.0).clamp(-CITY_HALF_EXTENT + 40.0, CITY_HALF_EXTENT - 40.0);
            let _hidx: usize = vehicles.spawn_vehicle(
                VehicleKind::Helicopter,
                VehicleRole::PolicePursuit,
                [hx, 45.0, hz],
                0.0,
            );
        }
        sys.set_wanted(w);
    }
    let active_stars: u8 = sys.get_wanted().get_stars();
    for p in sys.get_mut_peds().iter_mut() {
        let mut pos: [f32; 3] = p.get_pos();
        let mut vel: [f32; 3] = p.get_vel();
        if p.get_ragdoll_timer() > 0.0 {
            let next_rt: f32 = (p.get_ragdoll_timer() - dt).max(0.0);
            p.set_ragdoll_timer(next_rt);
            vel[1] -= GRAVITY_ACCEL * dt;
            pos[0] = (pos[0] + vel[0] * dt).clamp(-CITY_HALF_EXTENT + 16.0, OCEAN_START_X - 8.0);
            pos[1] += vel[1] * dt;
            pos[2] =
                (pos[2] + vel[2] * dt).clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
            let gy: f32 = city.ground_height_at(pos[0], pos[2]);
            if pos[1] <= gy {
                pos[1] = gy;
                vel[1] = 0.0;
                vel[0] *= (1.0 - dt * 5.0).max(0.0);
                vel[2] *= (1.0 - dt * 5.0).max(0.0);
            }
            p.set_pos(pos);
            p.set_vel(vel);
            continue;
        }
        if !p.get_alive() {
            continue;
        }
        let dx: f32 = player_pos[0] - pos[0];
        let dz: f32 = player_pos[2] - pos[2];
        let dist: f32 = (dx * dx + dz * dz).sqrt();
        if p.get_role() == PedRole::Civilian && dist > NPC_REANCHOR_DIST {
            let ang: f32 = (p.get_id() as f32 * 2.399) % TAU;
            let rad: f32 = 55.0 + (p.get_id() % 8) as f32 * 14.0;
            let nx: f32 = (player_pos[0] + ang.cos() * rad)
                .clamp(-CITY_HALF_EXTENT + 24.0, OCEAN_START_X - 18.0);
            let nz: f32 = (player_pos[2] + ang.sin() * rad)
                .clamp(-CITY_HALF_EXTENT + 24.0, CITY_HALF_EXTENT - 24.0);
            let ([rx, rz], _): ([f32; 2], bool) = city.resolve_circle_collision(nx, nz, 0.65, 0.25);
            let gy: f32 = city.ground_height_at(rx, rz);
            p.set_pos([rx, gy, rz]);
            p.set_fleeing(false);
            continue;
        }
        let speed: f32 = match p.get_role() {
            PedRole::Civilian => {
                if gunfire_recent && dist < 34.0 {
                    p.set_fleeing(true);
                }
                if p.get_fleeing() && dist < 58.0 {
                    let away_yaw: f32 = (-dx).atan2(-dz);
                    p.set_yaw(away_yaw);
                    PED_FLEE_SPEED
                } else {
                    p.set_fleeing(false);
                    PED_WALK_SPEED
                }
            }
            PedRole::Officer => {
                if active_stars > 0 {
                    p.set_yaw(dx.atan2(dz));
                    if active_stars >= 2 && dist < 26.0 {
                        let sc: f32 = p.get_shoot_cooldown() - dt;
                        if sc <= 0.0 {
                            incoming_damage += 4.0 + active_stars as f32 * 0.8;
                            p.set_shoot_cooldown(0.95);
                        } else {
                            p.set_shoot_cooldown(sc);
                        }
                        if dist > 10.0 {
                            PED_OFFICER_SPEED * 0.65
                        } else {
                            0.0
                        }
                    } else {
                        PED_OFFICER_SPEED
                    }
                } else {
                    PED_WALK_SPEED
                }
            }
            PedRole::BountyTarget => {
                p.set_yaw(dx.atan2(dz));
                if dist < 28.0 {
                    let sc: f32 = p.get_shoot_cooldown() - dt;
                    if sc <= 0.0 {
                        incoming_damage += 6.0;
                        p.set_shoot_cooldown(0.85);
                    } else {
                        p.set_shoot_cooldown(sc);
                    }
                    if dist > 12.0 {
                        PED_OFFICER_SPEED * 0.7
                    } else {
                        0.0
                    }
                } else {
                    0.0
                }
            }
        };
        let vx: f32 = p.get_yaw().sin() * speed;
        let vz: f32 = p.get_yaw().cos() * speed;
        pos[0] = (pos[0] + vx * dt).clamp(-CITY_HALF_EXTENT + 16.0, OCEAN_START_X - 10.0);
        pos[2] = (pos[2] + vz * dt).clamp(-CITY_HALF_EXTENT + 16.0, CITY_HALF_EXTENT - 16.0);
        let ([mut rx, mut rz], hit_bldg): ([f32; 2], bool) =
            city.resolve_circle_collision(pos[0], pos[2], 0.55, pos[1]);
        let ([vx_r, vz_r], hit_veh): ([f32; 2], bool) =
            vehicles.resolve_foot_collision(rx, rz, 0.45, pos[1]);
        if hit_veh {
            let ([cx2, cz2], _): ([f32; 2], bool) =
                city.resolve_circle_collision(vx_r, vz_r, 0.55, pos[1]);
            rx = cx2;
            rz = cz2;
        } else {
            rx = vx_r;
            rz = vz_r;
        }
        pos[0] = rx;
        pos[2] = rz;
        if hit_bldg || hit_veh {
            p.set_yaw(p.get_yaw() + FRAC_PI_2);
        }
        pos[1] = city.ground_height_at(pos[0], pos[2]);
        p.set_pos(pos);
        p.set_vel([vx, 0.0, vz]);
        p.set_walk_phase(p.get_walk_phase() + dt * speed * 2.2);
    }
    incoming_damage
}
