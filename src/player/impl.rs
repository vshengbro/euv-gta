use super::*;

impl Protagonist {
    /// Returns the full character name for lobby and HUD display.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Protagonist display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Michael => PROTAGONIST_MICHAEL_NAME,
            Self::Franklin => PROTAGONIST_FRANKLIN_NAME,
            Self::Trevor => PROTAGONIST_TREVOR_NAME,
        }
    }

    /// Returns the name of this protagonist's signature special ability.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Special ability label.
    pub fn ability_name(self) -> &'static str {
        match self {
            Self::Michael => ABILITY_MICHAEL_NAME,
            Self::Franklin => ABILITY_FRANKLIN_NAME,
            Self::Trevor => ABILITY_TREVOR_NAME,
        }
    }

    /// Returns the character's signature jacket/shirt RGBA color for articulated 3D rendering.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Jacket RGBA color.
    pub fn jacket_color(self) -> [f32; 4] {
        match self {
            Self::Michael => [0.16, 0.21, 0.27, 1.0],
            Self::Franklin => [0.22, 0.29, 0.23, 1.0],
            Self::Trevor => [0.46, 0.35, 0.26, 1.0],
        }
    }

    /// Returns the character's signature HUD accent color.
    ///
    /// # Returns
    ///
    /// - `Color` - UI accent color.
    pub fn accent_color(self) -> Color {
        match self {
            Self::Michael => Color::rgb(154, 188, 216),
            Self::Franklin => Color::rgb(146, 202, 162),
            Self::Trevor => Color::rgb(255, 210, 122),
        }
    }

    /// Returns the next protagonist in the switch rotation.
    ///
    /// # Returns
    ///
    /// - `Self` - Next protagonist.
    pub fn next(self) -> Self {
        match self {
            Self::Michael => Self::Franklin,
            Self::Franklin => Self::Trevor,
            Self::Trevor => Self::Michael,
        }
    }

    /// Returns baseline RPG skills tailored to this protagonist.
    ///
    /// # Returns
    ///
    /// - `PlayerSkills` - Starting skill profile.
    pub fn base_skills(self) -> PlayerSkills {
        match self {
            Self::Michael => PlayerSkills {
                stamina: 55.0,
                driving: 62.0,
                shooting: 88.0,
                flying: 48.0,
                strength: 45.0,
            },
            Self::Franklin => PlayerSkills {
                stamina: 74.0,
                driving: 92.0,
                shooting: 60.0,
                flying: 42.0,
                strength: 64.0,
            },
            Self::Trevor => PlayerSkills {
                stamina: 66.0,
                driving: 68.0,
                shooting: 78.0,
                flying: 90.0,
                strength: 86.0,
            },
        }
    }
}

impl PlayerProfile {
    /// Creates a new player profile for the selected protagonist.
    ///
    /// # Arguments
    ///
    /// - `Protagonist` - Selected starting protagonist.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized player profile.
    pub fn create(protagonist: Protagonist) -> Self {
        Self {
            protagonist,
            stamina: MAX_STAMINA,
            special_meter: MAX_SPECIAL_METER,
            special_active: false,
            skills: protagonist.base_skills(),
            kill_streak: 0,
            combo_count: 0,
            combo_timer: 0.0,
            reputation: 0,
            stunt_count: 0,
            drift_combo_cash: 0,
            hitmarker_timer: 0.0,
            hitmarker_crit: false,
            damage_flash: 0.0,
            busted_progress: 0.0,
            wasted_count: 0,
            busted_count: 0,
            walk_cycle: 0.0,
        }
    }

    /// Switches to another protagonist while preserving accumulated combo and reputation progress.
    ///
    /// # Arguments
    ///
    /// - `Protagonist` - New protagonist to assume.
    pub fn switch_protagonist(&mut self, next: Protagonist) {
        self.set_protagonist(next);
        self.set_special_active(false);
        self.set_special_meter(MAX_SPECIAL_METER);
        self.set_stamina(MAX_STAMINA);
        self.set_skills(next.base_skills());
    }

    /// Toggles the active protagonist's signature special ability when enough meter is charged.
    pub fn toggle_special(&mut self) {
        if self.get_special_active() {
            self.set_special_active(false);
        } else if self.get_special_meter() >= 18.0 {
            self.set_special_active(true);
        }
    }

    /// Registers a flow-state combo action, recharging special ability and returning the reward multiplier.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` for a critical headshot or high-skill stunt that boosts combo faster.
    ///
    /// # Returns
    ///
    /// - `u32` - Active cash reward multiplier (`1..=8`).
    pub fn register_combo_action(&mut self, critical: bool) -> u32 {
        let inc: u32 = if critical { 2 } else { 1 };
        let next_combo: u32 = self.get_combo_count().saturating_add(inc).min(99);
        self.set_combo_count(next_combo);
        self.set_combo_timer(COMBO_WINDOW_SECONDS);
        let charge: f32 = if critical { 14.0 } else { 6.5 };
        self.set_special_meter((self.get_special_meter() + charge).min(MAX_SPECIAL_METER));
        self.combo_multiplier()
    }

    /// Returns the active behavioral flow-state reward multiplier (`1x` to `8x`).
    ///
    /// # Returns
    ///
    /// - `u32` - Current combo multiplier.
    pub fn combo_multiplier(&self) -> u32 {
        let c: u32 = self.get_combo_count();
        if c >= 12 {
            8
        } else if c >= 7 {
            5
        } else if c >= 4 {
            3
        } else if c >= 2 {
            2
        } else {
            1
        }
    }

