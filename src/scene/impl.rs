use super::*;

impl ViceScene {
    /// Constructs a complete playable 3072m Vice Coast world starting in the animated 3D Main Lobby.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, initializes in fast headless mode without OS audio/cursor lock.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ViceScene`].
    pub fn create(headless: bool) -> Self {
        let city: CityWorld = CityWorld::generate();
        let street_props: Vec<StreetProp> = city.get_initial_street_props().clone();
        let vehicles: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
        let npcs: NpcSystem = NpcSystem::spawn_crowd(&city);
        let renderer: GpuCityRenderer = GpuCityRenderer::create(&city, headless);
        Self {
            city,
            street_props,
            vehicles,
            npcs,
            combat: CombatSystem::new_loaded(),
            missions: MissionManager::default(),
            vfx: VfxSystem::default(),
            input_tracker: GtaInputTracker::create(headless),
            audio: AudioEngine::create(headless),
            renderer: Some(renderer),
            phase: GamePhase::Lobby,
            overlay_timer: 0.0,
            start_district: District::Downtown,
            profile: PlayerProfile::create(Protagonist::Franklin),
            player_pos: PLAYER_SPAWN_POS,
            player_vel: [0.0, 0.0, 0.0],
            player_yaw: 0.0,
            player_health: 100.0,
            player_armor: 100.0,
            cash: INITIAL_CASH,
            active_vehicle: None,
            time_of_day: INITIAL_TIME_OF_DAY,
            weather: WeatherKind::Clear,
            lightning_flash: 0.0,
            lightning_timer: 6.0,
            anim_time: 0.0,
            fps_smooth: 120.0,
            radio_on: false,
            radio_station: 0,
            radio_timer: 0.0,
            cam_look_cooldown: 0.0,
            parachuting: false,
            siren_timer: 0.0,
            gunfire_timer: 0.0,
            hit_stop_timer: 0.0,
            screen_shake: 0.0,
            fov_kick: 0.0,
            show_help: false,
            show_debug: false,
            console_open: false,
            console_text: String::new(),
            toast_text: TOAST_WELCOME.to_string(),
            toast_timer: 6.0,
            last_stats: RenderStats::new(0, 0, 0, 0),
            last_vp: [1280.0, 720.0],
            safe_area_signal: None,
            touch_move_active: false,
            touch_move_origin: [0.0, 0.0],
            touch_move_vec: [0.0, 0.0],
            touch_look_active: false,
            touch_look_last: [0.0, 0.0],
            touch_fire_down: false,
            touch_brake_down: false,
        }
    }

    /// Returns whether mobile touch/swipe HUD and controls should be active for the given viewport.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on mobile OS targets or compact phone/tablet widths (`< 920px`).
    pub fn is_mobile_controls(vp_w: f32) -> bool {
        cfg!(any(target_os = "ios", target_os = "android")) || vp_w < 920.0
    }

    /// Binds the live OS or browser safe-area signal so top HUD elements avoid system status bars.
    ///
    /// # Arguments
    ///
    /// - `Signal<SafeAreaInsets>` - Live signal from `App::safe_area_signal()`.
    pub fn bind_safe_area_signal(&mut self, sig: Signal<SafeAreaInsets>) {
        self.set_safe_area_signal(Some(sig));
    }

    /// Computes effective top safe-area inset in logical points, applying mobile minimums when OS reports zero.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Sanitized top inset clamped to 16% of viewport height.
    pub fn effective_safe_top(&self, vp_w: f32, vp_h: f32) -> f32 {
        let live: f32 = self
            .safe_area_signal
            .as_ref()
            .map(|sig: &Signal<SafeAreaInsets>| sig.get_untracked().get_top())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        let floor: f32 = if vp_h > vp_w && vp_w < 920.0 {
            48.0
        } else if vp_w >= vp_h && vp_h < 540.0 {
            28.0
        } else {
            0.0
        };
        live.max(floor).min((vp_h.max(240.0) * 0.16).max(0.0))
    }

    /// Launches active gameplay from the Main Lobby at the chosen district, protagonist, and weather.
    pub fn start_from_lobby(&mut self) {
        let spawn: [f32; 3] = self.get_start_district().spawn_point();
        self.set_player_pos(spawn);
        self.set_player_vel([0.0; 3]);
        self.set_active_vehicle(None);
        self.set_phase(GamePhase::Playing);
        self.get_mut_input_tracker().lock_pointer();
        self.get_audio().play(SoundEvent::CashChime);
        self.show_toast(format!(
            "{} deployed to {} ({})",
            self.get_profile().get_protagonist().name(),
            self.get_start_district().name(),
            self.get_weather().name()
        ));
    }

    /// Cycles the starting/fast-travel district across all 10 Vice Coast districts.
    pub fn cycle_district(&mut self) {
        let cur: District = self.get_start_district();
        let idx: usize = ALL_DISTRICTS
            .iter()
            .position(|d: &District| *d == cur)
            .unwrap_or(0);
        let next: District = ALL_DISTRICTS[(idx + 1) % ALL_DISTRICTS.len()];
        self.set_start_district(next);
        if self.get_phase() != GamePhase::Lobby {
            let sp: [f32; 3] = next.spawn_point();
            self.set_player_pos(sp);
            if let Some(v_idx) = self.get_active_vehicle()
                && let Some(v) = self.get_mut_vehicles().get_mut_vehicles().get_mut(v_idx)
            {
                v.set_pos(sp);
                v.set_vel([0.0; 3]);
            }
            self.show_toast(format!("Fast Travel: {}", next.name()));
        }
    }

    /// Switches to the next GTA5 protagonist (Michael / Franklin / Trevor).
    pub fn cycle_protagonist(&mut self) {
        let next_p: Protagonist = self.get_profile().get_protagonist().next();
        self.get_mut_profile().switch_protagonist(next_p);
        self.get_audio().play(SoundEvent::CashChime);
        self.show_toast(format!(
            "Switched to {} ({})",
            next_p.name(),
            next_p.ability_name()
        ));
    }

    /// Cycles the active dynamic weather preset across all 6 weather types.
    pub fn cycle_weather(&mut self) {
        let next_w: WeatherKind = self.get_weather().next();
        self.set_weather(next_w);
        self.show_toast(format!("Weather: {}", next_w.name()));
    }

    /// Displays a timed HUD toast notification banner.
    ///
    /// # Arguments
    ///
    /// - `String` - Message text to display.
    pub fn show_toast(&mut self, msg: String) {
        self.set_toast_text(msg);
        self.set_toast_timer(4.5);
    }

    /// Executes a typed slash command string against the live Vice Coast simulation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw slash command text.
    pub fn execute_command(&mut self, raw: &str) {
        let cmd: SlashCommand = MissionManager::parse_command(raw);
        match cmd {
            SlashCommand::SpawnCar(kind) => {
                let yaw: f32 = self.get_input_tracker().get_cam_yaw();
                let pp: [f32; 3] = self.get_player_pos();
                let sp: [f32; 3] = [
                    pp[0] + yaw.sin() * 6.5,
                    pp[1] + 0.25,
                    pp[2] + yaw.cos() * 6.5,
                ];
                let _: usize =
                    self.get_mut_vehicles()
                        .spawn_vehicle(kind, VehicleRole::PlayerSpawn, sp, yaw);
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(format!("Spawned {}", kind.name()));
            }
            SlashCommand::SetWanted(stars) => {
                self.get_mut_npcs().set_wanted_stars(stars);
                self.show_toast(format!("Wanted level set to {} stars", stars));
            }
            SlashCommand::SetTime(hour) => {
                self.set_time_of_day((hour / 24.0).rem_euclid(1.0));
                self.show_toast(format!("Time set to {:02.0}:00", hour));
            }
            SlashCommand::SetWeather(rain) => {
                let w: WeatherKind = if rain {
                    WeatherKind::Thunderstorm
                } else {
                    WeatherKind::Clear
                };
                self.set_weather(w);
                self.show_toast(format!("Weather: {}", w.name()));
            }
            SlashCommand::Teleport(tx, tz) => {
                let gy: f32 = self.get_city().ground_height_at(tx, tz) + 0.25;
                self.set_player_pos([tx, gy, tz]);
                if let Some(v_idx) = self.get_active_vehicle()
                    && let Some(v) = self.get_mut_vehicles().get_mut_vehicles().get_mut(v_idx)
                {
                    v.set_pos([tx, gy, tz]);
                    v.set_vel([0.0, 0.0, 0.0]);
                }
                self.show_toast(format!("Teleported to ({:.0}, {:.0})", tx, tz));
            }
            SlashCommand::Heal => {
                self.set_player_health(100.0);
                self.set_player_armor(100.0);
                if let Some(v_idx) = self.get_active_vehicle() {
                    self.get_mut_vehicles().repair_vehicle(v_idx);
                }
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(TOAST_PAY_N_SPRAY.to_string());
            }
            SlashCommand::AddMoney(amt) => {
                self.set_cash(self.get_cash().saturating_add(amt));
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(format!("Added ${}", amt));
            }
            SlashCommand::GiveWeapons => {
                self.get_mut_combat().refill_all_ammo();
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(TOAST_AMMU_NATION.to_string());
            }
            SlashCommand::StartMission => {
                self.start_mission();
            }
            SlashCommand::Unknown => {
                self.show_toast(TOAST_CMD_UNKNOWN.to_string());
            }
        }
    }

