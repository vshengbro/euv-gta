use super::*;

impl WeaponKind {
    /// Returns the human-readable HUD display name for this weapon.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Weapon name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fists => WEAPON_NAME_FISTS,
            Self::Pistol => WEAPON_NAME_PISTOL,
            Self::DesertEagle => WEAPON_NAME_DEAGLE,
            Self::Smg => WEAPON_NAME_SMG,
            Self::Rifle => WEAPON_NAME_RIFLE,
            Self::Ak47 => WEAPON_NAME_AK47,
            Self::Shotgun => WEAPON_NAME_SHOTGUN,
            Self::Spas12 => WEAPON_NAME_SPAS12,
            Self::Sniper => WEAPON_NAME_SNIPER,
            Self::Lmg => WEAPON_NAME_LMG,
            Self::Minigun => WEAPON_NAME_MINIGUN,
            Self::Rpg => WEAPON_NAME_RPG,
        }
    }

    /// Returns the magazine capacity for this weapon (`0` for melee fists).
    ///
    /// # Returns
    ///
    /// - `u16` - Magazine round count.
    pub fn mag_size(self) -> u16 {
        match self {
            Self::Fists => 0,
            Self::Pistol => 15,
            Self::DesertEagle => 7,
            Self::Smg => 30,
            Self::Rifle => 30,
            Self::Ak47 => 30,
            Self::Shotgun => 8,
            Self::Spas12 => 8,
            Self::Sniper => 5,
            Self::Lmg => 100,
            Self::Minigun => 250,
            Self::Rpg => 1,
        }
    }

    /// Returns the minimum delay between shots in seconds.
    ///
    /// # Returns
    ///
    /// - `f32` - Fire interval in seconds.
    pub fn fire_interval(self) -> f32 {
        match self {
            Self::Fists => 0.34,
            Self::Pistol => 0.20,
            Self::DesertEagle => 0.36,
            Self::Smg => 0.08,
            Self::Rifle => 0.10,
            Self::Ak47 => 0.12,
            Self::Shotgun => 0.62,
            Self::Spas12 => 0.34,
            Self::Sniper => 0.95,
            Self::Lmg => 0.09,
            Self::Minigun => 0.045,
            Self::Rpg => 1.15,
        }
    }

    /// Returns base per-projectile damage.
    ///
    /// # Returns
    ///
    /// - `f32` - Damage points.
    pub fn damage(self) -> f32 {
        match self {
            Self::Fists => 28.0,
            Self::Pistol => 34.0,
            Self::DesertEagle => 68.0,
            Self::Smg => 22.0,
            Self::Rifle => 34.0,
            Self::Ak47 => 42.0,
            Self::Shotgun => 24.0,
            Self::Spas12 => 22.0,
            Self::Sniper => 125.0,
            Self::Lmg => 36.0,
            Self::Minigun => 26.0,
            Self::Rpg => RPG_BLAST_DAMAGE,
        }
    }

    /// Returns projectile muzzle velocity in meters per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Muzzle speed in m/s.
    pub fn projectile_speed(self) -> f32 {
        match self {
            Self::Fists => 22.0,
            Self::Pistol => 115.0,
            Self::DesertEagle => 130.0,
            Self::Smg => 120.0,
            Self::Rifle => 155.0,
            Self::Ak47 => 148.0,
            Self::Shotgun | Self::Spas12 => 98.0,
            Self::Sniper => 240.0,
            Self::Lmg => 155.0,
            Self::Minigun => 170.0,
            Self::Rpg => 56.0,
        }
    }
}

impl Default for CombatSystem {
    /// Returns a freshly loaded default 12-weapon combat inventory with infinite reserve ammo.
    ///
    /// # Returns
    ///
    /// - `Self` - Loaded [`CombatSystem`].
    fn default() -> Self {
        Self::new_loaded()
    }
}