    /// Adjusts the player's urban sociology street reputation within `[-100, +100]`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Signed reputation delta (positive for pro-social acts, negative for crimes).
    pub fn adjust_reputation(&mut self, delta: i32) {
        let next: i32 = (self.get_reputation() + delta).clamp(MIN_REPUTATION, MAX_REPUTATION);
        self.set_reputation(next);
    }

    /// Returns the sociological street identity tier title for the player's current reputation.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Social identity tier name.
    pub fn reputation_title(&self) -> &'static str {
        let r: i32 = self.get_reputation();
        if r >= 60 {
            REP_TIER_LEGEND
        } else if r >= 20 {
            REP_TIER_PROTECTOR
        } else if r <= -60 {
            REP_TIER_KINGPIN
        } else if r <= -20 {
            REP_TIER_OUTLAW
        } else {
            REP_TIER_OUTSIDER
        }
    }

    /// Returns the sociological crime-heat multiplier based on witness trust vs. notoriety.
    ///
    /// # Returns
    ///
    /// - `f32` - Crime heat scaling factor (`0.75` for trusted heroes, `1.35` for infamous outlaws).
    pub fn crime_heat_multiplier(&self) -> f32 {
        let r: i32 = self.get_reputation();
        if r >= 25 {
            0.75
        } else if r <= -25 {
            1.35
        } else {
            1.0
        }
    }

    /// Returns the active simulation time-dilation multiplier (`< 1.0` during Michael/Franklin slow-mo).
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the player is currently driving a vehicle.
    ///
    /// # Returns
    ///
    /// - `f32` - Simulation time scale multiplier.
    pub fn time_scale(&self, in_vehicle: bool) -> f32 {
        if !self.get_special_active() {
            return 1.0;
        }
        match self.get_protagonist() {
            Protagonist::Michael => 0.45,
            Protagonist::Franklin => {
                if in_vehicle {
                    0.52
                } else {
                    0.78
                }
            }
            Protagonist::Trevor => 1.0,
        }
    }

    /// Returns the active weapon damage multiplier (2.0x during Trevor's Rampage).
    ///
    /// # Returns
    ///
    /// - `f32` - Outgoing weapon damage multiplier.
    pub fn weapon_damage_multiplier(&self) -> f32 {
        if self.get_special_active() && self.get_protagonist() == Protagonist::Trevor {
            2.0
        } else {
            1.0 + self.get_skills().get_shooting() * 0.0025
        }
    }

    /// Returns the incoming damage multiplier (0.5x during Trevor's Rampage).
    ///
    /// # Returns
    ///
    /// - `f32` - Incoming damage scale factor.
    pub fn incoming_damage_multiplier(&self) -> f32 {
        if self.get_special_active() && self.get_protagonist() == Protagonist::Trevor {
            0.5
        } else {
            1.0
        }
    }

    /// Advances stamina, special meter, combo window, hitmarker/damage timers, and skill progression.
    ///
    /// # Arguments
    ///
    /// - `f32` - Unscaled real-time delta in seconds.
    /// - `bool` - Whether the player is currently sprinting on foot.
    /// - `bool` - Whether the player is moving on foot.
    pub fn tick_timers(&mut self, real_dt: f32, sprinting: bool, moving_on_foot: bool) {
        if self.get_hitmarker_timer() > 0.0 {
            let next_hm: f32 = (self.get_hitmarker_timer() - real_dt).max(0.0);
            self.set_hitmarker_timer(next_hm);
            if next_hm <= 0.0 {
                self.set_hitmarker_crit(false);
            }
        }
        if self.get_combo_timer() > 0.0 {
            let next_ct: f32 = (self.get_combo_timer() - real_dt).max(0.0);
            self.set_combo_timer(next_ct);
            if next_ct <= 0.0 {
                self.set_combo_count(0);
            }
        }
        if self.get_damage_flash() > 0.0 {
            self.set_damage_flash((self.get_damage_flash() - real_dt * 2.2).max(0.0));
        }
        if self.get_special_active() {
            let next_m: f32 = (self.get_special_meter() - real_dt * 18.0).max(0.0);
            self.set_special_meter(next_m);
            if next_m <= 0.1 {
                self.set_special_active(false);
            }
        } else {
            self.set_special_meter(
                (self.get_special_meter() + real_dt * 4.5).min(MAX_SPECIAL_METER),
            );
        }
        if sprinting {
            let drain: f32 = 16.0 - self.get_skills().get_stamina() * 0.07;
            self.set_stamina((self.get_stamina() - real_dt * drain.max(6.0)).max(0.0));
            let mut sk: PlayerSkills = self.get_skills();
            sk.set_stamina((sk.get_stamina() + real_dt * 0.8).min(100.0));
            self.set_skills(sk);
        } else {
            self.set_stamina((self.get_stamina() + real_dt * 18.0).min(MAX_STAMINA));
        }
        if moving_on_foot {
            let rate: f32 = if sprinting { 11.5 } else { 7.5 };
            self.set_walk_cycle((self.get_walk_cycle() + real_dt * rate).rem_euclid(TAU));
        }
    }
}