    /// Launches the next Vice Coast mission and sets up any mission-specific entities.
    pub fn start_mission(&mut self) {
        let mission: ActiveMission = self.get_mut_missions().start_next_mission();
        match mission.get_kind() {
            MissionKind::PoliceEscape => {
                self.get_mut_npcs().set_wanted_stars(3);
            }
            MissionKind::BankHeist => {
                self.get_mut_npcs().set_wanted_stars(4);
            }
            MissionKind::ArmoredTruck => {
                self.get_mut_npcs().set_wanted_stars(2);
            }
            MissionKind::BountyTakedown => {
                let _: u32 = self.get_mut_npcs().spawn_bounty(mission.get_target_pos());
            }
            MissionKind::Vigilante => {
                let tp: [f32; 3] = mission.get_target_pos();
                let _: u32 = self.get_mut_npcs().spawn_bounty(tp);
                let _: u32 = self
                    .get_mut_npcs()
                    .spawn_bounty([tp[0] + 6.0, tp[1], tp[2] - 4.0]);
            }
            _ => {}
        }
        self.get_audio().play(SoundEvent::CashChime);
        self.show_toast(format!("Mission Started: {}", mission.get_title()));
    }

    /// Attempts to enter or hijack the nearest intact vehicle, or exits cleanly outside the vehicle OBB.
    pub fn toggle_vehicle(&mut self) {
        if let Some(v_idx) = self.get_active_vehicle() {
            if let Some(v) = self.get_vehicles().get_vehicles().get(v_idx) {
                let vp: [f32; 3] = v.get_pos();
                let (hw, _): (f32, f32) = v.get_kind().half_extents();
                let clearance: f32 = hw + 1.25;
                let mut exit_x: f32 = vp[0] - v.get_yaw().cos() * clearance;
                let mut exit_z: f32 = vp[2] + v.get_yaw().sin() * clearance;
                let gy: f32 = self.get_city().ground_height_at(exit_x, exit_z);
                if vp[1] > gy + 8.0 {
                    self.set_player_pos([exit_x, vp[1], exit_z]);
                    self.set_player_vel([0.0, -2.0, 0.0]);
                    self.set_parachuting(true);
                    self.show_toast(TOAST_PARACHUTE.to_string());
                } else {
                    let ([bx, bz], _): ([f32; 2], bool) = self
                        .get_city()
                        .resolve_circle_collision(exit_x, exit_z, 0.48, gy);
                    let ([vx, vz], _): ([f32; 2], bool) =
                        self.get_vehicles().resolve_foot_collision(bx, bz, 0.50, gy);
                    let ([fx, fz], _): ([f32; 2], bool) =
                        self.get_city().resolve_circle_collision(vx, vz, 0.48, gy);
                    exit_x = fx;
                    exit_z = fz;
                    let safe_gy: f32 = self.get_city().ground_height_at(exit_x, exit_z);
                    self.set_player_pos([exit_x, safe_gy + 0.05, exit_z]);
                    self.set_player_vel([0.0, 0.0, 0.0]);
                    self.set_parachuting(false);
                }
            }
            self.set_active_vehicle(None);
            return;
        }
        let pp: [f32; 3] = self.get_player_pos();
        if let Some(v_idx) = self
            .get_vehicles()
            .nearest_enterable(pp, VEHICLE_ENTER_RADIUS)
        {
            let role: VehicleRole = self.get_vehicles().get_vehicles()[v_idx].get_role();
            let kind: VehicleKind = self.get_vehicles().get_vehicles()[v_idx].get_kind();
            let vyaw: f32 = self.get_vehicles().get_vehicles()[v_idx].get_yaw();
            if role == VehicleRole::Traffic || role == VehicleRole::PolicePursuit {
                let mul: f32 = self.get_profile().crime_heat_multiplier();
                self.get_mut_npcs().add_crime_heat(110.0 * mul);
                self.get_mut_profile().adjust_reputation(-6);
            }
            self.get_mut_vehicles().get_mut_vehicles()[v_idx].set_role(VehicleRole::PlayerSpawn);
            self.set_active_vehicle(Some(v_idx));
            self.get_mut_input_tracker().set_cam_yaw(vyaw);
            self.get_audio().play(SoundEvent::CarHorn);
            self.show_toast(format!("Entered {}", kind.name()));
        }
    }

    /// Triggers an explosion at `pos` with hit-stop, camera shockwave, and splash damage.
    ///
    /// # Arguments
    ///
    /// - `ExplosionEvent` - Explosion epicenter, radius, and damage.
    fn apply_explosion(&mut self, exp: ExplosionEvent) {
        let ep: [f32; 3] = exp.get_pos();
        let rad: f32 = exp.get_radius();
        let dmg: f32 = exp.get_damage();
        self.get_mut_vfx().spawn_explosion(ep);
        self.get_audio().play(SoundEvent::Explosion);
        self.set_hit_stop_timer(self.get_hit_stop_timer().max(0.075));
        self.set_screen_shake((self.get_screen_shake() + 1.15).min(1.8));
        self.set_fov_kick((self.get_fov_kick() + 5.5).min(10.0));
        let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
        self.get_mut_npcs().add_crime_heat(130.0 * heat_mul);
        let v_count: usize = self.get_vehicles().get_vehicles().len();
        for i in 0..v_count {
            let vp: [f32; 3] = self.get_vehicles().get_vehicles()[i].get_pos();
            let d: f32 = ((vp[0] - ep[0]).powi(2) + (vp[2] - ep[2]).powi(2)).sqrt();
            if d < rad {
                let falloff: f32 = 1.0 - (d / rad);
                let _: bool = self.get_mut_vehicles().apply_damage(i, dmg * falloff);
            }
        }
        let p_count: usize = self.get_npcs().get_peds().len();
        for i in 0..p_count {
            let pp: [f32; 3] = self.get_npcs().get_peds()[i].get_pos();
            let d: f32 = ((pp[0] - ep[0]).powi(2) + (pp[2] - ep[2]).powi(2)).sqrt();
            if d < rad {
                let dir_x: f32 = (pp[0] - ep[0]) / d.max(0.5);
                let dir_z: f32 = (pp[2] - ep[2]) / d.max(0.5);
                let _: bool =
                    self.get_mut_npcs()
                        .knockback_ped(i, [dir_x * 12.0, 7.5, dir_z * 12.0], 0.0);
                let (killed, is_bounty): (bool, bool) = self.get_mut_npcs().damage_ped(i, dmg);
                if killed {
                    let mult: u32 = self.get_mut_profile().register_combo_action(true);
                    let base: u32 = if is_bounty { 2_500 } else { NPC_CASH_DROP };
                    self.set_cash(self.get_cash().saturating_add(base * mult));
                    let ks: u32 = self.get_profile().get_kill_streak() + 1;
                    self.get_mut_profile().set_kill_streak(ks);
                    self.get_mut_profile()
                        .adjust_reputation(if is_bounty { 14 } else { -8 });
                }
            }
        }
    }

