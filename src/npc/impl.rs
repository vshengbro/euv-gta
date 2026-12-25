use super::*;

/// Inherent implementation of [`NpcSystem`].
impl NpcSystem {
    /// Spawns the initial sidewalk civilian crowd across Vice Coast.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - Generated city layout.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated [`NpcSystem`].
    pub fn spawn_crowd(city: &CityWorld) -> Self {
        build_initial_crowd(city)
    }

    /// Adds crime heat to the Wanted state and escalates stars up to 5.
    ///
    /// # Arguments
    ///
    /// - `f32` - Crime heat delta (`100.0` per star).
    pub fn add_crime_heat(&mut self, delta: f32) {
        let mut w: WantedState = self.get_wanted();
        let next_heat: f32 = (w.get_heat() + delta).clamp(0.0, 500.0);
        let next_stars: u8 = ((next_heat / 100.0).ceil() as u8).min(MAX_WANTED_STARS);
        w.set_heat(next_heat);
        w.set_stars(next_stars.max(w.get_stars()));
        w.set_evade_timer(WANTED_EVADE_SECONDS);
        w.set_los_visible(true);
        w.set_total_crimes(w.get_total_crimes() + 1);
        self.set_wanted(w);
    }

    /// Explicitly sets the Wanted star rating (`0..=5`) via slash command or mission trigger.
    ///
    /// # Arguments
    ///
    /// - `u8` - Target star count.
    pub fn set_wanted_stars(&mut self, stars: u8) {
        let clamped: u8 = stars.min(MAX_WANTED_STARS);
        let mut w: WantedState = self.get_wanted();
        w.set_stars(clamped);
        w.set_heat(clamped as f32 * 100.0);
        w.set_evade_timer(if clamped > 0 {
            WANTED_EVADE_SECONDS
        } else {
            0.0
        });
        w.set_los_visible(clamped > 0);
        if clamped == 0 {
            w.set_roadblock_cooldown(0.0);
        }
        self.set_wanted(w);
    }

    /// Instantly clears all Wanted stars (Pay 'n' Spray or successful getaway).
    pub fn clear_wanted(&mut self) {
        self.set_wanted_stars(0);
    }

    /// Spawns a high-value mission bounty target at `pos` and returns its pedestrian ID.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Spawn world position.
    ///
    /// # Returns
    ///
    /// - `u32` - Spawned bounty pedestrian ID.
    pub fn spawn_bounty(&mut self, pos: [f32; 3]) -> u32 {
        let id: u32 = self.get_next_id();
        self.set_next_id(id + 1);
        self.get_mut_peds().push(Pedestrian {
            id,
            role: PedRole::BountyTarget,
            pos,
            vel: [0.0, 0.0, 0.0],
            yaw: 0.0,
            health: 160.0,
            alive: true,
            fleeing: false,
            ragdoll_timer: 0.0,
            walk_phase: 0.0,
            shirt_color: [0.95, 0.18, 0.22],
            shoot_cooldown: 0.5,
        });
        id
    }

    /// Spawns a squad of armed Syndicate raiders around `center` for the Rampage mission.
    ///
    /// # Arguments
    ///
    /// - `&CityWorld` - City collision and ground elevation world.
    /// - `[f32; 3]` - Ring center position for the raider encounter.
    /// - `usize` - Number of Syndicate raiders to spawn.
    pub fn spawn_rampage_raiders(&mut self, city: &CityWorld, center: [f32; 3], count: usize) {
        let total: usize = count.max(1);
        for i in 0..count {
            let ang: f32 = (i as f32 / total as f32) * TAU;
            let rad: f32 = 18.0 + (i % 3) as f32 * 8.0;
            let tx: f32 =
                (center[0] + ang.cos() * rad).clamp(-CITY_HALF_EXTENT + 20.0, OCEAN_START_X - 20.0);
            let tz: f32 = (center[2] + ang.sin() * rad)
                .clamp(-CITY_HALF_EXTENT + 20.0, CITY_HALF_EXTENT - 20.0);
            let ([rx, rz], _): ([f32; 2], bool) = city.resolve_circle_collision(tx, tz, 0.65, 0.25);
            let gy: f32 = city.ground_height_at(rx, rz);
            let id: u32 = self.get_next_id();
            self.set_next_id(id + 1);
            let yaw: f32 = (center[0] - rx).atan2(center[2] - rz);
            self.get_mut_peds().push(Pedestrian {
                id,
                role: PedRole::Raider,
                pos: [rx, gy, rz],
                vel: [0.0, 0.0, 0.0],
                yaw,
                health: RAIDER_HEALTH,
                alive: true,
                fleeing: false,
                ragdoll_timer: 0.0,
                walk_phase: i as f32 * 0.5,
                shirt_color: [0.80, 0.12, 0.18],
                shoot_cooldown: 0.55 + (i % 3) as f32 * 0.15,
            });
        }
    }

