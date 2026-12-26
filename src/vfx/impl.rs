use super::*;

/// Inherent implementation of [`VfxSystem`].
impl VfxSystem {
    /// Advances the internal deterministic PRNG and returns a value in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed unit pseudo-random number.
    fn next_rand(&mut self) -> f32 {
        let mut s: u32 = self.get_seed().wrapping_add(1);
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.set_seed(s);
        (s as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Pushes a particle into the bounded pool, evicting the oldest if at capacity.
    ///
    /// # Arguments
    ///
    /// - `Particle` - Particle to append.
    fn push_particle(&mut self, p: Particle) {
        if self.get_particles().len() >= MAX_VFX_PARTICLES {
            let _: Particle = self.get_mut_particles().remove(0);
        }
        self.get_mut_particles().push(p);
    }

    /// Spawns a grounded explosion fireball burst and activates the dynamic explosion point light.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space explosion center.
    pub fn spawn_explosion(&mut self, pos: [f32; 3]) {
        self.set_explosion_flash(0.75);
        self.set_explosion_pos([pos[0], pos[1] + 2.2, pos[2]]);
        for i in 0..24_usize {
            let rx: f32 = self.next_rand() * 9.0;
            let ry: f32 = 3.0 + self.next_rand().abs() * 11.0;
            let rz: f32 = self.next_rand() * 9.0;
            let color: [f32; 3] = if i % 3 == 0 {
                [1.0, 0.84, 0.44]
            } else if i % 3 == 1 {
                [0.92, 0.36, 0.08]
            } else {
                [0.18, 0.17, 0.17]
            };
            self.push_particle(Particle::new(
                [pos[0], pos[1] + 0.8, pos[2]],
                [rx, ry, rz],
                0.0,
                0.65 + (i % 5) as f32 * 0.14,
                0.75 + (i % 4) as f32 * 0.28,
                color,
                ParticleKind::ExplosionFire,
            ));
        }
    }

    /// Spawns rising dark engine smoke or incandescent amber hood flames on damaged vehicles.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Hood world position.
    /// - `bool` - `true` for active fire flames, `false` for dark engine smoke.
    pub fn spawn_engine_damage(&mut self, pos: [f32; 3], burning: bool) {
        let rx: f32 = self.next_rand() * 0.7;
        let rz: f32 = self.next_rand() * 0.7;
        let color: [f32; 3] = if burning {
            [0.94, 0.40, 0.10]
        } else {
            [0.24, 0.24, 0.25]
        };
        let kind: ParticleKind = if burning {
            ParticleKind::ExplosionFire
        } else {
            ParticleKind::TireSmoke
        };
        self.push_particle(Particle::new(
            [pos[0], pos[1] + 1.0, pos[2]],
            [rx, if burning { 3.2 } else { 2.0 }, rz],
            0.0,
            if burning { 0.36 } else { 0.62 },
            if burning { 0.42 } else { 0.50 },
            color,
            kind,
        ));
    }

    /// Spawns billowing neutral-gray tire smoke behind a drifting vehicle.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Rear tire world position.
    pub fn spawn_tire_smoke(&mut self, pos: [f32; 3]) {
        let rx: f32 = self.next_rand() * 1.4;
        let rz: f32 = self.next_rand() * 1.4;
        self.push_particle(Particle::new(
            [pos[0], pos[1] + 0.3, pos[2]],
            [rx, 1.4, rz],
            0.0,
            0.55,
            0.55,
            [0.78, 0.77, 0.75],
            ParticleKind::TireSmoke,
        ));
    }

    /// Spawns realistic incandescent warm-amber exhaust flames behind a boosting vehicle.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Exhaust world position.
    /// - `[f32; 3]` - Rearward exhaust velocity vector.
    pub fn spawn_nitro_flame(&mut self, pos: [f32; 3], back_vel: [f32; 3]) {
        let rx: f32 = self.next_rand() * 0.6;
        let rz: f32 = self.next_rand() * 0.6;
        self.push_particle(Particle::new(
            [pos[0], pos[1] + 0.45, pos[2]],
            [back_vel[0] + rx, 0.4, back_vel[2] + rz],
            0.0,
            0.22,
            0.38,
            [1.0, 0.76, 0.38],
            ParticleKind::NitroFlame,
        ));
    }

    /// Spawns incandescent amber sparks on vehicle impact or gunfire hit.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Impact world position.
    pub fn spawn_sparks(&mut self, pos: [f32; 3]) {
        for _ in 0..8_usize {
            let rx: f32 = self.next_rand() * 7.5;
            let ry: f32 = 2.4 + self.next_rand().abs() * 6.5;
            let rz: f32 = self.next_rand() * 7.5;
            self.push_particle(Particle::new(
                pos,
                [rx, ry, rz],
                0.0,
                0.38,
                0.20,
                [0.96, 0.76, 0.34],
                ParticleKind::Spark,
            ));
        }
    }

    /// Spawns a kinetic impact burst with grounded crimson and incandescent amber sparks.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - World-space hit position.
    /// - `bool` - `true` for a critical headshot or lethal finisher burst.
    pub fn spawn_impact_burst(&mut self, pos: [f32; 3], critical: bool) {
        let count: usize = if critical { 16 } else { 10 };
        for i in 0..count {
            let spread: f32 = if critical { 10.5 } else { 6.8 };
            let rx: f32 = self.next_rand() * spread;
            let ry: f32 = 2.2 + self.next_rand().abs() * (if critical { 8.5 } else { 5.2 });
            let rz: f32 = self.next_rand() * spread;
            let col: [f32; 3] = if critical && i % 2 == 0 {
                [0.98, 0.80, 0.34]
            } else if i % 3 == 0 {
                [0.72, 0.16, 0.10]
            } else {
                [0.88, 0.50, 0.16]
            };
            self.push_particle(Particle::new(
                pos,
                [rx, ry, rz],
                0.0,
                if critical { 0.48 } else { 0.34 },
                if critical { 0.28 } else { 0.19 },
                col,
                ParticleKind::Spark,
            ));
        }
    }

    /// Spawns directional muzzle-flash sparks at the weapon barrel when discharging a firearm.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Weapon muzzle world position.
    /// - `[f32; 3]` - Normalized firing direction vector.
    pub fn spawn_muzzle_flash(&mut self, pos: [f32; 3], dir: [f32; 3]) {
        for _ in 0..4_usize {
            let vx: f32 = dir[0] * 14.0 + self.next_rand() * 3.5;
            let vy: f32 = dir[1] * 14.0 + self.next_rand() * 2.5 + 1.0;
            let vz: f32 = dir[2] * 14.0 + self.next_rand() * 3.5;
            self.push_particle(Particle::new(
                pos,
                [vx, vy, vz],
                0.0,
                0.12,
                0.24,
                [1.0, 0.86, 0.48],
                ParticleKind::ExplosionFire,
            ));
        }
    }

    /// Spawns a natural misty white-slate pressurized water spray fountain burst from a broken fire hydrant.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Hydrant base world position.
    pub fn spawn_hydrant_geyser(&mut self, pos: [f32; 3]) {
        for i in 0..14_usize {
            let rx: f32 = self.next_rand() * 1.8;
            let ry: f32 = 8.5 + self.next_rand().abs() * 6.5;
            let rz: f32 = self.next_rand() * 1.8;
            let color: [f32; 3] = if i % 2 == 0 {
                [0.82, 0.86, 0.90]
            } else {
                [0.66, 0.73, 0.80]
            };
            self.push_particle(Particle::new(
                [pos[0], pos[1] + 0.55, pos[2]],
                [rx, ry, rz],
                0.0,
                0.72 + (i % 4) as f32 * 0.14,
                0.30 + (i % 3) as f32 * 0.10,
                color,
                ParticleKind::WaterSpray,
            ));
        }
    }

    /// Spawns a rising dark neutral soot smoke plume above burning wrecks or detonated fuel barrels.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Smoke emitter world position.
    pub fn spawn_smoke_plume(&mut self, pos: [f32; 3]) {
        for i in 0..8_usize {
            let rx: f32 = self.next_rand() * 1.3;
            let ry: f32 = 2.4 + self.next_rand().abs() * 2.8;
            let rz: f32 = self.next_rand() * 1.3;
            let color: [f32; 3] = if i % 2 == 0 {
                [0.16, 0.16, 0.17]
            } else {
                [0.28, 0.28, 0.29]
            };
            self.push_particle(Particle::new(
                [pos[0], pos[1] + 0.9, pos[2]],
                [rx, ry, rz],
                0.0,
                0.95 + (i % 4) as f32 * 0.18,
                0.68 + (i % 3) as f32 * 0.20,
                color,
                ParticleKind::TireSmoke,
            ));
        }
    }

    /// Advances all particles and decays dynamic flash timers.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta time in seconds.
    pub fn step(&mut self, dt: f32) {
        self.set_explosion_flash((self.get_explosion_flash() - dt).max(0.0));
        self.set_damage_flash((self.get_damage_flash() - dt * 2.2).max(0.0));
        let mut next: Vec<Particle> = Vec::with_capacity(self.get_particles().len());
        for mut p in self.get_particles().iter().copied() {
            let age: f32 = p.get_age() + dt;
            if age >= p.get_lifetime() {
                continue;
            }
            p.set_age(age);
            let mut pos: [f32; 3] = p.get_pos();
            let mut vel: [f32; 3] = p.get_vel();
            pos[0] += vel[0] * dt;
            pos[1] += vel[1] * dt;
            pos[2] += vel[2] * dt;
            if p.get_kind() == ParticleKind::Spark {
                vel[1] -= 16.0 * dt;
            } else if p.get_kind() == ParticleKind::WaterSpray {
                vel[1] -= 18.0 * dt;
                vel[0] *= (1.0 - dt * 0.8).max(0.0);
                vel[2] *= (1.0 - dt * 0.8).max(0.0);
            } else {
                vel[0] *= (1.0 - dt * 1.8).max(0.0);
                vel[2] *= (1.0 - dt * 1.8).max(0.0);
            }
            p.set_pos(pos);
            p.set_vel(vel);
            next.push(p);
        }
        self.set_particles(next);
    }
}