    /// Computes camera eye, forward look direction, and dynamic FOV with impact shake and FOV punch.
    ///
    /// # Returns
    ///
    /// - `CameraParams` - Camera pose and FOV.
    fn compute_camera(&self) -> CameraParams {
        if self.get_phase() == GamePhase::Lobby {
            let ang: f32 = self.get_anim_time() * 0.14;
            let rad: f32 = 195.0;
            let eye: [f32; 3] = [
                ang.cos() * rad,
                64.0 + (ang * 2.0).sin() * 10.0,
                ang.sin() * rad,
            ];
            let target: [f32; 3] = [0.0, 22.0, 0.0];
            let dx: f32 = target[0] - eye[0];
            let dy: f32 = target[1] - eye[1];
            let dz: f32 = target[2] - eye[2];
            let len: f32 = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
            return CameraParams::new(eye, [dx / len, dy / len, dz / len], 68.0);
        }
        let t: f32 = self.get_anim_time();
        let sh: f32 = self.get_screen_shake();
        let shake_yaw: f32 = (t * 68.0).sin() * sh * 0.018;
        let shake_pitch: f32 = (t * 83.0).cos() * sh * 0.016;
        let recoil: f32 = self.get_combat().get_recoil_kick();
        let yaw: f32 = self.get_input_tracker().get_cam_yaw() + shake_yaw;
        let pitch: f32 = (self.get_input_tracker().get_cam_pitch() + shake_pitch + recoil * 0.28)
            .clamp(-1.2, 1.2);
        let mode: CameraMode = self.get_input_tracker().get_camera_mode();
        let fwd: [f32; 3] = [
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        if let Some(v_idx) = self.get_active_vehicle()
            && let Some(v) = self.get_vehicles().get_vehicles().get(v_idx)
        {
            let vp: [f32; 3] = v.get_pos();
            let fov: f32 = (74.0 + v.get_speed() * 0.24 + self.get_fov_kick()).clamp(74.0, 96.0);
            let eye: [f32; 3] = match mode {
                CameraMode::ThirdPerson => {
                    let dist: f32 = if v.get_kind() == VehicleKind::Helicopter {
                        13.0
                    } else {
                        7.8
                    };
                    let height: f32 = if v.get_kind() == VehicleKind::Helicopter {
                        4.4
                    } else {
                        2.8
                    };
                    [
                        vp[0] - fwd[0] * dist,
                        vp[1] + height - fwd[1] * 2.4,
                        vp[2] - fwd[2] * dist,
                    ]
                }
                CameraMode::FirstPerson => [vp[0], vp[1] + 1.35, vp[2]],
                CameraMode::HoodCam => [
                    vp[0] + v.get_yaw().sin() * 1.4,
                    vp[1] + 1.25,
                    vp[2] + v.get_yaw().cos() * 1.4,
                ],
            };
            return CameraParams::new(eye, fwd, fov);
        }
        let pp: [f32; 3] = self.get_player_pos();
        let eye: [f32; 3] = match mode {
            CameraMode::ThirdPerson => [
                pp[0] - fwd[0] * 4.4,
                pp[1] + 2.15 - fwd[1] * 1.6,
                pp[2] - fwd[2] * 4.4,
            ],
            CameraMode::FirstPerson | CameraMode::HoodCam => [pp[0], pp[1] + 1.62, pp[2]],
        };
        CameraParams::new(eye, fwd, (74.0 + self.get_fov_kick()).clamp(74.0, 88.0))
    }

    /// Handles keyboard and mouse interactions inside the Main Lobby screen.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn handle_lobby_input(&mut self, input: &InputState) {
        if input.is_key_just_pressed(KeyCode::Enter) || input.is_key_just_pressed(KeyCode::Space) {
            self.start_from_lobby();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'c') {
            self.cycle_protagonist();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'b') {
            self.cycle_district();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 't') {
            self.cycle_weather();
            return;
        }
        if input.is_button_just_pressed(PointerButton::Primary) {
            let p: Point = input.get_pointer_position();
            let px: f32 = p.get_x();
            let py: f32 = p.get_y();
            let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
            let compact: bool = vp_w < 540.0;
            let card_x: f32 = if compact { 12.0 } else { 44.0 };
            let card_y: f32 =
                self.effective_safe_top(vp_w, vp_h) + if compact { 16.0 } else { 46.0 };
            let card_w: f32 = (vp_w - card_x * 2.0).clamp(240.0, 420.0);
            if px >= card_x + 24.0 && px <= card_x + card_w - 24.0 {
                let ry: f32 = py - card_y;
                if (94.0..=144.0).contains(&ry) {
                    self.start_from_lobby();
                } else if (162.0..=248.0).contains(&ry) {
                    self.cycle_protagonist();
                } else if (264.0..=326.0).contains(&ry) {
                    self.cycle_district();
                } else if (342.0..=404.0).contains(&ry) {
                    self.cycle_weather();
                }
            }
        }
    }