impl CombatSystem {
    /// Creates a fully equipped 12-weapon real-world GTA arsenal with infinite reserve ammunition.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`CombatSystem`].
    pub fn new_loaded() -> Self {
        let slots: [WeaponSlot; WEAPON_SLOT_COUNT] = [
            WeaponSlot::new(WeaponKind::Fists, 0, 0),
            WeaponSlot::new(
                WeaponKind::Pistol,
                WeaponKind::Pistol.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(
                WeaponKind::DesertEagle,
                WeaponKind::DesertEagle.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(WeaponKind::Smg, WeaponKind::Smg.mag_size(), INFINITE_AMMO),
            WeaponSlot::new(
                WeaponKind::Rifle,
                WeaponKind::Rifle.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(WeaponKind::Ak47, WeaponKind::Ak47.mag_size(), INFINITE_AMMO),
            WeaponSlot::new(
                WeaponKind::Shotgun,
                WeaponKind::Shotgun.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(
                WeaponKind::Spas12,
                WeaponKind::Spas12.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(
                WeaponKind::Sniper,
                WeaponKind::Sniper.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(WeaponKind::Lmg, WeaponKind::Lmg.mag_size(), INFINITE_AMMO),
            WeaponSlot::new(
                WeaponKind::Minigun,
                WeaponKind::Minigun.mag_size(),
                INFINITE_AMMO,
            ),
            WeaponSlot::new(WeaponKind::Rpg, WeaponKind::Rpg.mag_size(), INFINITE_AMMO),
        ];
        Self {
            slots,
            active_slot: 1,
            fire_cooldown: 0.0,
            muzzle_flash: 0.0,
            recoil_kick: 0.0,
            projectiles: Vec::with_capacity(96),
        }
    }

    /// Returns the currently equipped weapon slot.
    ///
    /// # Returns
    ///
    /// - `WeaponSlot` - Active weapon slot copy.
    pub fn active_weapon(&self) -> WeaponSlot {
        let idx: usize = self.get_active_slot().min(WEAPON_SLOT_COUNT - 1);
        self.get_slots()[idx]
    }

    /// Selects a weapon slot by `0..12` index.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target slot index.
    pub fn select_slot(&mut self, idx: usize) {
        if idx < WEAPON_SLOT_COUNT {
            self.set_active_slot(idx);
        }
    }

    /// Cycles the active weapon slot forward or backward across all 12 weapons.
    ///
    /// # Arguments
    ///
    /// - `i32` - Signed slot offset.
    pub fn cycle_slot(&mut self, delta: i32) {
        let cur: i32 = self.get_active_slot() as i32;
        let len: i32 = WEAPON_SLOT_COUNT as i32;
        let next: usize = (cur + delta).rem_euclid(len) as usize;
        self.set_active_slot(next);
    }

    /// Reloads the active weapon magazine to full capacity from infinite reserve ammunition.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if rounds were loaded into the magazine.
    pub fn reload(&mut self) -> bool {
        let idx: usize = self.get_active_slot().min(WEAPON_SLOT_COUNT - 1);
        let slot: WeaponSlot = self.get_slots()[idx];
        let cap: u16 = slot.get_kind().mag_size();
        if cap == 0 || slot.get_ammo_in_mag() >= cap {
            return false;
        }
        self.get_mut_slots()[idx].set_ammo_in_mag(cap);
        self.get_mut_slots()[idx].set_reserve_ammo(INFINITE_AMMO);
        self.set_fire_cooldown(0.32);
        true
    }

    /// Restocks all 12 weapon slots to full magazines and infinite reserve ammo.
    pub fn refill_all_ammo(&mut self) {
        for i in 0..WEAPON_SLOT_COUNT {
            let kind: WeaponKind = self.get_slots()[i].get_kind();
            let cap: u16 = kind.mag_size();
            self.get_mut_slots()[i].set_ammo_in_mag(cap);
            self.get_mut_slots()[i].set_reserve_ammo(if cap == 0 { 0 } else { INFINITE_AMMO });
        }
    }

    /// Attempts to fire the active weapon along `dir` from `origin` with seamless infinite-ammo auto-reload.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Muzzle world origin.
    /// - `[f32; 3]` - Normalized aim direction.
    ///
    /// # Returns
    ///
    /// - `Option<WeaponKind>` - Fired weapon kind if a shot was discharged.
    pub fn try_fire(&mut self, origin: [f32; 3], dir: [f32; 3]) -> Option<WeaponKind> {
        if self.get_fire_cooldown() > 0.0 {
            return None;
        }
        let idx: usize = self.get_active_slot().min(WEAPON_SLOT_COUNT - 1);
        let slot: WeaponSlot = self.get_slots()[idx];
        let kind: WeaponKind = slot.get_kind();
        if kind != WeaponKind::Fists {
            let mag: u16 = if slot.get_ammo_in_mag() == 0 {
                let cap: u16 = kind.mag_size();
                self.get_mut_slots()[idx].set_ammo_in_mag(cap);
                self.get_mut_slots()[idx].set_reserve_ammo(INFINITE_AMMO);
                cap
            } else {
                slot.get_ammo_in_mag()
            };
            self.get_mut_slots()[idx].set_ammo_in_mag(mag.saturating_sub(1));
            self.get_mut_slots()[idx].set_reserve_ammo(INFINITE_AMMO);
        }
        spawn_weapon_projectiles(self.get_mut_projectiles(), kind, origin, dir);
        self.set_fire_cooldown(kind.fire_interval());
        if kind != WeaponKind::Fists {
            self.set_muzzle_flash(0.08);
            self.set_recoil_kick(match kind {
                WeaponKind::Rpg => 0.14,
                WeaponKind::Shotgun | WeaponKind::Spas12 | WeaponKind::Sniper => 0.11,
                WeaponKind::DesertEagle => 0.09,
                _ => 0.04,
            });
        }
        Some(kind)
    }

    /// Advances firing cooldowns, muzzle flash timers, and all in-flight projectiles.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    /// - `&CityWorld` - City collision world for wall/ground impacts.
    ///
    /// # Returns
    ///
    /// - `Vec<ExplosionEvent>` - Explosions triggered by RPG impacts this frame.
    pub fn step_projectiles(&mut self, dt: f32, city: &CityWorld) -> Vec<ExplosionEvent> {
        self.set_fire_cooldown((self.get_fire_cooldown() - dt).max(0.0));
        self.set_muzzle_flash((self.get_muzzle_flash() - dt).max(0.0));
        self.set_recoil_kick((self.get_recoil_kick() - dt * 0.45).max(0.0));
        let mut explosions: Vec<ExplosionEvent> = Vec::new();
        let mut alive: Vec<Projectile> = Vec::with_capacity(self.get_projectiles().len());
        for mut proj in self.get_projectiles().iter().copied() {
            let next_ttl: f32 = proj.get_ttl() - dt;
            if next_ttl <= 0.0 {
                continue;
            }
            proj.set_ttl(next_ttl);
            let mut vel: [f32; 3] = proj.get_vel();
            if proj.get_explosive() {
                vel[1] -= GRAVITY_ROCKET * dt;
                proj.set_vel(vel);
            }
            let pos: [f32; 3] = proj.get_pos();
            let step: [f32; 3] = [vel[0] * dt, vel[1] * dt, vel[2] * dt];
            let dist: f32 = (step[0] * step[0] + step[1] * step[1] + step[2] * step[2]).sqrt();
            let next_pos: [f32; 3] = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
            let dir: [f32; 3] = if dist > 1e-5 {
                [step[0] / dist, step[1] / dist, step[2] / dist]
            } else {
                [0.0, 0.0, 1.0]
            };
            let hit_wall: bool = city.raycast_building(pos, dir, dist).is_some();
            let ground: f32 = city.ground_height_at(next_pos[0], next_pos[2]);
            let hit_ground: bool = next_pos[1] <= ground;
            if hit_wall || hit_ground {
                if proj.get_explosive() {
                    explosions.push(ExplosionEvent::new(
                        next_pos,
                        RPG_BLAST_RADIUS,
                        RPG_BLAST_DAMAGE,
                    ));
                }
                continue;
            }
            proj.set_pos(next_pos);
            alive.push(proj);
        }
        self.set_projectiles(alive);
        explosions
    }
}