    /// Applies damage to a pedestrian by index, returning `(killed, is_mission_hostile)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Pedestrian index.
    /// - `f32` - Damage points.
    ///
    /// # Returns
    ///
    /// - `(bool, bool)` - `(newly_killed, was_bounty_or_raider_target)`.
    pub fn damage_ped(&mut self, idx: usize, amount: f32) -> (bool, bool) {
        if let Some(p) = self.get_mut_peds().get_mut(idx) {
            if !p.get_alive() {
                return (false, false);
            }
            let nh: f32 = (p.get_health() - amount).max(0.0);
            p.set_health(nh);
            p.set_fleeing(p.get_role() == PedRole::Civilian);
            if nh <= 0.0 {
                p.set_alive(false);
                let hostile: bool = matches!(p.get_role(), PedRole::BountyTarget | PedRole::Raider);
                return (true, hostile);
            }
        }
        (false, false)
    }

    /// Applies a physical vehicle impact knockback impulse to a pedestrian.
    ///
    /// # Arguments
    ///
    /// - `usize` - Pedestrian index.
    /// - `[f32; 3]` - Launch velocity vector.
    /// - `f32` - Impact damage points.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the impact knocked out the pedestrian.
    pub fn knockback_ped(&mut self, idx: usize, launch_vel: [f32; 3], dmg: f32) -> bool {
        if let Some(p) = self.get_mut_peds().get_mut(idx) {
            if !p.get_alive() {
                return false;
            }
            p.set_vel(launch_vel);
            p.set_ragdoll_timer(1.2);
            p.set_fleeing(true);
            let nh: f32 = (p.get_health() - dmg).max(0.0);
            p.set_health(nh);
            if nh <= 0.0 {
                p.set_alive(false);
                return true;
            }
        }
        false
    }

    /// Computes the nearest active police officer, SWAT unit, or pursuit cruiser distance to `pos` for Busted checks.
    ///
    /// # Arguments
    ///
    /// - `&VehicleSystem` - World vehicle system.
    /// - `[f32; 3]` - Player position.
    ///
    /// # Returns
    ///
    /// - `f32` - Distance to the nearest active police unit in meters.
    pub fn nearest_police_distance(&self, vehicles: &VehicleSystem, pos: [f32; 3]) -> f32 {
        let mut best: f32 = f32::MAX;
        for v in vehicles.get_vehicles() {
            if !v.get_destroyed()
                && v.get_role() == VehicleRole::PolicePursuit
                && v.get_kind() != VehicleKind::Helicopter
            {
                let vp: [f32; 3] = v.get_pos();
                let d: f32 = ((vp[0] - pos[0]).powi(2) + (vp[2] - pos[2]).powi(2)).sqrt();
                best = best.min(d);
            }
        }
        for p in self.get_peds() {
            let is_law: bool = matches!(p.get_role(), PedRole::Officer | PedRole::Swat);
            if p.get_alive() && is_law {
                let pp: [f32; 3] = p.get_pos();
                let d: f32 = ((pp[0] - pos[0]).powi(2) + (pp[2] - pos[2]).powi(2)).sqrt();
                best = best.min(d);
            }
        }
        best
    }

    /// Advances all pedestrian AI, ragdoll physics, 1-5 star police dispatch, and Wanted cooldown.
    ///
    /// # Arguments
    ///
    /// - `f32` - Delta time in seconds.
    /// - `&CityWorld` - City collision world.
    /// - `&mut VehicleSystem` - Vehicle system for spawning police pursuit interceptors and helicopters.
    /// - `[f32; 3]` - Current player position.
    /// - `bool` - Whether gunfire occurred recently near the player.
    ///
    /// # Returns
    ///
    /// - `f32` - Total hostile gunshot damage dealt to the player this frame.
    pub fn step(
        &mut self,
        dt: f32,
        city: &CityWorld,
        vehicles: &mut VehicleSystem,
        player_pos: [f32; 3],
        gunfire_recent: bool,
    ) -> f32 {
        self.step_with_options(dt, city, vehicles, player_pos, (gunfire_recent, false, 0.0))
    }

    /// Advances pedestrian AI and escalating 1-5 star police response with cheat options and heading-aware roadblocks.
    ///
    /// # Arguments
    ///
    /// - `f32` - Delta time in seconds.
    /// - `&CityWorld` - City collision world.
    /// - `&mut VehicleSystem` - Vehicle system for spawning pursuit units, helicopters, and roadblocks.
    /// - `[f32; 3]` - Current player position.
    /// - `(bool, bool, f32)` - `(gunfire_recent, never_wanted, player_yaw)` tactical options tuple.
    ///
    /// # Returns
    ///
    /// - `f32` - Total hostile gunshot damage dealt to the player this frame.
    pub fn step_with_options(
        &mut self,
        dt: f32,
        city: &CityWorld,
        vehicles: &mut VehicleSystem,
        player_pos: [f32; 3],
        options: (bool, bool, f32),
    ) -> f32 {
        step_pedestrian_and_wanted(self, dt, city, vehicles, player_pos, options)
    }