    /// Handles keyboard and mouse interactions inside the Pause Menu.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn handle_pause_input(&mut self, input: &InputState) {
        if input.is_key_just_pressed(KeyCode::Escape) || input.is_key_just_pressed(KeyCode::Enter) {
            self.set_phase(GamePhase::Playing);
            self.get_mut_input_tracker().lock_pointer();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'c') {
            self.cycle_protagonist();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 't') {
            self.cycle_weather();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'b') {
            self.cycle_district();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'q') {
            self.set_phase(GamePhase::Lobby);
            self.get_mut_input_tracker().unlock_pointer();
            return;
        }
        if input.is_button_just_pressed(PointerButton::Primary) {
            let p: Point = input.get_pointer_position();
            let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
            let mw: f32 = (vp_w - 24.0).clamp(220.0, 440.0);
            let mx: f32 = (vp_w - mw) * 0.5;
            let my: f32 = (vp_h - 340.0) * 0.5;
            if p.get_x() >= mx + 24.0 && p.get_x() <= mx + mw - 24.0 {
                let rel_y: f32 = p.get_y() - (my + 66.0);
                if (0.0..40.0).contains(&rel_y) {
                    self.set_phase(GamePhase::Playing);
                    self.get_mut_input_tracker().lock_pointer();
                } else if (50.0..90.0).contains(&rel_y) {
                    self.cycle_protagonist();
                } else if (100.0..140.0).contains(&rel_y) {
                    self.cycle_weather();
                } else if (150.0..190.0).contains(&rel_y) {
                    self.cycle_district();
                } else if (200.0..240.0).contains(&rel_y) {
                    self.set_phase(GamePhase::Lobby);
                    self.get_mut_input_tracker().unlock_pointer();
                }
            }
        }
    }

    /// Processes keyboard text input while the `/` slash command console is open.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn handle_console_input(&mut self, input: &InputState) {
        if input.is_key_just_pressed(KeyCode::Escape) {
            self.set_console_open(false);
            self.get_mut_console_text().clear();
            return;
        }
        if input.is_key_just_pressed(KeyCode::Enter) {
            let cmd_str: String = self.get_console_text().clone();
            self.set_console_open(false);
            self.get_mut_console_text().clear();
            if !cmd_str.trim().is_empty() {
                self.execute_command(&cmd_str);
            }
            return;
        }
        if input.is_key_just_pressed(KeyCode::Backspace) {
            let _: Option<char> = self.get_mut_console_text().pop();
            return;
        }
        if input.is_key_just_pressed(KeyCode::Space) && self.get_console_text().len() < 48 {
            self.get_mut_console_text().push(' ');
        }
        for ch in 'a'..='z' {
            if GtaInputTracker::is_char_just_pressed(input, ch)
                && self.get_console_text().len() < 48
            {
                self.get_mut_console_text().push(ch);
            }
        }
        for ch in '0'..='9' {
            if input.is_key_just_pressed(KeyCode::Character(ch))
                && self.get_console_text().len() < 48
            {
                self.get_mut_console_text().push(ch);
            }
        }
        if input.is_key_just_pressed(KeyCode::Character('-')) && self.get_console_text().len() < 48
        {
            self.get_mut_console_text().push('-');
        }
    }

    /// Handles service-zone interactions and contextual sociological NPC street interactions on `E`.
    fn interact_service(&mut self) {
        let pp: [f32; 3] = self.get_player_pos();
        if let Some((svc, dist)) = self.get_city().nearest_service(pp)
            && dist <= svc.get_radius()
        {
            match svc.get_kind() {
                ServiceKind::PayNSpray => {
                    if let Some(v_idx) = self.get_active_vehicle() {
                        self.get_mut_vehicles().repair_vehicle(v_idx);
                    }
                    self.get_mut_npcs().clear_wanted();
                    self.get_audio().play(SoundEvent::CashChime);
                    self.show_toast(TOAST_PAY_N_SPRAY.to_string());
                }
                ServiceKind::AmmuNation => {
                    self.set_player_health(100.0);
                    self.set_player_armor(100.0);
                    self.get_mut_combat().refill_all_ammo();
                    self.get_audio().play(SoundEvent::CashChime);
                    self.show_toast(TOAST_AMMU_NATION.to_string());
                }
                ServiceKind::Safehouse => {
                    self.set_player_health(100.0);
                    self.set_time_of_day((self.get_time_of_day() + 0.25).rem_euclid(1.0));
                    self.get_audio().play(SoundEvent::CashChime);
                    self.show_toast(TOAST_SAFEHOUSE.to_string());
                }
                ServiceKind::MissionStart => {
                    self.start_mission();
                }
                ServiceKind::Helipad => {}
            }
            return;
        }
        if self.get_active_vehicle().is_some() {
            return;
        }
        let armed: bool = self.get_combat().active_weapon().get_kind() != WeaponKind::Fists;
        if let Some((msg, cash_bonus, heal_hp, crime_heat)) =
            self.get_mut_npcs().interact_nearest(pp, armed)
        {
            let rep: i32 = self.get_profile().get_reputation();
            let eff_cash: u32 = if crime_heat > 0.0 {
                self.get_mut_profile().adjust_reputation(-12);
                let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
                self.get_mut_npcs().add_crime_heat(crime_heat * heat_mul);
                if rep <= -25 {
                    cash_bonus + cash_bonus / 2
                } else {
                    cash_bonus
                }
            } else {
                self.get_mut_profile().adjust_reputation(6);
                if rep >= 25 {
                    cash_bonus * 2
                } else {
                    cash_bonus
                }
            };
            if eff_cash > 0 {
                self.set_cash(self.get_cash().saturating_add(eff_cash));
            }
            if heal_hp > 0.0 {
                self.set_player_health((self.get_player_health() + heal_hp).min(100.0));
            }
            self.get_audio().play(SoundEvent::CashChime);
            self.show_toast(format!(
                "{} [{}]",
                msg,
                self.get_profile().reputation_title()
            ));
        }
    }

    /// Resolves projectile hits with headshots, kinetic knockback, hit-stop, screen shake, and combo scaling.
    fn resolve_projectile_hits(&mut self) {
        let dmg_mul: f32 = self.get_profile().weapon_damage_multiplier();
        let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
        let mut explosions: Vec<ExplosionEvent> = Vec::new();
        let mut remaining: Vec<Projectile> =
            Vec::with_capacity(self.get_combat().get_projectiles().len());
        let projs: Vec<Projectile> = self.get_combat().get_projectiles().clone();
        for proj in projs {
            let pp: [f32; 3] = proj.get_pos();
            let pv: [f32; 3] = proj.get_vel();
            let pspd: f32 = (pv[0] * pv[0] + pv[2] * pv[2]).sqrt().max(1.0);
            let eff_dmg: f32 = proj.get_damage() * dmg_mul;
            let mut hit_any: bool = false;
            let p_count: usize = self.get_npcs().get_peds().len();
            for i in 0..p_count {
                let ped: Pedestrian = self.get_npcs().get_peds()[i];
                if !ped.get_alive() {
                    continue;
                }
                let ep: [f32; 3] = ped.get_pos();
                let d2: f32 = (pp[0] - ep[0]).powi(2) + (pp[2] - ep[2]).powi(2);
                if d2 < 1.1 && (pp[1] - (ep[1] + 1.0)).abs() < 1.15 {
                    hit_any = true;
                    let is_headshot: bool = pp[1] > ep[1] + 1.42;
                    let final_dmg: f32 = if is_headshot { eff_dmg * 2.2 } else { eff_dmg };
                    let impulse: f32 = if is_headshot { 7.5 } else { 4.2 };
                    let launch: [f32; 3] = [
                        (pv[0] / pspd) * impulse,
                        if is_headshot { 3.2 } else { 1.6 },
                        (pv[2] / pspd) * impulse,
                    ];
                    let _: bool = self.get_mut_npcs().knockback_ped(i, launch, 0.0);
                    let (killed, is_bounty): (bool, bool) =
                        self.get_mut_npcs().damage_ped(i, final_dmg);
                    let crit: bool = is_headshot || killed;
                    self.get_mut_profile()
                        .set_hitmarker_timer(if crit { 0.28 } else { 0.18 });
                    self.get_mut_profile().set_hitmarker_crit(crit);
                    self.set_hit_stop_timer(self.get_hit_stop_timer().max(if crit {
                        0.055
                    } else {
                        0.025
                    }));
                    self.set_screen_shake(
                        (self.get_screen_shake() + if crit { 0.55 } else { 0.22 }).min(1.4),
                    );
                    self.set_fov_kick(
                        (self.get_fov_kick() + if crit { 2.8 } else { 1.0 }).min(8.0),
                    );
                    let mut sk: PlayerSkills = self.get_profile().get_skills();
                    sk.set_shooting(
                        (sk.get_shooting() + if is_headshot { 0.9 } else { 0.4 }).min(100.0),
                    );
                    self.get_mut_profile().set_skills(sk);
                    self.get_mut_vfx().spawn_impact_burst(pp, crit);
                    self.get_mut_npcs().add_crime_heat(55.0 * heat_mul);
                    if killed {
                        let mult: u32 = self.get_mut_profile().register_combo_action(is_headshot);
                        let base: u32 = if is_bounty { 2_500 } else { NPC_CASH_DROP };
                        let payout: u32 = base * mult;
                        self.set_cash(self.get_cash().saturating_add(payout));
                        let ks: u32 = self.get_profile().get_kill_streak() + 1;
                        self.get_mut_profile().set_kill_streak(ks);
                        self.get_mut_profile()
                            .adjust_reputation(if is_bounty { 14 } else { -8 });
                        self.get_audio().play(SoundEvent::CashChime);
                        if is_headshot {
                            self.show_toast(format!("HEADSHOT! COMBO x{} (+${})", mult, payout));
                        }
                    }
                    break;
                }
            }
            if !hit_any {
                let active_v: Option<usize> = self.get_active_vehicle();
                let v_count: usize = self.get_vehicles().get_vehicles().len();
                for i in 0..v_count {
                    if active_v == Some(i) {
                        continue;
                    }
                    let vp: [f32; 3] = self.get_vehicles().get_vehicles()[i].get_pos();
                    let rad: f32 = self.get_vehicles().get_vehicles()[i].get_kind().radius();
                    let d2: f32 = (pp[0] - vp[0]).powi(2) + (pp[2] - vp[2]).powi(2);
                    if d2 < rad * rad && (pp[1] - (vp[1] + 1.0)).abs() < 1.8 {
                        hit_any = true;
                        self.get_mut_profile().set_hitmarker_timer(0.18);
                        self.get_mut_profile().set_hitmarker_crit(false);
                        self.set_screen_shake((self.get_screen_shake() + 0.18).min(1.2));
                        self.get_mut_vfx().spawn_impact_burst(pp, false);
                        let exploded: bool = self.get_mut_vehicles().apply_damage(i, eff_dmg);
                        self.get_mut_npcs().add_crime_heat(40.0 * heat_mul);
                        if exploded {
                            explosions.push(ExplosionEvent::new(vp, 12.0, 150.0));
                        }
                        break;
                    }
                }
            }
            if hit_any {
                if proj.get_explosive() {
                    explosions.push(ExplosionEvent::new(pp, 13.0, 185.0));
                }
            } else {
                remaining.push(proj);
            }
        }
        self.get_mut_combat().set_projectiles(remaining);
        for exp in explosions {
            self.apply_explosion(exp);
        }
    }

    /// Steps physical interactions between moving vehicles, pedestrians (ragdoll launch), and street props.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time.
    fn step_physical_interactions(&mut self, dt: f32) {
        let active_v: Option<usize> = self.get_active_vehicle();
        if let Some(v_idx) = active_v
            && let Some(v) = self.get_vehicles().get_vehicles().get(v_idx)
        {
            let vp: [f32; 3] = v.get_pos();
            let vv: [f32; 3] = v.get_vel();
            let spd: f32 = v.get_speed();
            if spd > 4.0 {
                let rad: f32 = v.get_kind().radius() + 0.65;
                let p_count: usize = self.get_npcs().get_peds().len();
                for pi in 0..p_count {
                    let ped: Pedestrian = self.get_npcs().get_peds()[pi];
                    if !ped.get_alive() || ped.get_ragdoll_timer() > 0.0 {
                        continue;
                    }
                    let pp: [f32; 3] = ped.get_pos();
                    let d2: f32 = (pp[0] - vp[0]).powi(2) + (pp[2] - vp[2]).powi(2);
                    if d2 < rad * rad {
                        let launch: [f32; 3] =
                            [vv[0] * 1.35, (spd * 0.45).clamp(4.0, 12.0), vv[2] * 1.35];
                        let _: bool = self.get_mut_npcs().knockback_ped(pi, launch, spd * 3.8);
                        let mul: f32 = self.get_profile().crime_heat_multiplier();
                        self.get_mut_npcs().add_crime_heat(75.0 * mul);
                        self.get_mut_profile().adjust_reputation(-5);
                        self.set_hit_stop_timer(self.get_hit_stop_timer().max(0.035));
                        self.set_screen_shake((self.get_screen_shake() + 0.45).min(1.4));
                        self.get_mut_vfx().spawn_impact_burst(pp, true);
                        self.get_audio().play(SoundEvent::Crash);
                    }
                }
                let prop_count: usize = self.get_street_props().len();
                for si in 0..prop_count {
                    let sp: StreetProp = self.get_street_props()[si];
                    let pos: [f32; 3] = sp.get_pos();
                    let d2: f32 = (pos[0] - vp[0]).powi(2) + (pos[2] - vp[2]).powi(2);
                    if !sp.get_knocked() && d2 < rad * rad {
                        let prop_mut: &mut StreetProp = &mut self.get_mut_street_props()[si];
                        prop_mut.set_knocked(true);
                        prop_mut.set_vel([vv[0] * 1.4, (spd * 0.42).clamp(3.0, 10.0), vv[2] * 1.4]);
                        self.set_screen_shake((self.get_screen_shake() + 0.20).min(1.2));
                        self.get_mut_vfx().spawn_sparks(pos);
                    }
                }
            }
        }
        let prop_count: usize = self.get_street_props().len();
        for si in 0..prop_count {
            let sp: StreetProp = self.get_street_props()[si];
            if !sp.get_knocked() {
                continue;
            }
            let mut pos: [f32; 3] = sp.get_pos();
            let mut vel: [f32; 3] = sp.get_vel();
            vel[1] -= GRAVITY_ACCEL * dt;
            pos[0] += vel[0] * dt;
            pos[1] += vel[1] * dt;
            pos[2] += vel[2] * dt;
            let g: f32 = self.get_city().ground_height_at(pos[0], pos[2]) + 0.16;
            if pos[1] <= g {
                pos[1] = g;
                vel[1] = 0.0;
                vel[0] *= (1.0 - dt * 4.5).max(0.0);
                vel[2] *= (1.0 - dt * 4.5).max(0.0);
            }
            let prop_mut: &mut StreetProp = &mut self.get_mut_street_props()[si];
            prop_mut.set_pos(pos);
            prop_mut.set_vel(vel);
            prop_mut.set_tilt((prop_mut.get_tilt() + dt * 6.0).min(FRAC_PI_2));
            prop_mut.set_rot_y(prop_mut.get_rot_y() + dt * 4.0);
        }
    }

    /// Triggers Wasted or Busted state transitions with GTA5 hospital/bail penalties.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` for Busted, `false` for Wasted.
    fn trigger_penalty_overlay(&mut self, busted: bool) {
        self.set_phase(if busted {
            GamePhase::Busted
        } else {
            GamePhase::Wasted
        });
        self.set_overlay_timer(2.6);
        self.get_mut_input_tracker().unlock_pointer();
        self.get_mut_profile().set_special_active(false);
        self.get_mut_profile().set_kill_streak(0);
        self.get_mut_profile().set_combo_count(0);
        self.get_mut_profile().set_busted_progress(0.0);
        if busted {
            let next_cash: u32 = self.get_cash().saturating_sub(BUSTED_BAIL_FEE as u32);
            self.set_cash(next_cash);
            let bc: u32 = self.get_profile().get_busted_count() + 1;
            self.get_mut_profile().set_busted_count(bc);
        } else {
            let next_cash: u32 = self.get_cash().saturating_sub(WASTED_HOSPITAL_FEE as u32);
            self.set_cash(next_cash);
            let wc: u32 = self.get_profile().get_wasted_count() + 1;
            self.get_mut_profile().set_wasted_count(wc);
        }
    }
}

impl GameScene for ViceScene {
    /// Advances Vice Coast lobby, pause menu, weather, hit-stop, physics, AI, combat, missions, and audio.
    ///
    /// # Arguments
    ///
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Current keyboard and pointer input snapshot.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let real_dt: f32 = dt.clamp(0.001, 0.05);
        self.set_anim_time(self.get_anim_time() + real_dt);
        self.set_screen_shake((self.get_screen_shake() - real_dt * 3.8).max(0.0));
        self.set_fov_kick((self.get_fov_kick() - real_dt * 18.0).max(0.0));
        let inst_fps: f32 = (1.0 / real_dt).clamp(1.0, 480.0);
        self.set_fps_smooth(self.get_fps_smooth() * 0.92 + inst_fps * 0.08);
        if self.get_toast_timer() > 0.0 {
            let nt: f32 = (self.get_toast_timer() - real_dt).max(0.0);
            self.set_toast_timer(nt);
            if nt <= 0.0 {
                self.get_mut_toast_text().clear();
            }
        }
        if self.get_weather() == WeatherKind::Thunderstorm {
            let lt: f32 = self.get_lightning_timer() - real_dt;
            if lt <= 0.0 {
                self.set_lightning_flash(1.0);
                self.set_lightning_timer(5.5 + (self.get_anim_time().sin().abs() * 6.0));
                self.get_audio().play(SoundEvent::Explosion);
            } else {
                self.set_lightning_timer(lt);
                self.set_lightning_flash((self.get_lightning_flash() - real_dt * 3.8).max(0.0));
            }
        } else {
            self.set_lightning_flash(0.0);
        }
        match self.get_phase() {
            GamePhase::Lobby => {
                self.set_time_of_day(
                    (self.get_time_of_day() + real_dt / (DAY_CYCLE_SECONDS * 2.0)).rem_euclid(1.0),
                );
                let city_clone: CityWorld = self.get_city().clone();
                let _: VehicleStepEvents = self.get_mut_vehicles().step_all(
                    real_dt,
                    &city_clone,
                    None,
                    DriveInput::default(),
                    PLAYER_SPAWN_POS,
                    0,
                );
                self.handle_lobby_input(input);
                return;
            }
            GamePhase::Paused => {
                self.handle_pause_input(input);
                return;
            }
            GamePhase::Wasted | GamePhase::Busted => {
                let ot: f32 = (self.get_overlay_timer() - real_dt).max(0.0);
                self.set_overlay_timer(ot);
                if ot <= 0.0 {
                    let was_busted: bool = self.get_phase() == GamePhase::Busted;
                    self.set_player_health(100.0);
                    self.set_player_armor(50.0);
                    self.set_player_pos(self.get_start_district().spawn_point());
                    self.set_active_vehicle(None);
                    self.get_mut_npcs().clear_wanted();
                    self.set_phase(GamePhase::Playing);
                    self.show_toast(if was_busted {
                        TOAST_BUSTED.to_string()
                    } else {
                        TOAST_WASTED.to_string()
                    });
                }
                return;
            }
            GamePhase::Playing => {}
        }
        if self.get_hit_stop_timer() > 0.0 {
            self.set_hit_stop_timer((self.get_hit_stop_timer() - real_dt).max(0.0));
            self.get_mut_vfx().step(real_dt * 0.25);
            return;
        }
        let time_scale: f32 = self
            .get_profile()
            .time_scale(self.get_active_vehicle().is_some());
        let sim_dt: f32 = real_dt * time_scale;
        self.set_time_of_day((self.get_time_of_day() + sim_dt / DAY_CYCLE_SECONDS).rem_euclid(1.0));
        self.set_gunfire_timer((self.get_gunfire_timer() - sim_dt).max(0.0));
        if self.get_console_open() {
            self.handle_console_input(input);
            return;
        }
        if input.is_key_just_pressed(KeyCode::Escape) {
            if self.get_show_help() {
                self.set_show_help(false);
            } else {
                self.get_mut_input_tracker().unlock_pointer();
                self.set_phase(GamePhase::Paused);
            }
            return;
        }
        if input.is_key_just_pressed(KeyCode::Character('/')) {
            self.get_mut_input_tracker().unlock_pointer();
            self.set_console_open(true);
            self.get_mut_console_text().clear();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'h') {
            let next: bool = !self.get_show_help();
            self.set_show_help(next);
            if next {
                self.get_mut_input_tracker().unlock_pointer();
            }
        }
        if input.is_key_just_pressed(KeyCode::Tab) {
            self.set_show_debug(!self.get_show_debug());
        }
        if GtaInputTracker::is_char_just_pressed(input, 'v') {
            let next_m: CameraMode = self.get_input_tracker().get_camera_mode().next();
            self.get_mut_input_tracker().set_camera_mode(next_m);
        }
        if GtaInputTracker::is_char_just_pressed(input, 'x') {
            self.get_mut_profile().toggle_special();
            let active: bool = self.get_profile().get_special_active();
            let ab: &'static str = self.get_profile().get_protagonist().ability_name();
            self.show_toast(format!(
                "{}: {}",
                ab,
                if active { "ACTIVATED" } else { "OFF" }
            ));
        }
        if GtaInputTracker::is_char_just_pressed(input, 'c') && self.get_active_vehicle().is_none()
        {
            self.cycle_protagonist();
        }
        if GtaInputTracker::is_char_just_pressed(input, 't') {
            self.cycle_weather();
        }
        if GtaInputTracker::is_char_just_pressed(input, 'g') {
            let next_st: u8 = (self.get_radio_station() + 1) % RADIO_STATIONS.len() as u8;
            self.set_radio_station(next_st);
            self.set_radio_on(next_st > 0);
            let label: &'static str = RADIO_STATIONS[next_st as usize];
            self.show_toast(format!("Vice FM: {}", label));
        }
        if GtaInputTracker::is_char_just_pressed(input, 'm') {
            self.start_mission();
        }
        if GtaInputTracker::is_char_just_pressed(input, 'f') {
            self.toggle_vehicle();
        }
        if GtaInputTracker::is_char_just_pressed(input, 'e') {
            self.interact_service();
        }
        let slot_keys: [char; 12] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
        for (slot_i, &ch) in slot_keys.iter().enumerate() {
            if input.is_key_just_pressed(KeyCode::Character(ch)) {
                self.get_mut_combat().select_slot(slot_i);
            }
        }
        if input.is_key_just_pressed(KeyCode::Character('[')) {
            self.get_mut_combat().cycle_slot(-1);
        }
        if input.is_key_just_pressed(KeyCode::Character(']')) {
            self.get_mut_combat().cycle_slot(1);
        }
        if GtaInputTracker::is_char_just_pressed(input, 'r') {
            let _: bool = self.get_mut_combat().reload();
        }
        let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
        let mobile_touch: bool = Self::is_mobile_controls(vp_w);
        self.set_touch_fire_down(false);
        self.set_touch_brake_down(false);
        if mobile_touch && !self.get_console_open() && !self.get_show_help() {
            let ptr: Point = input.get_pointer_position();
            let px: f32 = ptr.get_x();
            let py: f32 = ptr.get_y();
            let down: bool = input.is_button_down(PointerButton::Primary);
            let just: bool = input.is_button_just_pressed(PointerButton::Primary);
            let safe_top: f32 = self.effective_safe_top(vp_w, vp_h);
            let bot_safe: f32 = if vp_h > vp_w && vp_w < 920.0 {
                34.0
            } else {
                0.0
            };
            let bs: f32 = 52.0;
            let gap: f32 = 10.0;
            let rx: f32 = vp_w - 14.0 - bs;
            let by: f32 = vp_h - 24.0 - bot_safe - bs;
            let in_pause: bool =
                (12.0..=52.0).contains(&px) && (safe_top + 16.0..=safe_top + 56.0).contains(&py);
            let in_bot_r: bool = (rx..=rx + bs).contains(&px) && (by..=by + bs).contains(&py);
            let in_car: bool =
                (rx - bs - gap..=rx - gap).contains(&px) && (by..=by + bs).contains(&py);
            let in_top_r: bool =
                (rx..=rx + bs).contains(&px) && (by - bs - gap..=by - gap).contains(&py);
            if just && in_pause {
                self.set_phase(GamePhase::Paused);
                self.get_mut_input_tracker().unlock_pointer();
                self.set_touch_move_active(false);
                self.set_touch_look_active(false);
                return;
            }
            if just && in_car {
                self.toggle_vehicle();
            } else if down && in_bot_r {
                if self.get_active_vehicle().is_some() {
                    self.set_touch_brake_down(true);
                } else {
                    self.set_touch_fire_down(true);
                }
            } else if down && in_top_r {
                if self.get_active_vehicle().is_some() {
                    self.set_touch_fire_down(true);
                } else {
                    self.set_touch_brake_down(true);
                }
            } else if just {
                if px < vp_w * 0.5 {
                    self.set_touch_move_active(true);
                    self.set_touch_move_origin([px, py]);
                    self.set_touch_move_vec([0.0, 0.0]);
                    self.set_touch_look_active(false);
                } else {
                    self.set_touch_look_active(true);
                    self.set_touch_look_last([px, py]);
                    self.set_touch_move_active(false);
                }
            } else if !down {
                self.set_touch_move_active(false);
                self.set_touch_move_vec([0.0, 0.0]);
                self.set_touch_look_active(false);
            } else if self.get_touch_move_active() {
                let [ox, oy]: [f32; 2] = self.get_touch_move_origin();
                let mut vx: f32 = (px - ox) / 46.0;
                let mut vy: f32 = (py - oy) / 46.0;
                let len: f32 = (vx * vx + vy * vy).sqrt();
                if len > 1.0 {
                    vx /= len;
                    vy /= len;
                }
                self.set_touch_move_vec([vx, vy]);
            } else if self.get_touch_look_active() {
                let [lx, ly]: [f32; 2] = self.get_touch_look_last();
                let dx: f32 = (px - lx).clamp(-64.0, 64.0);
                let dy: f32 = (py - ly).clamp(-64.0, 64.0);
                self.set_touch_look_last([px, py]);
                let next_yaw: f32 = self.get_input_tracker().get_cam_yaw() - dx * 0.006;
                let next_pitch: f32 =
                    (self.get_input_tracker().get_cam_pitch() - dy * 0.005).clamp(-1.1, 1.1);
                self.get_mut_input_tracker().set_cam_yaw(next_yaw);
                self.get_mut_input_tracker().set_cam_pitch(next_pitch);
                if dx.abs() > 0.5 {
                    self.set_cam_look_cooldown(1.8);
                }
            }
        } else {
            self.set_touch_move_active(false);
            self.set_touch_move_vec([0.0, 0.0]);
            self.set_touch_look_active(false);
        }
        if !mobile_touch
            && !self.get_input_tracker().get_pointer_locked()
            && !self.get_show_help()
            && input.is_button_just_pressed(PointerButton::Primary)
        {
            self.get_mut_input_tracker().lock_pointer();
        }
        let prev_cy: f32 = self.get_input_tracker().get_cam_yaw();
        self.get_mut_input_tracker().poll_look(input);
        if (self.get_input_tracker().get_cam_yaw() - prev_cy).abs() > 0.002 {
            self.set_cam_look_cooldown(1.8);
        } else if self.get_cam_look_cooldown() > 0.0 {
            self.set_cam_look_cooldown((self.get_cam_look_cooldown() - real_dt).max(0.0));
        }
        let cam: CameraParams = self.compute_camera();
        if (self.get_input_tracker().get_pointer_locked()
            && input.is_button_down(PointerButton::Primary))
            || self.get_touch_fire_down()
        {
            let pp: [f32; 3] = self.get_player_pos();
            let muzzle: [f32; 3] = [pp[0], pp[1] + 1.45, pp[2]];
            if let Some(fired) = self.get_mut_combat().try_fire(muzzle, cam.get_forward()) {
                self.set_gunfire_timer(2.5);
                if fired != WeaponKind::Fists {
                    self.get_mut_vfx()
                        .spawn_muzzle_flash(muzzle, cam.get_forward());
                }
                let kick_shake: f32 = match fired {
                    WeaponKind::Rpg => 0.65,
                    WeaponKind::Shotgun | WeaponKind::Spas12 | WeaponKind::Sniper => 0.42,
                    WeaponKind::DesertEagle | WeaponKind::Ak47 | WeaponKind::Lmg => 0.24,
                    WeaponKind::Minigun => 0.18,
                    WeaponKind::Fists => 0.12,
                    _ => 0.14,
                };
                self.set_screen_shake((self.get_screen_shake() + kick_shake).min(1.4));
                self.set_fov_kick((self.get_fov_kick() + kick_shake * 3.5).min(8.0));
                match fired {
                    WeaponKind::Shotgun | WeaponKind::Spas12 => {
                        self.get_audio().play(SoundEvent::ShotgunBlast);
                    }
                    WeaponKind::Rpg => self.get_audio().play(SoundEvent::NitroBoost),
                    _ => self.get_audio().play(SoundEvent::Gunshot),
                }
            }
        }
        let mut drive_in: DriveInput = DriveInput::default();
        let mut sprinting_foot: bool = false;
        let mut moving_foot: bool = false;
        if let Some(v_idx) = self.get_active_vehicle() {
            let mut thr: f32 = 0.0;
            if GtaInputTracker::is_char_down(input, 'w') || input.is_key_down(KeyCode::ArrowUp) {
                thr += 1.0;
            }
            if GtaInputTracker::is_char_down(input, 's') || input.is_key_down(KeyCode::ArrowDown) {
                thr -= 1.0;
            }
            let mut str_in: f32 = 0.0;
            if GtaInputTracker::is_char_down(input, 'd') || input.is_key_down(KeyCode::ArrowRight) {
                str_in += 1.0;
            }
            if GtaInputTracker::is_char_down(input, 'a') || input.is_key_down(KeyCode::ArrowLeft) {
                str_in -= 1.0;
            }
            if self.get_touch_move_active() {
                let [vx, vy]: [f32; 2] = self.get_touch_move_vec();
                thr = (thr - vy).clamp(-1.0, 1.0);
                str_in = (str_in + vx).clamp(-1.0, 1.0);
            }
            let mut asc: f32 = 0.0;
            if input.is_key_down(KeyCode::Space) {
                asc += 1.0;
            }
            if GtaInputTracker::is_char_down(input, 'c') {
                asc -= 1.0;
            }
            if GtaInputTracker::is_char_just_pressed(input, 'q') {
                self.get_audio().play(SoundEvent::CarHorn);
            }
            drive_in = DriveInput::new(
                thr,
                str_in,
                input.is_key_down(KeyCode::Space) || self.get_touch_brake_down(),
                input.get_modifiers().get_shift(),
                asc,
            );
            let _: usize = v_idx;
        } else {
            let yaw: f32 = self.get_input_tracker().get_cam_yaw();
            let fx: f32 = yaw.sin();
            let fz: f32 = yaw.cos();
            let rx: f32 = yaw.cos();
            let rz: f32 = -yaw.sin();
            let mut mx: f32 = 0.0;
            let mut mz: f32 = 0.0;
            if GtaInputTracker::is_char_down(input, 'w') || input.is_key_down(KeyCode::ArrowUp) {
                mx += fx;
                mz += fz;
            }
            if GtaInputTracker::is_char_down(input, 's') || input.is_key_down(KeyCode::ArrowDown) {
                mx -= fx;
                mz -= fz;
            }
            if GtaInputTracker::is_char_down(input, 'd') || input.is_key_down(KeyCode::ArrowRight) {
                mx -= rx;
                mz -= rz;
            }
            if GtaInputTracker::is_char_down(input, 'a') || input.is_key_down(KeyCode::ArrowLeft) {
                mx += rx;
                mz += rz;
            }
            if self.get_touch_move_active() {
                let [vx, vy]: [f32; 2] = self.get_touch_move_vec();
                mx += fx * (-vy) - rx * vx;
                mz += fz * (-vy) - rz * vx;
            }
            let mlen: f32 = (mx * mx + mz * mz).sqrt();
            moving_foot = mlen > 1e-4;
            let can_sprint: bool = self.get_profile().get_stamina() > 4.0;
            sprinting_foot = moving_foot && input.get_modifiers().get_shift() && can_sprint;
            let speed: f32 = if sprinting_foot {
                PLAYER_SPRINT_SPEED
            } else {
                PLAYER_WALK_SPEED
            };
            let mut vel: [f32; 3] = self.get_player_vel();
            if moving_foot {
                vel[0] = (mx / mlen) * speed;
                vel[2] = (mz / mlen) * speed;
                self.set_player_yaw(mx.atan2(mz));
            } else {
                vel[0] = 0.0;
                vel[2] = 0.0;
            }
            let mut pos: [f32; 3] = self.get_player_pos();
            let in_water: bool = self.get_city().is_water(pos[0], pos[2]);
            if in_water {
                self.set_parachuting(false);
                vel[0] *= 0.68;
                vel[2] *= 0.68;
                vel[1] = 0.0;
                pos[0] += vel[0] * sim_dt;
                pos[2] += vel[2] * sim_dt;
                pos[1] = WATER_LEVEL_Y - 0.55;
            } else {
                let g_cur: f32 = self.get_city().ground_height_at(pos[0], pos[2]);
                if pos[1] <= g_cur + 0.08 && input.is_key_just_pressed(KeyCode::Space) {
                    vel[1] = PLAYER_JUMP_SPEED;
                }
                if self.get_parachuting() {
                    vel[1] = (vel[1] - 2.2 * sim_dt).max(-4.2);
                } else {
                    vel[1] -= PLAYER_GRAVITY * sim_dt;
                }
                pos[0] += vel[0] * sim_dt;
                pos[1] += vel[1] * sim_dt;
                pos[2] += vel[2] * sim_dt;
                let (mut px_c, mut pz_c): (f32, f32) = (pos[0], pos[2]);
                for _ in 0..2_usize {
                    let ([rx_p, rz_p], _): ([f32; 2], bool) = self
                        .get_city()
                        .resolve_circle_collision(px_c, pz_c, 0.45, pos[1]);
                    let mut sx_p: f32 = rx_p;
                    let mut sz_p: f32 = rz_p;
                    for sp in self.get_street_props() {
                        if sp.get_knocked() {
                            continue;
                        }
                        let spp: [f32; 3] = sp.get_pos();
                        if (pos[1] - spp[1]).abs() > 1.8 {
                            continue;
                        }
                        let sps: [f32; 3] = sp.get_scale();
                        let sr: f32 = sps[0].max(sps[2]) * 0.5 + 0.45;
                        let dx_s: f32 = sx_p - spp[0];
                        let dz_s: f32 = sz_p - spp[2];
                        let d2_s: f32 = dx_s * dx_s + dz_s * dz_s;
                        if d2_s < sr * sr && d2_s > 1e-6 {
                            let d_s: f32 = d2_s.sqrt();
                            let push_s: f32 = sr - d_s;
                            sx_p += (dx_s / d_s) * push_s;
                            sz_p += (dz_s / d_s) * push_s;
                        }
                    }
                    let ([vx_p, vz_p], _): ([f32; 2], bool) = self
                        .get_vehicles()
                        .resolve_foot_collision(sx_p, sz_p, 0.48, pos[1]);
                    px_c = vx_p;
                    pz_c = vz_p;
                }
                let ([fx_p, fz_p], _): ([f32; 2], bool) = self
                    .get_city()
                    .resolve_circle_collision(px_c, pz_c, 0.45, pos[1]);
                pos[0] = fx_p;
                pos[2] = fz_p;
                let g_next: f32 = self.get_city().ground_height_at(pos[0], pos[2]);
                if pos[1] <= g_next {
                    pos[1] = g_next;
                    vel[1] = 0.0;
                    self.set_parachuting(false);
                }
            }
            self.set_player_pos(pos);
            self.set_player_vel(vel);
        }
        self.get_mut_profile()
            .tick_timers(real_dt, sprinting_foot, moving_foot);
        if self.get_player_health() < 50.0 && self.get_player_health() > 0.0 {
            self.set_player_health((self.get_player_health() + real_dt * 1.8).min(50.0));
        }
        let wanted: u8 = self.get_npcs().get_wanted().get_stars();
        let active_v: Option<usize> = self.get_active_vehicle();
        let ppos_now: [f32; 3] = self.get_player_pos();
        let city_clone: CityWorld = self.get_city().clone();
        let veh_ev: VehicleStepEvents = self.get_mut_vehicles().step_all(
            sim_dt,
            &city_clone,
            active_v,
            drive_in,
            ppos_now,
            wanted,
        );
        self.step_physical_interactions(sim_dt);
        if let Some(v_idx) = active_v
            && let Some(v) = self.get_vehicles().get_vehicles().get(v_idx)
        {
            let vp: [f32; 3] = v.get_pos();
            let vyaw: f32 = v.get_yaw();
            let vspd: f32 = v.get_speed();
            let v_hp_ratio: f32 = v.get_health() / v.get_max_health().max(1.0);
            let v_fire: bool = v.get_on_fire();
            let v_rev: bool = v.get_reversing();
            self.set_player_pos(vp);
            self.set_player_yaw(vyaw);
            if vspd > 2.5 {
                if self.get_cam_look_cooldown() <= 0.0 && !v_rev {
                    let mut diff: f32 = vyaw - self.get_input_tracker().get_cam_yaw();
                    while diff > PI {
                        diff -= TAU;
                    }
                    while diff < -PI {
                        diff += TAU;
                    }
                    let next_cy: f32 =
                        self.get_input_tracker().get_cam_yaw() + diff * (sim_dt * 2.8).min(1.0);
                    self.get_mut_input_tracker().set_cam_yaw(next_cy);
                }
                let mut sk: PlayerSkills = self.get_profile().get_skills();
                sk.set_driving((sk.get_driving() + sim_dt * 0.25).min(100.0));
                self.get_mut_profile().set_skills(sk);
            }
            if v_hp_ratio < 0.50 || v_fire {
                let hood: [f32; 3] = [vp[0] + vyaw.sin() * 1.5, vp[1], vp[2] + vyaw.cos() * 1.5];
                self.get_mut_vfx().spawn_engine_damage(hood, v_fire);
            }
            if veh_ev.get_drifting_active() {
                self.get_mut_vfx().spawn_tire_smoke([
                    vp[0] - vyaw.sin() * 1.8,
                    vp[1],
                    vp[2] - vyaw.cos() * 1.8,
                ]);
                let dc: i32 = self.get_profile().get_drift_combo_cash() + 1;
                self.get_mut_profile().set_drift_combo_cash(dc);
                if dc % 30 == 0 {
                    let mult: u32 = self.get_mut_profile().register_combo_action(false);
                    self.set_cash(self.get_cash().saturating_add(50 * mult));
                }
                if (self.get_anim_time() * 8.0) as i32 % 4 == 0 {
                    self.get_audio().play(SoundEvent::TireScreech);
                }
            }
            if veh_ev.get_nitro_active() {
                self.get_mut_vfx().spawn_nitro_flame(
                    [vp[0] - vyaw.sin() * 2.2, vp[1], vp[2] - vyaw.cos() * 2.2],
                    [-vyaw.sin() * 8.0, 0.2, -vyaw.cos() * 8.0],
                );
            }
            if veh_ev.get_crashed() {
                self.get_audio().play(SoundEvent::Crash);
                self.set_screen_shake((self.get_screen_shake() + 0.65).min(1.5));
                self.get_mut_vfx().spawn_sparks(vp);
            }
            if veh_ev.get_exploded() {
                self.apply_explosion(ExplosionEvent::new(vp, 12.0, 145.0));
                self.set_active_vehicle(None);
            }
        }
        if veh_ev.get_stunt_completed() {
            let mult: u32 = self.get_mut_profile().register_combo_action(true);
            let payout: u32 = STUNT_JUMP_BONUS_CASH * mult;
            self.set_cash(self.get_cash().saturating_add(payout));
            let sc: u32 = self.get_profile().get_stunt_count() + 1;
            self.get_mut_profile().set_stunt_count(sc);
            self.get_mut_profile().adjust_reputation(4);
            self.get_audio().play(SoundEvent::CashChime);
            self.show_toast(format!(
                "INSANE STUNT x{}! {:.1}m / {:.1}s (+${})",
                mult,
                veh_ev.get_stunt_distance(),
                veh_ev.get_stunt_air_time(),
                payout
            ));
        }
        let proj_exps: Vec<ExplosionEvent> =
            self.get_mut_combat().step_projectiles(sim_dt, &city_clone);
        for exp in proj_exps {
            self.apply_explosion(exp);
        }
        self.resolve_projectile_hits();
        let gunfire_recent: bool = self.get_gunfire_timer() > 0.0;
        let player_pos_latest: [f32; 3] = self.get_player_pos();
        let mut npcs_tmp: NpcSystem = take(self.get_mut_npcs());
        let incoming_dmg: f32 = npcs_tmp.step(
            sim_dt,
            &city_clone,
            self.get_mut_vehicles(),
            player_pos_latest,
            gunfire_recent,
        );
        self.set_npcs(npcs_tmp);
        let eff_incoming: f32 = incoming_dmg * self.get_profile().incoming_damage_multiplier();
        if eff_incoming > 0.0 {
            self.get_mut_vfx().set_damage_flash(0.9);
            self.set_screen_shake((self.get_screen_shake() + 0.35).min(1.4));
            let mut ar: f32 = self.get_player_armor();
            let mut hp: f32 = self.get_player_health();
            if ar > 0.0 {
                let absorbed: f32 = ar.min(eff_incoming);
                ar -= absorbed;
                hp -= eff_incoming - absorbed;
            } else {
                hp -= eff_incoming;
            }
            self.set_player_armor(ar.max(0.0));
            self.set_player_health(hp.max(0.0));
            if hp <= 0.0 {
                self.trigger_penalty_overlay(false);
                return;
            }
        }
        let wanted_now: u8 = self.get_npcs().get_wanted().get_stars();
        if wanted_now > 0 {
            let p_speed: f32 = if let Some(v_idx) = self.get_active_vehicle() {
                self.get_vehicles()
                    .get_vehicles()
                    .get(v_idx)
                    .map(|v: &Vehicle| v.get_speed())
                    .unwrap_or(0.0)
            } else {
                let pv: [f32; 3] = self.get_player_vel();
                (pv[0] * pv[0] + pv[2] * pv[2]).sqrt()
            };
            let cop_dist: f32 = self
                .get_npcs()
                .nearest_police_distance(self.get_vehicles(), player_pos_latest);
            if cop_dist < 8.0 && p_speed < 3.2 {
                let bp: f32 = (self.get_profile().get_busted_progress() + real_dt * 0.48).min(1.0);
                self.get_mut_profile().set_busted_progress(bp);
                if bp >= 1.0 {
                    self.trigger_penalty_overlay(true);
                    return;
                }
            } else {
                let bp: f32 = (self.get_profile().get_busted_progress() - real_dt * 0.6).max(0.0);
                self.get_mut_profile().set_busted_progress(bp);
            }
        } else {
            self.get_mut_profile().set_busted_progress(0.0);
        }
        let alive_bounties: usize = self.get_npcs().alive_bounty_count();
        let active_mission_kind: Option<MissionKind> = self
            .get_missions()
            .get_active()
            .map(|m: ActiveMission| m.get_kind());
        let ppos_mission: [f32; 3] = self.get_player_pos();
        let m_out: MissionTickOutcome = self.get_mut_missions().step(
            sim_dt,
            ppos_mission,
            wanted_now,
            veh_ev.get_stunt_completed(),
            alive_bounties,
        );
        if m_out.get_checkpoint_hit() {
            let _: u32 = self.get_mut_profile().register_combo_action(false);
            self.get_audio().play(SoundEvent::CashChime);
        }
        if m_out.get_completed_reward() > 0 {
            let mult: u32 = self.get_mut_profile().register_combo_action(true);
            let rew: u32 = m_out.get_completed_reward() + (mult - 1) * 500;
            self.set_cash(self.get_cash().saturating_add(rew));
            let rep_delta: i32 = match active_mission_kind {
                Some(
                    MissionKind::BankHeist | MissionKind::ArmoredTruck | MissionKind::PoliceEscape,
                ) => -12,
                _ => 15,
            };
            self.get_mut_profile().adjust_reputation(rep_delta);
            self.get_audio().play(SoundEvent::CashChime);
            self.show_toast(format!(
                "MISSION PASSED! +${} [{}]",
                rew,
                self.get_profile().reputation_title()
            ));
        } else if m_out.get_failed() {
            self.show_toast(TOAST_MISSION_FAILED.to_string());
        }
        self.get_mut_vfx().step(sim_dt);
        if wanted_now > 0 {
            let st: f32 = self.get_siren_timer() - real_dt;
            if st <= 0.0 {
                self.get_audio().play(SoundEvent::SirenChirp);
                self.set_siren_timer(1.8);
            } else {
                self.set_siren_timer(st);
            }
        }
        if self.get_radio_on() {
            let rt: f32 = self.get_radio_timer() - real_dt;
            if rt <= 0.0 {
                self.get_audio().play(SoundEvent::SynthwaveNote);
                self.set_radio_timer(0.62);
            } else {
                self.set_radio_timer(rt);
            }
        }
    }

    /// Renders the hardware Metal PBR 3D world and 2D Lobby/Pause/HUD overlay for the current frame.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame interpolation alpha.
    /// - `&mut GameRenderContext<'_>` - Active frame render context.
    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let size: Size = ctx.viewport_size();
        let vp_w: f32 = size.get_width().max(64.0);
        let vp_h: f32 = size.get_height().max(64.0);
        self.set_last_vp([vp_w, vp_h]);
        let cam: CameraParams = self.compute_camera();
        let draw_body: bool = self.get_phase() != GamePhase::Lobby
            && self.get_active_vehicle().is_none()
            && self.get_input_tracker().get_camera_mode() == CameraMode::ThirdPerson;
        let params: CityRenderParams = CityRenderParams {
            vp_w,
            vp_h,
            camera: cam,
            time_of_day: self.get_time_of_day(),
            weather: self.get_weather(),
            lightning_flash: self.get_lightning_flash(),
            anim_time: self.get_anim_time(),
            player_pos: self.get_player_pos(),
            player_yaw: self.get_player_yaw(),
            player_walk_cycle: self.get_profile().get_walk_cycle(),
            player_protagonist: self.get_profile().get_protagonist(),
            draw_player_body: draw_body,
            active_mission: self.get_missions().get_active(),
        };
        let stats: RenderStats = if ctx.is_direct_gpu_active() {
            if let Some(mut renderer) = self.get_mut_renderer().take() {
                let world_view: RenderWorldView<'_> = RenderWorldView::new(
                    self.get_city(),
                    self.get_vehicles(),
                    self.get_npcs(),
                    self.get_combat(),
                    self.get_vfx(),
                    self.get_street_props().as_slice(),
                );
                let st: RenderStats = renderer.submit(ctx, world_view, params);
                self.set_renderer(Some(renderer));
                st
            } else {
                RenderStats::new(0, 0, 0, 0)
            }
        } else {
            RenderStats::new(0, 0, 0, 0)
        };
        self.set_last_stats(stats);
        let pp: [f32; 3] = self.get_player_pos();
        let armed: bool = self.get_combat().active_weapon().get_kind() != WeaponKind::Fists;
        let prompt: String = if let Some((svc, dist)) = self.get_city().nearest_service(pp)
            && dist <= svc.get_radius()
        {
            svc.get_label().to_string()
        } else if self.get_active_vehicle().is_none()
            && self
                .get_vehicles()
                .nearest_enterable(pp, VEHICLE_ENTER_RADIUS)
                .is_some()
        {
            PROMPT_ENTER_VEHICLE.to_string()
        } else if self.get_active_vehicle().is_none()
            && let Some((_, npc_prompt)) = self.get_npcs().nearest_interactable(pp, armed)
        {
            npc_prompt.to_string()
        } else {
            String::new()
        };
        let district_name: &'static str = self.get_city().district_at(pp[0], pp[2]).name();
        let safe_top: f32 = self.effective_safe_top(vp_w, vp_h);
        let snap: HudSnapshot = HudSnapshot {
            phase: self.get_phase(),
            vp_w,
            vp_h,
            safe_top,
            player_pos: pp,
            player_yaw: self.get_player_yaw(),
            health: self.get_player_health(),
            armor: self.get_player_armor(),
            profile: self.get_profile(),
            cash: self.get_cash(),
            wanted: self.get_npcs().get_wanted(),
            time_of_day: self.get_time_of_day(),
            weather: self.get_weather(),
            start_district: self.get_start_district(),
            district_name,
            fps: self.get_fps_smooth(),
            pointer_locked: self.get_input_tracker().get_pointer_locked(),
            show_help: self.get_show_help(),
            show_debug: self.get_show_debug(),
            console_open: self.get_console_open(),
            console_text: self.get_console_text().clone(),
            toast_text: self.get_toast_text().clone(),
            prompt_text: prompt,
            active_vehicle: self.get_active_vehicle(),
            active_mission: self.get_missions().get_active(),
            stats,
            anim_time: self.get_anim_time(),
            damage_flash: self.get_vfx().get_damage_flash(),
            touch_active: Self::is_mobile_controls(vp_w),
            touch_move_active: self.get_touch_move_active(),
            touch_move_origin: self.get_touch_move_origin(),
            touch_move_vec: self.get_touch_move_vec(),
        };
        GtaHudRenderer::render(
            ctx,
            self.get_city(),
            self.get_vehicles(),
            self.get_npcs(),
            self.get_combat(),
            &snap,
        );
    }
}