    /// Counts how many living bounty targets remain in the city.
    ///
    /// # Returns
    ///
    /// - `usize` - Living bounty count.
    pub fn alive_bounty_count(&self) -> usize {
        self.get_peds()
            .iter()
            .filter(|p: &&Pedestrian| p.get_alive() && p.get_role() == PedRole::BountyTarget)
            .count()
    }

    /// Counts how many living Syndicate Rampage raiders remain in the city.
    ///
    /// # Returns
    ///
    /// - `usize` - Living raider count.
    pub fn alive_raider_count(&self) -> usize {
        self.get_peds()
            .iter()
            .filter(|p: &&Pedestrian| p.get_alive() && p.get_role() == PedRole::Raider)
            .count()
    }

    /// Counts how many living Vice PD SWAT tactical officers are currently deployed.
    ///
    /// # Returns
    ///
    /// - `usize` - Living SWAT officer count.
    pub fn alive_swat_count(&self) -> usize {
        self.get_peds()
            .iter()
            .filter(|p: &&Pedestrian| p.get_alive() && p.get_role() == PedRole::Swat)
            .count()
    }

    /// Finds the closest living citizen or officer within interaction distance and returns its HUD prompt.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Player world position.
    /// - `bool` - Whether the player is holding a firearm.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, &'static str)>` - Pedestrian index and contextual HUD prompt string.
    pub fn nearest_interactable(
        &self,
        player_pos: [f32; 3],
        armed: bool,
    ) -> Option<(usize, &'static str)> {
        let mut best: Option<(usize, f32, PedRole)> = None;
        for (i, p) in self.get_peds().iter().enumerate() {
            let skip: bool = !p.get_alive() || p.get_ragdoll_timer() > 0.0;
            let non_interact: bool = matches!(
                p.get_role(),
                PedRole::BountyTarget | PedRole::Raider | PedRole::Swat
            );
            if skip || non_interact {
                continue;
            }
            let pp: [f32; 3] = p.get_pos();
            let d: f32 = ((pp[0] - player_pos[0]).powi(2) + (pp[2] - player_pos[2]).powi(2)).sqrt();
            if d <= NPC_INTERACT_RADIUS {
                let closer: bool = match best {
                    Some((_, bd, _)) => d < bd,
                    None => true,
                };
                if closer {
                    best = Some((i, d, p.get_role()));
                }
            }
        }
        best.map(|(idx, _, role): (usize, f32, PedRole)| {
            let prompt: &'static str = match role {
                PedRole::Officer => PROMPT_NPC_OFFICER,
                _ if armed => PROMPT_NPC_ROB,
                _ => PROMPT_NPC_TALK,
            };
            (idx, prompt)
        })
    }

    /// Executes a contextual street interaction with the nearest citizen or officer.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Player world position.
    /// - `bool` - Whether the player is holding a firearm.
    ///
    /// # Returns
    ///
    /// - `Option<(&'static str, u32, f32, f32)>` - `(dialogue_toast, cash_bonus, heal_hp, crime_heat)`.
    pub fn interact_nearest(
        &mut self,
        player_pos: [f32; 3],
        armed: bool,
    ) -> Option<(&'static str, u32, f32, f32)> {
        let (idx, _): (usize, &'static str) = self.nearest_interactable(player_pos, armed)?;
        let ped: Pedestrian = self.get_peds()[idx];
        let pp: [f32; 3] = ped.get_pos();
        let face_yaw: f32 = (player_pos[0] - pp[0]).atan2(player_pos[2] - pp[2]);
        self.get_mut_peds()[idx].set_yaw(face_yaw);
        match ped.get_role() {
            PedRole::Officer => Some((NPC_DIALOG_OFFICER, 0, 0.0, 0.0)),
            PedRole::Civilian if armed => {
                self.get_mut_peds()[idx].set_fleeing(true);
                Some((NPC_DIALOG_ROB, NPC_ROB_CASH, 0.0, 105.0))
            }
            _ => match ped.get_id() % 3 {
                0 => Some((NPC_DIALOG_TIP, NPC_TIP_CASH, 0.0, 0.0)),
                1 => Some((NPC_DIALOG_SNACK, 0, 25.0, 0.0)),
                _ => Some((NPC_DIALOG_GREET, 0, 0.0, 0.0)),
            },
        }
    }
}
