use super::*;

/// Inherent implementation of [`ViceScene`].
impl ViceScene {
    /// Constructs a complete playable 3072m Manhattan world starting in the animated 3D Main Lobby.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, initializes in fast headless mode with in-memory save storage.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ViceScene`].
    pub fn create(headless: bool) -> Self {
        let storage: SaveStorage = if headless {
            SaveStorage::in_memory()
        } else {
            SaveStorage::platform_default()
        };
        Self::create_with_storage(headless, storage)
    }

    /// Constructs a Manhattan scene bound to an explicit [`SaveStorage`] backend (for tests or custom directories).
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, disables native OS audio output and pointer locking.
    /// - `SaveStorage` - Persistent or in-memory save/settings storage coordinator.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized [`ViceScene`].
    pub fn create_with_storage(headless: bool, storage: SaveStorage) -> Self {
        let city: Arc<CityWorld> = Arc::new(CityWorld::generate());
        let street_props: Vec<StreetProp> = city.get_initial_street_props().clone();
        let pickups: Vec<WorldPickup> = city.get_initial_pickups().clone();
        let vehicles: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
        let npcs: NpcSystem = NpcSystem::spawn_crowd(&city);
        let renderer: GpuCityRenderer = GpuCityRenderer::create(&city, headless);
        let settings: GameSettings = storage.load_settings();
        let save_summaries: [SaveSlotSummary; SAVE_SLOT_COUNT] = storage.slot_summaries();
        let mut input_tracker: GtaInputTracker = GtaInputTracker::create(headless);
        input_tracker.set_cam_pitch(INITIAL_CAMERA_PITCH_RAD);
        input_tracker.apply_settings(settings.get_mouse_sensitivity(), settings.get_invert_y());
        let audio: AudioEngine = AudioEngine::create(headless);
        audio.apply_settings(
            settings.get_master_volume(),
            settings.get_sfx_volume(),
            settings.get_radio_volume(),
            settings.get_muted(),
        );
        let initial_district: District = District::Downtown;
        let initial_mask: u16 = 1_u16 << (initial_district as u16);
        Self {
            city,
            street_props,
            pickups,
            vehicles,
            npcs,
            combat: CombatSystem::new_loaded(),
            missions: MissionManager::default(),
            vfx: VfxSystem::default(),
            input_tracker,
            audio,
            cheats: CheatState::default(),
            settings,
            storage,
            save_summaries,
            garage_vehicles: vec![VehicleKind::Lambo, VehicleKind::Mustang, VehicleKind::Bike],
            renderer: Some(renderer),
            phase: GamePhase::Lobby,
            active_modal: MenuModal::None,
            settings_cursor: 0,
            save_cursor: 0,
            overlay_timer: 0.0,
            start_district: initial_district,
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
            play_time_secs: 0.0,
            autosave_timer: AUTOSAVE_INTERVAL_SECS,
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
            show_debug: false,
            console_open: false,
            console_text: String::new(),
            toast_text: TOAST_WELCOME.to_string(),
            toast_timer: 6.0,
            achievement_banner: String::new(),
            achievement_timer: 0.0,
            discovered_districts_mask: initial_mask,
            achievements_mask: 0,
            weapons_fired_mask: 0,
            peak_wanted_stars: 0,
            custom_waypoint: None,
            waypoint_landmark_cursor: 0,
            gps_route_cache: Vec::with_capacity(6),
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
        IS_NATIVE_MOBILE_OS || vp_w < 920.0
    }

    /// Binds the live OS or browser safe-area signal so top HUD elements avoid system status bars.
    ///
    /// # Arguments
    ///
    /// - `Signal<SafeAreaInsets>` - Live signal from `App::safe_area_signal()`.
    pub fn bind_safe_area_signal(&mut self, sig: Signal<SafeAreaInsets>) {
        self.set_safe_area_signal(Some(sig));
    }

    /// Returns whether desktop pointer lock should be requested for `vp_w`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active viewport width in logical points.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only on non-mobile viewports where mouse-look pointer lock is intended.
    pub fn should_lock_pointer_for_viewport(vp_w: f32) -> bool {
        !Self::is_mobile_controls(vp_w)
    }

    /// Locks pointer capture only when running in desktop mouse-look mode, keeping touch devices unlocked.
    fn lock_pointer_if_desktop(&mut self) {
        let [vp_w, _]: [f32; 2] = self.get_last_vp();
        if Self::should_lock_pointer_for_viewport(vp_w) {
            self.get_mut_input_tracker().lock_pointer();
        } else {
            self.get_mut_input_tracker().unlock_pointer();
        }
    }

    /// Computes effective top safe-area inset in logical points, respecting real browser insets without fake web floors.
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
            .try_get_safe_area_signal()
            .as_ref()
            .map(|sig: &Signal<SafeAreaInsets>| sig.get_untracked().get_top())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        let floor: f32 = if IS_NATIVE_MOBILE_OS {
            if vp_h > vp_w && vp_w < 920.0 {
                48.0
            } else if vp_w >= vp_h && vp_h < 540.0 {
                28.0
            } else {
                0.0
            }
        } else {
            0.0
        };
        live.max(floor).min((vp_h.max(240.0) * 0.16).max(0.0))
    }

    /// Computes effective bottom safe-area inset in logical points, respecting real browser insets without fake web floors.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Sanitized bottom inset clamped to 14% of viewport height.
    pub fn effective_safe_bottom(&self, vp_w: f32, vp_h: f32) -> f32 {
        let live: f32 = self
            .try_get_safe_area_signal()
            .as_ref()
            .map(|sig: &Signal<SafeAreaInsets>| sig.get_untracked().get_bottom())
            .filter(|v: &f32| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        let floor: f32 = if IS_NATIVE_MOBILE_OS && vp_h > vp_w && vp_w < 920.0 {
            34.0
        } else {
            0.0
        };
        live.max(floor).min((vp_h.max(240.0) * 0.14).max(0.0))
    }

    /// Captures the current live simulation state into a versioned [`SaveSlotData`] snapshot.
    ///
    /// # Arguments
    ///
    /// - `u8` - Target save slot index (`0..SAVE_SLOT_COUNT`).
    ///
    /// # Returns
    ///
    /// - `SaveSlotData` - Complete save snapshot ready for serialization.
    pub fn build_save_snapshot(&self, slot: u8) -> SaveSlotData {
        let pos: [f32; 3] = self.get_player_pos();
        let district: District = self.get_city().district_at(pos[0], pos[2]);
        let profile: PlayerProfile = self.get_profile();
        let (wp_active, wp_xz): (bool, [f32; 2]) = match self.get_custom_waypoint() {
            Some(wp) => (true, wp),
            None => (false, [0.0, 0.0]),
        };
        let mut data: SaveSlotData = SaveSlotData::default();
        data.set_schema_version(SAVE_SCHEMA_VERSION);
        data.set_slot_index(slot.min((SAVE_SLOT_COUNT - 1) as u8));
        data.set_timestamp_secs(Self::current_unix_secs());
        data.set_play_time_secs(self.get_play_time_secs());
        data.set_protagonist(profile.get_protagonist());
        data.set_district(district);
        data.set_player_pos(pos);
        data.set_player_yaw(self.get_player_yaw());
        data.set_health(self.get_player_health());
        data.set_armor(self.get_player_armor());
        data.set_cash(self.get_cash());
        data.set_skills(profile.get_skills());
        data.set_reputation(profile.get_reputation());
        data.set_stunt_count(profile.get_stunt_count());
        data.set_kill_streak(profile.get_kill_streak());
        data.set_wasted_count(profile.get_wasted_count());
        data.set_busted_count(profile.get_busted_count());
        data.set_time_of_day((self.get_time_of_day() * 24.0).rem_euclid(24.0));
        data.set_weather(self.get_weather());
        data.set_active_weapon_slot(self.get_combat().get_active_slot());
        data.set_missions_completed(self.get_missions().get_completed_count());
        data.set_next_mission_idx(self.get_missions().get_next_mission_idx());
        data.set_discovered_districts_mask(self.get_discovered_districts_mask());
        data.set_achievements_mask(self.get_achievements_mask());
        data.set_garage_vehicles(self.get_garage_vehicles().clone());
        data.set_custom_waypoint_active(wp_active);
        data.set_custom_waypoint_xz(wp_xz);
        data.sanitize();
        data
    }

    /// Saves current game progress atomically to `slot` (`0` = Autosave, `1..=3` = Manual).
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Persistence status.
    pub fn save_to_slot(&mut self, slot: u8) -> Result<(), SaveLoadError> {
        let data: SaveSlotData = self.build_save_snapshot(slot);
        let res: Result<(), SaveLoadError> = self.get_mut_storage().save_slot(slot, &data);
        self.set_save_summaries(self.get_storage().slot_summaries());
        if res.is_ok() {
            self.get_audio().play(SoundEvent::CashChime);
            self.show_toast(TOAST_SAVE_OK.to_string());
        } else {
            self.show_toast(TOAST_SAVE_FAIL.to_string());
        }
        res
    }

    /// Loads saved game progress from `slot`, restoring player position, stats, garage, and world state.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Load status.
    pub fn load_from_slot(&mut self, slot: u8) -> Result<(), SaveLoadError> {
        let loaded: SaveSlotData = self.get_storage().load_slot(slot)?;
        self.set_play_time_secs(loaded.get_play_time_secs());
        self.set_start_district(loaded.get_district());
        let mut prof: PlayerProfile = PlayerProfile::create(loaded.get_protagonist());
        prof.set_skills(loaded.get_skills());
        prof.set_reputation(loaded.get_reputation());
        prof.set_stunt_count(loaded.get_stunt_count());
        prof.set_kill_streak(loaded.get_kill_streak());
        prof.set_wasted_count(loaded.get_wasted_count());
        prof.set_busted_count(loaded.get_busted_count());
        self.set_profile(prof);
        self.set_player_pos(loaded.get_player_pos());
        self.set_player_vel([0.0, 0.0, 0.0]);
        self.set_player_yaw(loaded.get_player_yaw());
        self.set_player_health(loaded.get_health().max(10.0));
        self.set_player_armor(loaded.get_armor());
        self.set_cash(loaded.get_cash());
        self.set_active_vehicle(None);
        self.set_time_of_day((loaded.get_time_of_day() / 24.0).rem_euclid(1.0));
        self.set_weather(loaded.get_weather());
        self.get_mut_combat()
            .select_slot(loaded.get_active_weapon_slot());
        self.get_mut_missions()
            .set_completed_count(loaded.get_missions_completed());
        self.get_mut_missions()
            .set_next_mission_idx(loaded.get_next_mission_idx());
        self.set_discovered_districts_mask(loaded.get_discovered_districts_mask());
        self.set_achievements_mask(loaded.get_achievements_mask());
        self.set_garage_vehicles(loaded.get_garage_vehicles().clone());
        if loaded.get_custom_waypoint_active() {
            self.set_custom_waypoint(Some(loaded.get_custom_waypoint_xz()));
        } else {
            self.set_custom_waypoint(None);
        }
        self.get_mut_npcs().clear_wanted();
        self.set_active_modal(MenuModal::None);
        self.set_phase(GamePhase::Playing);
        self.lock_pointer_if_desktop();
        self.get_audio().play(SoundEvent::CashChime);
        self.show_toast(format!(
            "Loaded Slot {} - {} ({})",
            slot,
            loaded.get_protagonist().name(),
            loaded.get_district().name()
        ));
        Ok(())
    }

    /// Loads the most recently saved occupied slot, returning `true` on success.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a saved game was loaded.
    pub fn continue_latest_save(&mut self) -> bool {
        if let Some(slot) = self.get_storage().latest_occupied_slot() {
            self.load_from_slot(slot).is_ok()
        } else {
            false
        }
    }

    /// Deletes a save slot and refreshes cached lobby/menu slot summaries.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index to erase.
    pub fn delete_save_slot(&mut self, slot: u8) {
        self.get_mut_storage().delete_slot(slot);
        self.set_save_summaries(self.get_storage().slot_summaries());
        self.show_toast(TOAST_SLOT_CLEARED.to_string());
    }

    /// Applies current [`GameSettings`] to live audio/input subsystems and persists them to storage.
    pub fn apply_and_persist_settings(&mut self) {
        let mut st: GameSettings = self.get_settings();
        st.sanitize();
        self.set_settings(st);
        self.get_audio().apply_settings(
            st.get_master_volume(),
            st.get_sfx_volume(),
            st.get_radio_volume(),
            st.get_muted(),
        );
        self.get_mut_input_tracker()
            .apply_settings(st.get_mouse_sensitivity(), st.get_invert_y());
        let _: Result<(), SaveLoadError> = self.get_mut_storage().save_settings(&st);
    }

    /// Returns the current Unix UTC timestamp in seconds (or `0` on `wasm32`).
    ///
    /// # Returns
    ///
    /// - `u64` - Unix timestamp seconds.
    fn current_unix_secs() -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d: Duration| d.as_secs())
                .unwrap_or(0)
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// Attempts to unlock an achievement, displaying a gold banner when newly earned.
    ///
    /// # Arguments
    ///
    /// - `AchievementId` - Achievement identifier to unlock.
    pub fn unlock_achievement(&mut self, id: AchievementId) {
        let (next_mask, newly): (u32, bool) =
            AchievementId::unlock(self.get_achievements_mask(), id);
        if newly {
            self.set_achievements_mask(next_mask);
            self.set_achievement_banner(format!("ACHIEVEMENT UNLOCKED: {}", id.title()));
            self.set_achievement_timer(4.5);
            self.get_audio().play(SoundEvent::CashChime);
        }
    }

    /// Evaluates progression milestones and unlocks any newly satisfied Manhattan achievements.
    fn check_progression_achievements(&mut self) {
        if self.get_cash() >= 50_000 {
            self.unlock_achievement(AchievementId::HighRoller);
        }
        if self.get_profile().get_stunt_count() >= 3 {
            self.unlock_achievement(AchievementId::StuntMaster);
        }
        if self.get_missions().get_completed_count() >= 5 {
            self.unlock_achievement(AchievementId::MissionVeteran);
        }
        if self.get_profile().get_kill_streak() >= 5 {
            self.unlock_achievement(AchievementId::Marksman);
        }
        if self.get_profile().get_drift_combo_cash() >= 90 {
            self.unlock_achievement(AchievementId::DriftKing);
        }
        if self.get_discovered_districts_mask().count_ones() >= 10 {
            self.unlock_achievement(AchievementId::WorldExplorer);
        }
        if self.get_weapons_fired_mask().count_ones() >= 6 {
            self.unlock_achievement(AchievementId::ArsenalMaster);
        }
        let stars: u8 = self.get_npcs().get_wanted().get_stars();
        if stars > self.get_peak_wanted_stars() {
            self.set_peak_wanted_stars(stars);
        }
        if self.get_peak_wanted_stars() >= 5 && stars == 0 {
            self.unlock_achievement(AchievementId::FiveStarSurvivor);
            self.set_peak_wanted_stars(0);
        }
    }

    /// Launches active gameplay from the Main Lobby at the chosen district, protagonist, and weather.
    pub fn start_from_lobby(&mut self) {
        let spawn: [f32; 3] = self.get_start_district().spawn_point();
        self.set_player_pos(spawn);
        self.set_player_vel([0.0; 3]);
        self.set_active_vehicle(None);
        self.set_active_modal(MenuModal::None);
        self.get_mut_input_tracker()
            .set_cam_pitch(INITIAL_CAMERA_PITCH_RAD);
        self.set_phase(GamePhase::Playing);
        self.lock_pointer_if_desktop();
        self.get_audio().play(SoundEvent::CashChime);
        self.show_toast(format!(
            "{} deployed to {} ({})",
            self.get_profile().get_protagonist().name(),
            self.get_start_district().name(),
            self.get_weather().name()
        ));
    }

    /// Cycles the starting/fast-travel district across all 10 Manhattan districts.
    pub fn cycle_district(&mut self) {
        let cur: District = self.get_start_district();
        let idx: usize = ALL_DISTRICTS
            .iter()
            .position(|d: &District| *d == cur)
            .unwrap_or(0);
        let next: District = ALL_DISTRICTS[(idx + 1) % ALL_DISTRICTS.len()];
        self.set_start_district(next);
        if self.get_phase() != GamePhase::Lobby {
            self.teleport_player_xz(next.spawn_point()[0], next.spawn_point()[2]);
            self.show_toast(format!("Fast Travel: {}", next.name()));
        }
    }

    /// Teleports the player (and active vehicle if seated) safely onto ground at `(tx, tz)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Destination world X coordinate.
    /// - `f32` - Destination world Z coordinate.
    pub fn teleport_player_xz(&mut self, tx: f32, tz: f32) {
        let gy: f32 = self.get_city().ground_height_at(tx, tz) + 0.25;
        self.set_player_pos([tx, gy, tz]);
        self.set_player_vel([0.0, 0.0, 0.0]);
        if let Some(v_idx) = self.get_active_vehicle()
            && let Some(v) = self.get_mut_vehicles().get_mut_vehicles().get_mut(v_idx)
        {
            v.set_pos([tx, gy, tz]);
            v.set_vel([0.0, 0.0, 0.0]);
        }
    }

    /// Cycles the custom GPS navigation waypoint through all 12 iconic landmarks (or clears on wrap).
    pub fn cycle_custom_waypoint(&mut self) {
        let cur: usize = self.get_waypoint_landmark_cursor();
        if cur >= ALL_LANDMARKS.len() {
            self.set_custom_waypoint(None);
            self.set_waypoint_landmark_cursor(0);
            self.show_toast(TOAST_WAYPOINT_CLEARED.to_string());
        } else {
            let lm: Landmark = ALL_LANDMARKS[cur];
            let p: [f32; 3] = lm.get_pos();
            self.set_custom_waypoint(Some([p[0], p[2]]));
            self.set_waypoint_landmark_cursor(cur + 1);
            self.show_toast(format!(
                "GPS Waypoint: {} ({})",
                lm.get_name(),
                lm.get_district().name()
            ));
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

    /// Executes any built-in [`CheatAction`] from the interactive Trainer, classic code detector, or console.
    ///
    /// # Arguments
    ///
    /// - `CheatAction` - Cheat action to apply immediately.
    pub fn execute_cheat_action(&mut self, action: CheatAction) {
        if matches!(action, CheatAction::TogglePhotoMode) {
            if self.get_cheats().get_photo().get_active() {
                self.get_mut_cheats().get_mut_photo().exit();
                self.show_toast(TOAST_PHOTO_EXIT.to_string());
            } else {
                let cam: CameraParams = self.compute_camera();
                let yaw: f32 = self.get_input_tracker().get_cam_yaw();
                let pitch: f32 = self.get_input_tracker().get_cam_pitch();
                self.get_mut_cheats()
                    .get_mut_photo()
                    .enter_from(cam.get_eye(), yaw, pitch);
                self.get_mut_cheats().set_trainer_open(false);
                self.set_active_modal(MenuModal::None);
                self.set_phase(GamePhase::Playing);
                self.get_mut_input_tracker().unlock_pointer();
                self.unlock_achievement(AchievementId::PhotoArtist);
                self.get_mut_cheats().record_activation(TOAST_PHOTO_ENTER);
                self.show_toast(TOAST_PHOTO_ENTER.to_string());
            }
            return;
        }
        if let Some(flag_label) = self.get_mut_cheats().apply_flag_action(action) {
            if matches!(action, CheatAction::ToggleNeverWanted)
                && self.get_cheats().get_never_wanted()
            {
                self.get_mut_npcs().clear_wanted();
            }
            self.get_audio().play(SoundEvent::CashChime);
            self.show_toast(flag_label.to_string());
            return;
        }
        match action {
            CheatAction::FullHealArmor => {
                self.set_player_health(100.0);
                self.set_player_armor(100.0);
                if let Some(v_idx) = self.get_active_vehicle() {
                    self.get_mut_vehicles().repair_vehicle(v_idx);
                }
                self.get_mut_cheats().record_activation(TOAST_CHEAT_HEAL);
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(TOAST_CHEAT_HEAL.to_string());
            }
            CheatAction::SpawnVehicle(kind) => {
                let yaw: f32 = self.get_input_tracker().get_cam_yaw();
                let pp: [f32; 3] = self.get_player_pos();
                let sp: [f32; 3] = [
                    pp[0] + yaw.sin() * 6.5,
                    pp[1] + 0.30,
                    pp[2] + yaw.cos() * 6.5,
                ];
                let _: usize =
                    self.get_mut_vehicles()
                        .spawn_vehicle(kind, VehicleRole::PlayerSpawn, sp, yaw);
                if !self.get_garage_vehicles().contains(&kind) {
                    self.get_mut_garage_vehicles().push(kind);
                }
                self.get_mut_cheats().record_activation(kind.name());
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(format!("CHEAT: Spawned {}", kind.name()));
            }
            CheatAction::RepairAndBoostVehicle => {
                if let Some(v_idx) = self.get_active_vehicle() {
                    self.get_mut_vehicles().repair_and_boost(v_idx);
                    self.get_mut_cheats().record_activation(TOAST_CHEAT_REPAIR);
                    self.get_audio().play(SoundEvent::NitroBoost);
                    self.show_toast(TOAST_CHEAT_REPAIR.to_string());
                } else {
                    self.show_toast(TOAST_NEED_VEHICLE.to_string());
                }
            }
            CheatAction::GiveAllWeapons => {
                self.get_mut_combat().refill_all_ammo();
                self.get_mut_cheats().record_activation(TOAST_CHEAT_WEAPONS);
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(TOAST_CHEAT_WEAPONS.to_string());
            }
            CheatAction::MaxCash => {
                self.set_cash(self.get_cash().saturating_add(CHEAT_MAX_CASH_GRANT));
                self.check_progression_achievements();
                self.get_mut_cheats().record_activation(TOAST_CHEAT_CASH);
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(TOAST_CHEAT_CASH.to_string());
            }
            CheatAction::SetWeather(w) => {
                self.set_weather(w);
                self.get_mut_cheats().record_activation(w.name());
                self.show_toast(format!("CHEAT: Weather set to {}", w.name()));
            }
            CheatAction::SetTimeHour(h) => {
                let norm_h: f32 = h.rem_euclid(24.0);
                self.set_time_of_day(norm_h / 24.0);
                let total_mins: u32 = ((norm_h * 60.0).round() as u32) % (24 * 60);
                let hh: u32 = total_mins / 60;
                let mm: u32 = total_mins % 60;
                let label: String = format!("CHEAT: Time set to {hh:02}:{mm:02}");
                self.get_mut_cheats().record_activation(&label);
                self.show_toast(label);
            }
            CheatAction::SetWantedStars(stars) => {
                if stars > 0 {
                    self.get_mut_cheats().set_never_wanted(false);
                }
                self.get_mut_npcs().set_wanted_stars(stars);
                self.show_toast(format!("CHEAT: Wanted Level set to {} Stars", stars));
            }
            CheatAction::TeleportDistrict(d) => {
                let sp: [f32; 3] = d.spawn_point();
                self.teleport_player_xz(sp[0], sp[2]);
                self.show_toast(format!("CHEAT: Teleported to {}", d.name()));
            }
            CheatAction::TeleportLandmark(idx) => {
                if let Some(lm) = ALL_LANDMARKS.get(idx) {
                    let p: [f32; 3] = lm.get_pos();
                    self.teleport_player_xz(p[0], p[2]);
                    self.show_toast(format!("CHEAT: Teleported to {}", lm.get_name()));
                }
            }
            CheatAction::TeleportWaypoint => {
                if let Some(wp) = self.get_custom_waypoint() {
                    self.teleport_player_xz(wp[0], wp[1]);
                    self.show_toast(format!(
                        "CHEAT: Teleported to GPS ({:.0}, {:.0})",
                        wp[0], wp[1]
                    ));
                } else if let Some(m) = self.get_missions().get_active() {
                    let tp: [f32; 3] = m.get_target_pos();
                    self.teleport_player_xz(tp[0], tp[2]);
                    self.show_toast(format!("CHEAT: Teleported to {}", m.get_title()));
                } else {
                    self.show_toast(TOAST_NO_WAYPOINT.to_string());
                }
            }
            _ => {}
        }
    }

    /// Executes a typed slash command string against the live Manhattan simulation.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw slash command text.
    pub fn execute_command(&mut self, raw: &str) {
        let cmd: SlashCommand = MissionManager::parse_command(raw);
        match cmd {
            SlashCommand::SpawnCar(kind) => {
                self.execute_cheat_action(CheatAction::SpawnVehicle(kind))
            }
            SlashCommand::SetWanted(stars) => {
                self.execute_cheat_action(CheatAction::SetWantedStars(stars));
            }
            SlashCommand::SetTime(hour) => {
                self.execute_cheat_action(CheatAction::SetTimeHour(hour))
            }
            SlashCommand::SetWeather(rain) => {
                let w: WeatherKind = if rain {
                    WeatherKind::Thunderstorm
                } else {
                    WeatherKind::Clear
                };
                self.execute_cheat_action(CheatAction::SetWeather(w));
            }
            SlashCommand::Teleport(tx, tz) => {
                self.teleport_player_xz(tx, tz);
                self.show_toast(format!("Teleported to ({:.0}, {:.0})", tx, tz));
            }
            SlashCommand::Heal => self.execute_cheat_action(CheatAction::FullHealArmor),
            SlashCommand::AddMoney(amt) => {
                self.set_cash(self.get_cash().saturating_add(amt));
                self.get_audio().play(SoundEvent::CashChime);
                self.show_toast(format!("Added ${}", amt));
            }
            SlashCommand::GiveWeapons => self.execute_cheat_action(CheatAction::GiveAllWeapons),
            SlashCommand::StartMission => self.start_mission(),
            SlashCommand::ToggleGod => self.execute_cheat_action(CheatAction::ToggleGodMode),
            SlashCommand::TogglePhoto => self.execute_cheat_action(CheatAction::TogglePhotoMode),
            SlashCommand::SaveGame => {
                let _: Result<(), SaveLoadError> = self.save_to_slot(1);
            }
            SlashCommand::LoadGame => {
                if self.load_from_slot(1).is_err() {
                    self.show_toast(TOAST_LOAD_FAIL.to_string());
                }
            }
            SlashCommand::OpenTrainer => {
                self.get_mut_cheats().set_trainer_open(true);
                self.get_mut_input_tracker().unlock_pointer();
            }
            SlashCommand::Unknown => {
                self.show_toast(TOAST_CMD_UNKNOWN.to_string());
            }
        }
    }

    /// Launches the next Manhattan mission and sets up mission-specific entities (including Rampage waves).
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
            MissionKind::Rampage => {
                let city_ref: Arc<CityWorld> = Arc::clone(self.get_city());
                self.get_mut_npcs()
                    .spawn_rampage_raiders(&city_ref, mission.get_target_pos(), 8);
                self.get_mut_combat().refill_all_ammo();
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
            if (role == VehicleRole::Traffic || role == VehicleRole::PolicePursuit)
                && !self.get_cheats().get_never_wanted()
            {
                let mul: f32 = self.get_profile().crime_heat_multiplier();
                self.get_mut_npcs().add_crime_heat(110.0 * mul);
                self.get_mut_profile().adjust_reputation(-6);
            }
            self.get_mut_vehicles().get_mut_vehicles()[v_idx].set_role(VehicleRole::PlayerSpawn);
            self.set_active_vehicle(Some(v_idx));
            self.get_mut_input_tracker().set_cam_yaw(vyaw);
            if !self.get_garage_vehicles().contains(&kind) {
                self.get_mut_garage_vehicles().push(kind);
            }
            self.unlock_achievement(AchievementId::FirstRide);
            if kind == VehicleKind::Helicopter {
                self.unlock_achievement(AchievementId::SkyCaptain);
            } else if kind == VehicleKind::Speedboat {
                self.unlock_achievement(AchievementId::SeaWolf);
            }
            self.get_audio().play(SoundEvent::CarHorn);
            self.show_toast(format!("Entered {}", kind.name()));
        }
    }

    /// Triggers an explosion at `pos` with hit-stop, camera shockwave, chain barrel detonation, and splash damage.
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
        self.set_hit_stop_timer(self.get_hit_stop_timer().max(0.065));
        self.set_screen_shake((self.get_screen_shake() + 1.15).min(1.8));
        self.set_fov_kick((self.get_fov_kick() + 5.5).min(10.0));
        if !self.get_cheats().get_never_wanted() {
            let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
            self.get_mut_npcs().add_crime_heat(130.0 * heat_mul);
        }
        let v_count: usize = self.get_vehicles().get_vehicles().len();
        let active_v: Option<usize> = self.get_active_vehicle();
        let indestruct: bool = self.get_cheats().get_vehicle_indestructible();
        for i in 0..v_count {
            if indestruct && active_v == Some(i) {
                continue;
            }
            let vp: [f32; 3] = self.get_vehicles().get_vehicles()[i].get_pos();
            let d: f32 = ((vp[0] - ep[0]).powi(2) + (vp[2] - ep[2]).powi(2)).sqrt();
            if d < rad {
                let falloff: f32 = 1.0 - (d / rad);
                let _: bool = self.get_mut_vehicles().apply_damage(i, dmg * falloff);
            }
        }
        let prop_count: usize = self.get_street_props().len();
        for si in 0..prop_count {
            let sp: StreetProp = self.get_street_props()[si];
            if sp.get_kind() == StreetPropKind::FuelBarrel && !sp.get_exploded() {
                let pos: [f32; 3] = sp.get_pos();
                let d: f32 = ((pos[0] - ep[0]).powi(2) + (pos[2] - ep[2]).powi(2)).sqrt();
                if d < rad {
                    self.get_mut_street_props()[si].set_exploded(true);
                    self.get_mut_vfx().spawn_explosion(pos);
                }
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

    /// Computes camera eye, forward look direction, and dynamic FOV across Lobby, Photo Mode, and all 4 gameplay perspectives.
    ///
    /// # Returns
    ///
    /// - `CameraParams` - Camera pose and FOV.
    fn compute_camera(&self) -> CameraParams {
        if self.get_phase() == GamePhase::Lobby {
            let ang: f32 = self.get_anim_time() * 0.13;
            let rad: f32 = LOBBY_CAMERA_RADIUS;
            let eye: [f32; 3] = [
                ang.cos() * rad,
                74.0 + (ang * 2.0).sin() * 8.0,
                ang.sin() * rad,
            ];
            let target: [f32; 3] = [0.0, 24.0, 0.0];
            let dx: f32 = target[0] - eye[0];
            let dy: f32 = target[1] - eye[1];
            let dz: f32 = target[2] - eye[2];
            let len: f32 = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
            return CameraParams::new(eye, [dx / len, dy / len, dz / len], LOBBY_CAMERA_FOV_DEG);
        }
        if self.get_cheats().get_photo().get_active() {
            let photo: PhotoModeState = self.get_cheats().get_photo();
            return CameraParams::new(
                photo.get_cam_pos(),
                photo.forward_vec(),
                photo.get_fov_deg(),
            );
        }
        let raw_fov: f32 = self.get_settings().get_fov_deg();
        let base_fov: f32 = if (raw_fov - SETTINGS_DEFAULT_FOV_DEG).abs() < 0.1 {
            DEFAULT_GAMEPLAY_FOV_DEG
        } else {
            raw_fov.clamp(55.0, 105.0)
        };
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
            let fov: f32 =
                (base_fov + v.get_speed() * 0.22 + self.get_fov_kick()).clamp(55.0, 108.0);
            if mode == CameraMode::Cinematic {
                let sweep: f32 = v.get_yaw() + 0.58 + (t * 0.45).sin() * 0.24;
                let eye: [f32; 3] = [
                    vp[0] - sweep.sin() * 9.4,
                    vp[1] + 2.15,
                    vp[2] - sweep.cos() * 9.4,
                ];
                let tx: f32 = vp[0] - eye[0];
                let ty: f32 = vp[1] + 1.15 - eye[1];
                let tz: f32 = vp[2] - eye[2];
                let len: f32 = (tx * tx + ty * ty + tz * tz).sqrt().max(1e-4);
                return CameraParams::new(eye, [tx / len, ty / len, tz / len], 66.0);
            }
            let eye: [f32; 3] = match mode {
                CameraMode::ThirdPerson => {
                    let dist: f32 = if v.get_kind() == VehicleKind::Helicopter {
                        13.0
                    } else if v.get_kind().is_six_wheeler() {
                        10.6
                    } else if v.get_kind().is_motorcycle() {
                        5.8
                    } else {
                        7.8
                    };
                    let height: f32 = if v.get_kind() == VehicleKind::Helicopter {
                        4.4
                    } else if v.get_kind().is_six_wheeler() {
                        3.8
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
                CameraMode::HoodCam | CameraMode::Cinematic => [
                    vp[0] + v.get_yaw().sin() * 1.4,
                    vp[1] + 1.25,
                    vp[2] + v.get_yaw().cos() * 1.4,
                ],
            };
            return CameraParams::new(eye, fwd, fov);
        }
        let pp: [f32; 3] = self.get_player_pos();
        if mode == CameraMode::Cinematic {
            let sweep: f32 = self.get_player_yaw() + 0.72 + (t * 0.35).sin() * 0.2;
            let eye: [f32; 3] = [
                pp[0] - sweep.sin() * 5.6,
                pp[1] + 1.55,
                pp[2] - sweep.cos() * 5.6,
            ];
            let tx: f32 = pp[0] - eye[0];
            let ty: f32 = pp[1] + 1.2 - eye[1];
            let tz: f32 = pp[2] - eye[2];
            let len: f32 = (tx * tx + ty * ty + tz * tz).sqrt().max(1e-4);
            return CameraParams::new(eye, [tx / len, ty / len, tz / len], 62.0);
        }
        let eye: [f32; 3] = match mode {
            CameraMode::ThirdPerson => [
                pp[0] - fwd[0] * 4.4,
                pp[1] + 2.15 - fwd[1] * 1.6,
                pp[2] - fwd[2] * 4.4,
            ],
            CameraMode::FirstPerson | CameraMode::HoodCam | CameraMode::Cinematic => {
                [pp[0], pp[1] + 1.62, pp[2]]
            }
        };
        CameraParams::new(
            eye,
            fwd,
            (base_fov + self.get_fov_kick()).clamp(55.0, 105.0),
        )
    }

    /// Adjusts the highlighted Settings row by `delta` (`-1` or `+1`) and immediately applies/persists.
    ///
    /// # Arguments
    ///
    /// - `usize` - Setting row index (`0..SETTINGS_ROW_COUNT`).
    /// - `i32` - Signed adjustment direction.
    fn adjust_setting_row(&mut self, row: usize, delta: i32) {
        let mut st: GameSettings = self.get_settings();
        let step: f32 = if delta >= 0 { 1.0 } else { -1.0 };
        match row {
            0 => {
                let next_q: GraphicsQuality = if delta >= 0 {
                    st.get_quality().next()
                } else {
                    st.get_quality().prev()
                };
                st.set_quality(next_q);
            }
            1 => {
                st.set_tonemap(st.get_tonemap().next());
            }
            2 => {
                st.set_fov_deg((st.get_fov_deg() + step * 5.0).clamp(60.0, 105.0));
            }
            3 => {
                st.set_mouse_sensitivity(
                    (st.get_mouse_sensitivity() + step * 0.15).clamp(0.3, 3.0),
                );
            }
            4 => {
                st.set_invert_y(!st.get_invert_y());
            }
            5 => {
                st.set_master_volume((st.get_master_volume() + step * 0.1).clamp(0.0, 1.0));
            }
            6 => {
                st.set_sfx_volume((st.get_sfx_volume() + step * 0.1).clamp(0.0, 1.0));
            }
            7 => {
                st.set_radio_volume((st.get_radio_volume() + step * 0.1).clamp(0.0, 1.0));
            }
            8 => {
                st.set_muted(!st.get_muted());
            }
            9 => {
                st.set_show_fps(!st.get_show_fps());
            }
            _ => {}
        }
        self.set_settings(st);
        self.apply_and_persist_settings();
    }

    /// Handles keyboard and mouse interactions for the active modal (`Settings`, `SaveSlots`, `Achievements`, `Controls`, `WeaponWheel`).
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when input was consumed by a modal overlay.
    fn handle_modal_input(&mut self, input: &InputState) -> bool {
        let modal: MenuModal = self.get_active_modal();
        if modal == MenuModal::None {
            return false;
        }
        if input.is_key_just_pressed(KeyCode::Escape) {
            if modal == MenuModal::Settings {
                self.apply_and_persist_settings();
                self.show_toast(TOAST_SETTINGS_SAVED.to_string());
            }
            self.set_active_modal(MenuModal::None);
            return true;
        }
        match modal {
            MenuModal::Settings => {
                if input.is_key_just_pressed(KeyCode::ArrowDown)
                    || GtaInputTracker::is_char_just_pressed(input, 's')
                {
                    self.set_settings_cursor((self.get_settings_cursor() + 1) % SETTINGS_ROW_COUNT);
                } else if input.is_key_just_pressed(KeyCode::ArrowUp)
                    || GtaInputTracker::is_char_just_pressed(input, 'w')
                {
                    let cur: usize = self.get_settings_cursor();
                    self.set_settings_cursor((cur + SETTINGS_ROW_COUNT - 1) % SETTINGS_ROW_COUNT);
                } else if input.is_key_just_pressed(KeyCode::ArrowRight)
                    || GtaInputTracker::is_char_just_pressed(input, 'd')
                    || input.is_key_just_pressed(KeyCode::Enter)
                {
                    self.adjust_setting_row(self.get_settings_cursor(), 1);
                } else if input.is_key_just_pressed(KeyCode::ArrowLeft)
                    || GtaInputTracker::is_char_just_pressed(input, 'a')
                {
                    self.adjust_setting_row(self.get_settings_cursor(), -1);
                } else if input.is_button_just_pressed(PointerButton::Primary) {
                    let p: Point = input.get_pointer_position();
                    let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
                    let (mx, _my, mw, _mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
                        GtaHudRenderer::settings_modal_metrics(vp_w, vp_h);
                    if p.get_x() >= mx + 20.0 && p.get_x() <= mx + mw - 20.0 {
                        let rel_y: f32 = p.get_y() - rows_y;
                        if rel_y >= 0.0 {
                            let row: usize = (rel_y / row_pitch) as usize;
                            if row < SETTINGS_ROW_COUNT {
                                self.set_settings_cursor(row);
                                let delta: i32 = if p.get_x() < mx + mw * 0.68 { -1 } else { 1 };
                                self.adjust_setting_row(row, delta);
                            }
                        }
                    } else {
                        self.apply_and_persist_settings();
                        self.set_active_modal(MenuModal::None);
                    }
                }
            }
            MenuModal::SaveSlots => {
                if input.is_key_just_pressed(KeyCode::ArrowDown) {
                    self.set_save_cursor((self.get_save_cursor() + 1) % SAVE_SLOT_COUNT);
                } else if input.is_key_just_pressed(KeyCode::ArrowUp) {
                    let cur: usize = self.get_save_cursor();
                    self.set_save_cursor((cur + SAVE_SLOT_COUNT - 1) % SAVE_SLOT_COUNT);
                } else if input.is_key_just_pressed(KeyCode::Enter) {
                    let slot: u8 = self.get_save_cursor() as u8;
                    if self.load_from_slot(slot).is_err() {
                        self.show_toast(TOAST_LOAD_FAIL.to_string());
                    }
                } else if GtaInputTracker::is_char_just_pressed(input, 's') {
                    let slot: u8 = self.get_save_cursor() as u8;
                    let _: Result<(), SaveLoadError> = self.save_to_slot(slot);
                } else if input.is_key_just_pressed(KeyCode::Delete)
                    || input.is_key_just_pressed(KeyCode::Backspace)
                {
                    self.delete_save_slot(self.get_save_cursor() as u8);
                } else if input.is_button_just_pressed(PointerButton::Primary) {
                    let p: Point = input.get_pointer_position();
                    let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
                    let (mx, _my, mw, _mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
                        GtaHudRenderer::save_slots_modal_metrics(vp_w, vp_h);
                    if p.get_x() >= mx + 20.0 && p.get_x() <= mx + mw - 20.0 {
                        let rel_y: f32 = p.get_y() - rows_y;
                        if rel_y >= 0.0 {
                            let row: usize = (rel_y / row_pitch) as usize;
                            if row < SAVE_SLOT_COUNT {
                                self.set_save_cursor(row);
                                let occupied: bool = self.get_save_summaries()[row].get_occupied();
                                if occupied {
                                    let _: Result<(), SaveLoadError> =
                                        self.load_from_slot(row as u8);
                                } else if self.get_phase() != GamePhase::Lobby {
                                    let _: Result<(), SaveLoadError> = self.save_to_slot(row as u8);
                                }
                            }
                        }
                    } else {
                        self.set_active_modal(MenuModal::None);
                    }
                }
            }
            MenuModal::Achievements | MenuModal::Controls => {
                if GtaInputTracker::is_char_just_pressed(input, 'h')
                    || GtaInputTracker::is_char_just_pressed(input, 'j')
                    || input.is_button_just_pressed(PointerButton::Primary)
                {
                    self.set_active_modal(MenuModal::None);
                }
            }
            MenuModal::WeaponWheel => {
                if GtaInputTracker::is_char_just_pressed(input, 'q')
                    || input.is_key_just_pressed(KeyCode::Enter)
                {
                    self.set_active_modal(MenuModal::None);
                    return true;
                }
                if input.is_key_just_pressed(KeyCode::ArrowRight)
                    || input.is_key_just_pressed(KeyCode::ArrowDown)
                {
                    self.get_mut_combat().cycle_slot(1);
                } else if input.is_key_just_pressed(KeyCode::ArrowLeft)
                    || input.is_key_just_pressed(KeyCode::ArrowUp)
                {
                    self.get_mut_combat().cycle_slot(-1);
                }
                let slot_keys: [char; 12] =
                    ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
                for (slot_i, &ch) in slot_keys.iter().enumerate() {
                    if input.is_key_just_pressed(KeyCode::Character(ch)) {
                        self.get_mut_combat().select_slot(slot_i);
                        self.set_active_modal(MenuModal::None);
                        return true;
                    }
                }
                if input.is_button_just_pressed(PointerButton::Primary) {
                    let p: Point = input.get_pointer_position();
                    let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
                    let dx: f32 = p.get_x() - vp_w * 0.5;
                    let dy: f32 = p.get_y() - vp_h * 0.5;
                    if dx * dx + dy * dy > 36.0 * 36.0 {
                        let ang: f32 = (dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU);
                        let sector: usize = ((ang / TAU) * WEAPON_SLOT_COUNT as f32).round()
                            as usize
                            % WEAPON_SLOT_COUNT;
                        self.get_mut_combat().select_slot(sector);
                    }
                    self.set_active_modal(MenuModal::None);
                }
            }
            MenuModal::None => {}
        }
        true
    }

    /// Handles keyboard and mouse interactions for the Built-In Cheat Trainer overlay.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the trainer is open and consumed navigation input.
    fn handle_trainer_input(&mut self, input: &InputState) -> bool {
        if !self.get_cheats().get_trainer_open() {
            return false;
        }
        if input.is_key_just_pressed(KeyCode::Escape)
            || input.is_key_just_pressed(KeyCode::Home)
            || input.is_key_just_pressed(KeyCode::Character('`'))
            || input.is_key_just_pressed(KeyCode::Character('~'))
        {
            self.get_mut_cheats().set_trainer_open(false);
            return true;
        }
        if input.is_key_just_pressed(KeyCode::ArrowRight)
            || GtaInputTracker::is_char_just_pressed(input, 'd')
        {
            self.get_mut_cheats().next_tab();
        } else if input.is_key_just_pressed(KeyCode::ArrowLeft)
            || GtaInputTracker::is_char_just_pressed(input, 'a')
        {
            self.get_mut_cheats().prev_tab();
        } else if input.is_key_just_pressed(KeyCode::ArrowDown)
            || GtaInputTracker::is_char_just_pressed(input, 's')
        {
            self.get_mut_cheats().move_cursor(1);
        } else if input.is_key_just_pressed(KeyCode::ArrowUp)
            || GtaInputTracker::is_char_just_pressed(input, 'w')
        {
            self.get_mut_cheats().move_cursor(-1);
        } else if input.is_key_just_pressed(KeyCode::Enter)
            || input.is_key_just_pressed(KeyCode::Space)
        {
            if let Some(action) = self.get_cheats().selected_action() {
                self.execute_cheat_action(action);
            }
        } else if input.is_button_just_pressed(PointerButton::Primary) {
            let p: Point = input.get_pointer_position();
            let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
            let items: Vec<CheatTrainerItem> = self.get_cheats().current_tab_items();
            let safe_top: f32 = self.effective_safe_top(vp_w, vp_h);
            let (tx, ty, tw, _th, max_vis): (f32, f32, f32, f32, usize) =
                GtaHudRenderer::trainer_panel_metrics(vp_w, vp_h, safe_top, items.len());
            if p.get_x() >= tx + 16.0 && p.get_x() <= tx + tw - 16.0 {
                let tab_y: f32 = ty + 44.0;
                if p.get_y() >= tab_y && p.get_y() <= tab_y + 26.0 {
                    let tab_w: f32 = (tw - 32.0) / ALL_CHEAT_TABS.len() as f32;
                    let idx: usize = ((p.get_x() - (tx + 16.0)) / tab_w) as usize;
                    if let Some(&tab) = ALL_CHEAT_TABS.get(idx) {
                        self.get_mut_cheats().select_tab(tab);
                    }
                } else {
                    let list_y: f32 = tab_y + 36.0;
                    let cursor: usize = self.get_cheats().get_trainer_cursor();
                    let scroll: usize = if cursor >= max_vis {
                        cursor + 1 - max_vis
                    } else {
                        0
                    };
                    let rel_y: f32 = p.get_y() - list_y;
                    if rel_y >= 0.0 {
                        let vis_row: usize = (rel_y / 30.0) as usize;
                        if vis_row < max_vis {
                            let abs_row: usize = scroll + vis_row;
                            if let Some(item) = items.get(abs_row) {
                                self.get_mut_cheats().set_trainer_cursor(abs_row);
                                self.execute_cheat_action(item.get_action());
                            }
                        }
                    }
                }
            }
        }
        true
    }

    /// Handles 6-DOF Free-Cam Photo Mode flight, orientation, roll, FOV zoom, filter, and time scrubbing.
    ///
    /// # Arguments
    ///
    /// - `f32` - Real-time delta seconds.
    /// - `&InputState` - Current frame input state.
    fn handle_photo_mode_input(&mut self, dt: f32, input: &InputState) {
        if input.is_key_just_pressed(KeyCode::Escape)
            || GtaInputTracker::is_char_just_pressed(input, 'p')
        {
            self.execute_cheat_action(CheatAction::TogglePhotoMode);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'f') {
            self.execute_cheat_action(CheatAction::CyclePhotoFilter);
        }
        if GtaInputTracker::is_char_just_pressed(input, 'h') {
            self.execute_cheat_action(CheatAction::TogglePhotoHud);
        }
        if GtaInputTracker::is_char_just_pressed(input, 'r') {
            self.execute_cheat_action(CheatAction::ResetPhotoCamera);
        }
        if GtaInputTracker::is_char_just_pressed(input, 't') {
            self.set_time_of_day((self.get_time_of_day() + 0.0625).rem_euclid(1.0));
        }
        let mut fwd: f32 = 0.0;
        let mut right: f32 = 0.0;
        let mut up: f32 = 0.0;
        if GtaInputTracker::is_char_down(input, 'w') {
            fwd += 1.0;
        }
        if GtaInputTracker::is_char_down(input, 's') {
            fwd -= 1.0;
        }
        if GtaInputTracker::is_char_down(input, 'd') {
            right -= 1.0;
        }
        if GtaInputTracker::is_char_down(input, 'a') {
            right += 1.0;
        }
        if input.is_key_down(KeyCode::Space) {
            up += 1.0;
        }
        if GtaInputTracker::is_char_down(input, 'c') {
            up -= 1.0;
        }
        let mut dyaw: f32 = 0.0;
        let mut dpitch: f32 = 0.0;
        let mut droll: f32 = 0.0;
        let mut dfov: f32 = 0.0;
        if input.is_key_down(KeyCode::ArrowLeft) {
            dyaw += 1.5 * dt;
        }
        if input.is_key_down(KeyCode::ArrowRight) {
            dyaw -= 1.5 * dt;
        }
        if input.is_key_down(KeyCode::ArrowUp) {
            dpitch += 1.2 * dt;
        }
        if input.is_key_down(KeyCode::ArrowDown) {
            dpitch -= 1.2 * dt;
        }
        if GtaInputTracker::is_char_down(input, 'z') {
            droll -= 0.9 * dt;
        }
        if GtaInputTracker::is_char_down(input, 'x') {
            droll += 0.9 * dt;
        }
        if input.is_key_down(KeyCode::Character('-')) {
            dfov += 24.0 * dt;
        }
        if input.is_key_down(KeyCode::Character('=')) {
            dfov -= 24.0 * dt;
        }
        let speed_mul: f32 = if input.get_modifiers().get_shift() {
            2.0
        } else {
            1.0
        };
        self.get_mut_cheats().get_mut_photo().step_camera(
            dt,
            [fwd * speed_mul, right * speed_mul, up * speed_mul],
            [dyaw, dpitch, droll],
            dfov,
        );
    }

    /// Scans newly pressed alphabetic keys during free roam for classic GTA cheat codes.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn poll_classic_cheat_codes(&mut self, input: &InputState) {
        for ch in 'a'..='z' {
            if GtaInputTracker::is_char_just_pressed(input, ch)
                && let Some((action, _label)) = self.get_mut_cheats().push_code_char(ch)
            {
                self.execute_cheat_action(action);
                break;
            }
        }
    }

    /// Handles keyboard and mouse interactions inside the Main Title Lobby screen.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn handle_lobby_input(&mut self, input: &InputState) {
        if self.handle_modal_input(input) {
            return;
        }
        let has_continue: bool = self.get_storage().latest_occupied_slot().is_some();
        if input.is_key_just_pressed(KeyCode::Enter) || input.is_key_just_pressed(KeyCode::Space) {
            if has_continue && self.continue_latest_save() {
                return;
            }
            self.start_from_lobby();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'n') {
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
        if GtaInputTracker::is_char_just_pressed(input, 'l') {
            self.set_save_summaries(self.get_storage().slot_summaries());
            self.set_active_modal(MenuModal::SaveSlots);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'o') {
            self.set_active_modal(MenuModal::Settings);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'h') {
            self.set_active_modal(MenuModal::Controls);
            return;
        }
        if input.is_button_just_pressed(PointerButton::Primary) {
            let p: Point = input.get_pointer_position();
            let px: f32 = p.get_x();
            let py: f32 = p.get_y();
            let [vp_w, vp_h]: [f32; 2] = self.get_last_vp();
            let layout: LobbyLayout = GtaHudRenderer::lobby_layout(
                vp_w,
                vp_h,
                self.effective_safe_top(vp_w, vp_h),
                self.effective_safe_bottom(vp_w, vp_h),
                has_continue,
                Self::is_mobile_controls(vp_w),
            );
            if let Some(cont_r) = layout.get_continue_rect()
                && GtaHudRenderer::rect_contains(cont_r, px, py)
            {
                let _: bool = self.continue_latest_save();
                return;
            }
            if GtaHudRenderer::rect_contains(layout.get_play_rect(), px, py) {
                self.start_from_lobby();
                return;
            }
            if GtaHudRenderer::rect_contains(layout.get_protagonist_rect(), px, py) {
                self.cycle_protagonist();
                return;
            }
            if GtaHudRenderer::rect_contains(layout.get_district_rect(), px, py) {
                self.cycle_district();
                return;
            }
            if GtaHudRenderer::rect_contains(layout.get_weather_rect(), px, py) {
                self.cycle_weather();
                return;
            }
            let sub_rects: [Rect; 3] = layout.get_sub_rects();
            if GtaHudRenderer::rect_contains(sub_rects[0], px, py) {
                self.set_save_summaries(self.get_storage().slot_summaries());
                self.set_active_modal(MenuModal::SaveSlots);
            } else if GtaHudRenderer::rect_contains(sub_rects[1], px, py) {
                self.set_active_modal(MenuModal::Settings);
            } else if GtaHudRenderer::rect_contains(sub_rects[2], px, py) {
                self.set_active_modal(MenuModal::Controls);
            }
        }
    }

    /// Handles keyboard and mouse interactions inside the Steam Pause Menu.
    ///
    /// # Arguments
    ///
    /// - `&InputState` - Current frame input state.
    fn handle_pause_input(&mut self, input: &InputState) {
        if self.handle_modal_input(input) {
            return;
        }
        if input.is_key_just_pressed(KeyCode::Escape) || input.is_key_just_pressed(KeyCode::Enter) {
            self.set_phase(GamePhase::Playing);
            self.lock_pointer_if_desktop();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'l') {
            self.set_save_summaries(self.get_storage().slot_summaries());
            self.set_active_modal(MenuModal::SaveSlots);
            return;
        }
        if input.is_key_just_pressed(KeyCode::Home)
            || input.is_key_just_pressed(KeyCode::Character('`'))
        {
            self.set_phase(GamePhase::Playing);
            self.get_mut_cheats().set_trainer_open(true);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'p') {
            self.execute_cheat_action(CheatAction::TogglePhotoMode);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'o') {
            self.set_active_modal(MenuModal::Settings);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'j') {
            self.set_active_modal(MenuModal::Achievements);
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
            let (mx, _my, mw, _mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
                GtaHudRenderer::pause_modal_metrics(vp_w, vp_h);
            if p.get_x() >= mx + 20.0 && p.get_x() <= mx + mw - 20.0 {
                let rel_y: f32 = p.get_y() - rows_y;
                if rel_y >= 0.0 {
                    let row: usize = (rel_y / row_pitch) as usize;
                    match row {
                        0 => {
                            self.set_phase(GamePhase::Playing);
                            self.lock_pointer_if_desktop();
                        }
                        1 => {
                            self.set_save_summaries(self.get_storage().slot_summaries());
                            self.set_active_modal(MenuModal::SaveSlots);
                        }
                        2 => {
                            self.set_phase(GamePhase::Playing);
                            self.get_mut_cheats().set_trainer_open(true);
                        }
                        3 => self.execute_cheat_action(CheatAction::TogglePhotoMode),
                        4 => {
                            self.set_active_modal(MenuModal::Settings);
                        }
                        5 => {
                            self.set_active_modal(MenuModal::Achievements);
                        }
                        6 => {
                            self.set_phase(GamePhase::Lobby);
                            self.get_mut_input_tracker().unlock_pointer();
                        }
                        _ => {}
                    }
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

    /// Handles service-zone interactions (including Safehouse autosave) and sociological NPC interactions on `E`.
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
                    let _: Result<(), SaveLoadError> = self.save_to_slot(0);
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
                if !self.get_cheats().get_never_wanted() {
                    let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
                    self.get_mut_npcs().add_crime_heat(crime_heat * heat_mul);
                }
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

    /// Resolves projectile hits against NPCs, vehicles, and explosive fuel barrels.
    fn resolve_projectile_hits(&mut self) {
        let dmg_mul: f32 = self.get_profile().weapon_damage_multiplier();
        let heat_mul: f32 = self.get_profile().crime_heat_multiplier();
        let never_wanted: bool = self.get_cheats().get_never_wanted();
        let mut explosions: Vec<ExplosionEvent> = Vec::new();
        let projs: Vec<Projectile> = take(self.get_mut_combat().get_mut_projectiles());
        let mut remaining: Vec<Projectile> = Vec::with_capacity(projs.len());
        for proj in projs {
            let pp: [f32; 3] = proj.get_pos();
            let pv: [f32; 3] = proj.get_vel();
            let pspd: f32 = (pv[0] * pv[0] + pv[2] * pv[2]).sqrt().max(1.0);
            let eff_dmg: f32 = proj.get_damage() * dmg_mul;
            let mut hit_any: bool = false;
            let prop_count: usize = self.get_street_props().len();
            for si in 0..prop_count {
                let sp: StreetProp = self.get_street_props()[si];
                if sp.get_kind() == StreetPropKind::FuelBarrel && !sp.get_exploded() {
                    let bp: [f32; 3] = sp.get_pos();
                    let d2: f32 = (pp[0] - bp[0]).powi(2) + (pp[2] - bp[2]).powi(2);
                    if d2 < 1.0 && (pp[1] - (bp[1] + 0.55)).abs() < 0.9 {
                        hit_any = true;
                        self.get_mut_street_props()[si].set_exploded(true);
                        explosions.push(ExplosionEvent::new(bp, 11.5, 150.0));
                        break;
                    }
                }
            }
            if !hit_any {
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
                        if !never_wanted && !is_bounty {
                            self.get_mut_npcs().add_crime_heat(55.0 * heat_mul);
                        }
                        if killed {
                            let mult: u32 =
                                self.get_mut_profile().register_combo_action(is_headshot);
                            let base: u32 = if is_bounty { 2_500 } else { NPC_CASH_DROP };
                            let payout: u32 = base * mult;
                            self.set_cash(self.get_cash().saturating_add(payout));
                            let ks: u32 = self.get_profile().get_kill_streak() + 1;
                            self.get_mut_profile().set_kill_streak(ks);
                            self.get_mut_profile().adjust_reputation(if is_bounty {
                                14
                            } else {
                                -8
                            });
                            self.get_audio().play(SoundEvent::CashChime);
                            if is_headshot {
                                self.show_toast(format!(
                                    "HEADSHOT! COMBO x{} (+${})",
                                    mult, payout
                                ));
                            }
                        }
                        break;
                    }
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
                        if !never_wanted {
                            self.get_mut_npcs().add_crime_heat(40.0 * heat_mul);
                        }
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

    /// Steps physical interactions between moving vehicles, pedestrians, hydrants, fuel barrels, and supply pickups.
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation delta time.
    fn step_physical_interactions(&mut self, dt: f32) {
        let mut barrel_explosions: Vec<ExplosionEvent> = Vec::new();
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
                        if !self.get_cheats().get_never_wanted() {
                            let mul: f32 = self.get_profile().crime_heat_multiplier();
                            self.get_mut_npcs().add_crime_heat(75.0 * mul);
                        }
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
                    if sp.get_exploded() {
                        continue;
                    }
                    let pos: [f32; 3] = sp.get_pos();
                    let d2: f32 = (pos[0] - vp[0]).powi(2) + (pos[2] - vp[2]).powi(2);
                    if !sp.get_knocked() && d2 < rad * rad {
                        if sp.get_kind() == StreetPropKind::FuelBarrel {
                            self.get_mut_street_props()[si].set_exploded(true);
                            barrel_explosions.push(ExplosionEvent::new(pos, 11.5, 145.0));
                        } else {
                            let prop_mut: &mut StreetProp = &mut self.get_mut_street_props()[si];
                            prop_mut.set_knocked(true);
                            prop_mut.set_vel([
                                vv[0] * 1.4,
                                (spd * 0.42).clamp(3.0, 10.0),
                                vv[2] * 1.4,
                            ]);
                            self.set_screen_shake((self.get_screen_shake() + 0.20).min(1.2));
                            if sp.get_kind() == StreetPropKind::Hydrant {
                                self.get_mut_vfx().spawn_hydrant_geyser(pos);
                            } else {
                                self.get_mut_vfx().spawn_sparks(pos);
                            }
                        }
                    }
                }
            }
        }
        for exp in barrel_explosions {
            self.apply_explosion(exp);
        }
        let city_ref: Arc<CityWorld> = Arc::clone(self.get_city());
        let prop_count: usize = self.get_street_props().len();
        for si in 0..prop_count {
            let sp: StreetProp = self.get_street_props()[si];
            if !sp.get_knocked() || sp.get_exploded() {
                continue;
            }
            let mut pos: [f32; 3] = sp.get_pos();
            let mut vel: [f32; 3] = sp.get_vel();
            vel[1] -= GRAVITY_ACCEL * self.get_cheats().gravity_scale() * dt;
            pos[0] += vel[0] * dt;
            pos[1] += vel[1] * dt;
            pos[2] += vel[2] * dt;
            let g: f32 = city_ref.ground_height_at(pos[0], pos[2]) + 0.16;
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
        let ppos: [f32; 3] = self.get_player_pos();
        let pickup_count: usize = self.get_pickups().len();
        for pi in 0..pickup_count {
            let pk: WorldPickup = self.get_pickups()[pi];
            if !pk.get_active() {
                let next_t: f32 = (pk.get_respawn_timer() - dt).max(0.0);
                let pk_mut: &mut WorldPickup = &mut self.get_mut_pickups()[pi];
                pk_mut.set_respawn_timer(next_t);
                if next_t <= 0.0 {
                    pk_mut.set_active(true);
                }
                continue;
            }
            let pp: [f32; 3] = pk.get_pos();
            let d2: f32 = (pp[0] - ppos[0]).powi(2) + (pp[2] - ppos[2]).powi(2);
            if d2 <= PICKUP_COLLECT_RADIUS * PICKUP_COLLECT_RADIUS {
                let pk_mut: &mut WorldPickup = &mut self.get_mut_pickups()[pi];
                pk_mut.set_active(false);
                pk_mut.set_respawn_timer(PICKUP_RESPAWN_SECS);
                self.get_audio().play(SoundEvent::CashChime);
                match pk.get_kind() {
                    PickupKind::Health => {
                        self.set_player_health((self.get_player_health() + 35.0).min(100.0));
                        self.show_toast(TOAST_PICKUP_HEALTH.to_string());
                    }
                    PickupKind::Armor => {
                        self.set_player_armor((self.get_player_armor() + 35.0).min(100.0));
                        self.show_toast(TOAST_PICKUP_ARMOR.to_string());
                    }
                    PickupKind::Cash => {
                        self.set_cash(self.get_cash().saturating_add(1_000));
                        self.show_toast(TOAST_PICKUP_CASH.to_string());
                    }
                    PickupKind::Nitro => {
                        if let Some(v_idx) = self.get_active_vehicle()
                            && let Some(v) =
                                self.get_mut_vehicles().get_mut_vehicles().get_mut(v_idx)
                        {
                            v.set_nitro(MAX_NITRO);
                        }
                        self.show_toast(TOAST_PICKUP_NITRO.to_string());
                    }
                }
            }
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

/// Implements [`GameScene`] for [`ViceScene`].
impl GameScene for ViceScene {
    /// Advances Manhattan lobby, menus, cheats, Photo Mode, physics, AI, combat, missions, persistence, and audio.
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
        if self.get_achievement_timer() > 0.0 {
            let at: f32 = (self.get_achievement_timer() - real_dt).max(0.0);
            self.set_achievement_timer(at);
            if at <= 0.0 {
                self.get_mut_achievement_banner().clear();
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
        let city_arc: Arc<CityWorld> = Arc::clone(self.get_city());
        match self.get_phase() {
            GamePhase::Lobby => {
                self.set_time_of_day(
                    (self.get_time_of_day() + real_dt / (DAY_CYCLE_SECONDS * 2.0)).rem_euclid(1.0),
                );
                let cfg: VehicleStepConfig =
                    VehicleStepConfig::new(self.get_anim_time(), 1.0, false, None, 0);
                let _: VehicleStepEvents = self.get_mut_vehicles().step_all_with_config(
                    real_dt,
                    &city_arc,
                    cfg,
                    DriveInput::default(),
                    PLAYER_SPAWN_POS,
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
        if self.get_cheats().get_photo().get_active() {
            self.handle_photo_mode_input(real_dt, input);
            return;
        }
        if self.get_console_open() {
            self.handle_console_input(input);
            return;
        }
        if self.handle_trainer_input(input) {
            return;
        }
        let wheel_open: bool = self.get_active_modal() == MenuModal::WeaponWheel;
        if self.get_active_modal() != MenuModal::None && !wheel_open {
            let _: bool = self.handle_modal_input(input);
            return;
        }
        if wheel_open {
            let _: bool = self.handle_modal_input(input);
        }
        if self.get_hit_stop_timer() > 0.0 {
            self.set_hit_stop_timer((self.get_hit_stop_timer() - real_dt).max(0.0));
            self.get_mut_vfx().step(real_dt * 0.25);
            return;
        }
        self.set_play_time_secs(self.get_play_time_secs() + real_dt);
        let auto_t: f32 = self.get_autosave_timer() - real_dt;
        if auto_t <= 0.0 {
            self.set_autosave_timer(AUTOSAVE_INTERVAL_SECS);
            let data: SaveSlotData = self.build_save_snapshot(0);
            let _: Result<(), SaveLoadError> = self.get_mut_storage().save_slot(0, &data);
            self.set_save_summaries(self.get_storage().slot_summaries());
        } else {
            self.set_autosave_timer(auto_t);
        }
        let wheel_slow: f32 = if wheel_open { 0.20 } else { 1.0 };
        let time_scale: f32 = self
            .get_profile()
            .time_scale(self.get_active_vehicle().is_some())
            * self.get_cheats().slow_mo_scale()
            * wheel_slow;
        let sim_dt: f32 = real_dt * time_scale;
        if !self.get_cheats().get_freeze_time() {
            self.set_time_of_day(
                (self.get_time_of_day() + sim_dt / DAY_CYCLE_SECONDS).rem_euclid(1.0),
            );
        }
        self.set_gunfire_timer((self.get_gunfire_timer() - sim_dt).max(0.0));
        if input.is_key_just_pressed(KeyCode::Escape) {
            self.get_mut_input_tracker().unlock_pointer();
            self.set_phase(GamePhase::Paused);
            return;
        }
        if input.is_key_just_pressed(KeyCode::Home)
            || input.is_key_just_pressed(KeyCode::Character('`'))
            || input.is_key_just_pressed(KeyCode::Character('~'))
        {
            self.get_mut_input_tracker().unlock_pointer();
            self.get_mut_cheats().toggle_trainer();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'p') {
            self.execute_cheat_action(CheatAction::TogglePhotoMode);
            return;
        }
        if !wheel_open
            && GtaInputTracker::is_char_just_pressed(input, 'q')
            && self.get_active_vehicle().is_none()
        {
            self.get_mut_input_tracker().unlock_pointer();
            self.set_active_modal(MenuModal::WeaponWheel);
            return;
        }
        if input.is_key_just_pressed(KeyCode::Character('/')) {
            self.get_mut_input_tracker().unlock_pointer();
            self.set_console_open(true);
            self.get_mut_console_text().clear();
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'h') {
            self.get_mut_input_tracker().unlock_pointer();
            self.set_active_modal(MenuModal::Controls);
            return;
        }
        if GtaInputTracker::is_char_just_pressed(input, 'u') {
            self.cycle_custom_waypoint();
        }
        if input.is_key_just_pressed(KeyCode::Tab) {
            self.set_show_debug(!self.get_show_debug());
        }
        if GtaInputTracker::is_char_just_pressed(input, 'v') {
            let next_m: CameraMode = self.get_input_tracker().get_camera_mode().next();
            self.get_mut_input_tracker().set_camera_mode(next_m);
            self.show_toast(format!("Camera: {}", next_m.name()));
        }
        if GtaInputTracker::is_char_just_pressed(input, 'x') {
            self.get_mut_profile().toggle_special();
            let active: bool = self.get_profile().get_special_active();
            let ab: &'static str = self.get_profile().get_protagonist().ability_name();
            let status: &'static str = if active {
                ABILITY_STATE_ACTIVE
            } else {
                ABILITY_STATE_OFF
            };
            self.show_toast(format!("{}: {}", ab, status));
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
            self.show_toast(format!("NYC FM: {}", label));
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
        self.poll_classic_cheat_codes(input);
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
        if mobile_touch && !self.get_console_open() && !wheel_open {
            if self.get_input_tracker().get_pointer_locked() {
                self.get_mut_input_tracker().unlock_pointer();
            }
            let ptr: Point = input.get_pointer_position();
            let px: f32 = ptr.get_x();
            let py: f32 = ptr.get_y();
            let down: bool = input.is_button_down(PointerButton::Primary);
            let just: bool = input.is_button_just_pressed(PointerButton::Primary);
            let safe_top: f32 = self.effective_safe_top(vp_w, vp_h);
            let safe_bottom: f32 = self.effective_safe_bottom(vp_w, vp_h);
            let hud_layout: GameplayHudLayout = GtaHudRenderer::gameplay_hud_layout(
                vp_w,
                vp_h,
                safe_top,
                safe_bottom,
                true,
                self.get_cheats().active_cheat_count() > 0,
            );
            let in_pause: bool = GtaHudRenderer::rect_contains(hud_layout.get_pause_rect(), px, py);
            let in_bot_r: bool =
                GtaHudRenderer::rect_contains(hud_layout.get_btn_fire_rect(), px, py);
            let in_car: bool = GtaHudRenderer::rect_contains(hud_layout.get_btn_car_rect(), px, py);
            let in_top_r: bool =
                GtaHudRenderer::rect_contains(hud_layout.get_btn_jump_rect(), px, py);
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
                let [jcx, jcy]: [f32; 2] = hud_layout.get_joystick_center();
                let jrad: f32 = hud_layout.get_joystick_radius().max(38.0);
                let dist_to_pad: f32 = ((px - jcx).powi(2) + (py - jcy).powi(2)).sqrt();
                if dist_to_pad <= jrad * 1.45 {
                    self.set_touch_move_active(true);
                    self.set_touch_move_origin([jcx, jcy]);
                    let mut vx: f32 = (px - jcx) / jrad;
                    let mut vy: f32 = (py - jcy) / jrad;
                    let len: f32 = (vx * vx + vy * vy).sqrt();
                    if len > 1.0 {
                        vx /= len;
                        vy /= len;
                    }
                    self.set_touch_move_vec([vx, vy]);
                    self.set_touch_look_active(false);
                } else if px < vp_w * 0.5 {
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
                let jrad: f32 = hud_layout.get_joystick_radius().max(38.0);
                let mut vx: f32 = (px - ox) / jrad;
                let mut vy: f32 = (py - oy) / jrad;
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
            && !wheel_open
            && !self.get_input_tracker().get_pointer_locked()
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
        if !wheel_open
            && ((self.get_input_tracker().get_pointer_locked()
                && input.is_button_down(PointerButton::Primary))
                || self.get_touch_fire_down())
        {
            let pp: [f32; 3] = self.get_player_pos();
            let muzzle: [f32; 3] = [pp[0], pp[1] + 1.45, pp[2]];
            if let Some(fired) = self.get_mut_combat().try_fire(muzzle, cam.get_forward()) {
                let slot_bit: u16 = 1_u16 << (fired as u16);
                self.set_weapons_fired_mask(self.get_weapons_fired_mask() | slot_bit);
                if self.get_cheats().get_no_reload() {
                    let active_slot: usize = self.get_combat().get_active_slot();
                    let cap: u16 = fired.mag_size();
                    if cap > 0 {
                        self.get_mut_combat().get_mut_slots()[active_slot].set_ammo_in_mag(cap);
                    }
                }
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
            let can_sprint: bool =
                self.get_profile().get_stamina() > 4.0 || self.get_cheats().get_super_run();
            sprinting_foot = moving_foot && input.get_modifiers().get_shift() && can_sprint;
            let run_mul: f32 = self.get_cheats().run_multiplier();
            let speed: f32 = if sprinting_foot {
                PLAYER_SPRINT_SPEED * run_mul
            } else {
                PLAYER_WALK_SPEED * (if run_mul > 1.5 { 1.4 } else { 1.0 })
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
            let in_water: bool = city_arc.is_water(pos[0], pos[2]);
            if in_water {
                self.set_parachuting(false);
                vel[0] *= 0.68;
                vel[2] *= 0.68;
                vel[1] = 0.0;
                pos[0] += vel[0] * sim_dt;
                pos[2] += vel[2] * sim_dt;
                pos[1] = WATER_LEVEL_Y - 0.55;
            } else {
                let g_cur: f32 = city_arc.ground_height_at(pos[0], pos[2]);
                if pos[1] <= g_cur + 0.08 && input.is_key_just_pressed(KeyCode::Space) {
                    vel[1] = PLAYER_JUMP_SPEED * self.get_cheats().jump_multiplier();
                }
                if self.get_parachuting() {
                    vel[1] = (vel[1] - 2.2 * sim_dt).max(-4.2);
                } else {
                    vel[1] -= PLAYER_GRAVITY * self.get_cheats().gravity_scale() * sim_dt;
                }
                pos[0] += vel[0] * sim_dt;
                pos[1] += vel[1] * sim_dt;
                pos[2] += vel[2] * sim_dt;
                let (mut px_c, mut pz_c): (f32, f32) = (pos[0], pos[2]);
                for _ in 0..2_usize {
                    let ([rx_p, rz_p], _): ([f32; 2], bool) =
                        city_arc.resolve_circle_collision(px_c, pz_c, 0.45, pos[1]);
                    let mut sx_p: f32 = rx_p;
                    let mut sz_p: f32 = rz_p;
                    for sp in self.get_street_props() {
                        if sp.get_knocked() || sp.get_exploded() {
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
                let ([fx_p, fz_p], _): ([f32; 2], bool) =
                    city_arc.resolve_circle_collision(px_c, pz_c, 0.45, pos[1]);
                pos[0] = fx_p;
                pos[2] = fz_p;
                let g_next: f32 = city_arc.ground_height_at(pos[0], pos[2]);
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
        let veh_cfg: VehicleStepConfig = VehicleStepConfig::new(
            self.get_anim_time(),
            self.get_cheats().gravity_scale(),
            self.get_cheats().get_vehicle_indestructible(),
            active_v,
            wanted,
        );
        let veh_ev: VehicleStepEvents = self
            .get_mut_vehicles()
            .step_all_with_config(sim_dt, &city_arc, veh_cfg, drive_in, ppos_now);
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
            self.get_mut_combat().step_projectiles(sim_dt, &city_arc);
        for exp in proj_exps {
            self.apply_explosion(exp);
        }
        self.resolve_projectile_hits();
        let gunfire_recent: bool = self.get_gunfire_timer() > 0.0;
        let player_pos_latest: [f32; 3] = self.get_player_pos();
        let cur_dist: District = city_arc.district_at(player_pos_latest[0], player_pos_latest[2]);
        self.set_discovered_districts_mask(
            self.get_discovered_districts_mask() | (1_u16 << (cur_dist as u16)),
        );
        let never_wanted: bool = self.get_cheats().get_never_wanted();
        let pyaw_latest: f32 = self.get_player_yaw();
        let mut npcs_tmp: NpcSystem = take(self.get_mut_npcs());
        let incoming_dmg: f32 = npcs_tmp.step_with_options(
            sim_dt,
            &city_arc,
            self.get_mut_vehicles(),
            player_pos_latest,
            (gunfire_recent, never_wanted, pyaw_latest),
        );
        self.set_npcs(npcs_tmp);
        let eff_incoming: f32 = if self.get_cheats().get_god_mode() {
            0.0
        } else {
            incoming_dmg * self.get_profile().incoming_damage_multiplier()
        };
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
        if wanted_now > 0 && !self.get_cheats().get_god_mode() {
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
        let alive_hostiles: usize =
            self.get_npcs().alive_bounty_count() + self.get_npcs().alive_raider_count();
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
            alive_hostiles,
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
            let data: SaveSlotData = self.build_save_snapshot(0);
            let _: Result<(), SaveLoadError> = self.get_mut_storage().save_slot(0, &data);
            self.set_save_summaries(self.get_storage().slot_summaries());
            self.show_toast(format!(
                "MISSION PASSED! +${} [{}]",
                rew,
                self.get_profile().reputation_title()
            ));
        } else if m_out.get_failed() {
            self.show_toast(TOAST_MISSION_FAILED.to_string());
        }
        self.check_progression_achievements();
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

    /// Renders the GPU-instanced PBR 3D world and 2D Lobby, Menus, Cheat Trainer, Photo Mode, and HUD overlay.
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
        let photo: PhotoModeState = self.get_cheats().get_photo();
        let draw_body: bool = self.get_phase() != GamePhase::Lobby
            && self.get_active_vehicle().is_none()
            && (photo.get_active()
                || matches!(
                    self.get_input_tracker().get_camera_mode(),
                    CameraMode::ThirdPerson | CameraMode::Cinematic
                ));
        let params: CityRenderParams = CityRenderParams {
            vp_w,
            vp_h,
            camera: cam,
            camera_roll: if photo.get_active() {
                photo.get_cam_roll()
            } else {
                0.0
            },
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
            custom_waypoint: self.get_custom_waypoint(),
            quality: self.get_settings().get_quality(),
            tonemap: self.get_settings().get_tonemap(),
            photo_filter: if photo.get_active() {
                photo.get_filter()
            } else {
                PhotoFilter::Natural
            },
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
                    self.get_pickups().as_slice(),
                );
                let st: RenderStats = renderer.submit(ctx, world_view, params);
                self.set_renderer(Some(renderer));
                st
            } else {
                RenderStats::new(0, 0, 0, 0)
            }
        } else {
            GtaHudRenderer::draw_software_viewport_preview(ctx, self.get_city(), params);
            RenderStats::new(0, 0, 0, 0)
        };
        self.set_last_stats(stats);
        let pp: [f32; 3] = self.get_player_pos();
        let gps_target: Option<[f32; 2]> = if let Some(m) = self.get_missions().get_active() {
            let tp: [f32; 3] = m.get_target_pos();
            Some([tp[0], tp[2]])
        } else {
            self.get_custom_waypoint()
        };
        let gps_route: Vec<[f32; 2]> = if let Some(dst) = gps_target {
            self.get_city().compute_gps_route([pp[0], pp[2]], dst)
        } else {
            Vec::new()
        };
        self.set_gps_route_cache(gps_route.clone());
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
        let safe_bottom: f32 = self.effective_safe_bottom(vp_w, vp_h);
        let radio_idx: usize = (self.get_radio_station() as usize) % RADIO_STATIONS.len();
        let trainer_items: Vec<CheatTrainerItem> = if self.get_cheats().get_trainer_open() {
            self.get_cheats().current_tab_items()
        } else {
            Vec::new()
        };
        let has_continue: bool = self
            .get_save_summaries()
            .iter()
            .any(|s: &SaveSlotSummary| s.get_occupied());
        let snap: HudSnapshot = HudSnapshot {
            phase: self.get_phase(),
            vp_w,
            vp_h,
            safe_top,
            safe_bottom,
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
            radio_station_name: RADIO_STATIONS[radio_idx],
            camera_mode: self.get_input_tracker().get_camera_mode(),
            fps: self.get_fps_smooth(),
            pointer_locked: self.get_input_tracker().get_pointer_locked(),
            active_modal: self.get_active_modal(),
            settings: self.get_settings(),
            settings_cursor: self.get_settings_cursor(),
            save_cursor: self.get_save_cursor(),
            save_summaries: self.get_save_summaries(),
            has_continue_save: has_continue,
            trainer_open: self.get_cheats().get_trainer_open(),
            trainer_tab: self.get_cheats().get_trainer_tab(),
            trainer_cursor: self.get_cheats().get_trainer_cursor(),
            active_cheats_count: self.get_cheats().active_cheat_count(),
            trainer_items,
            photo,
            achievements_mask: self.get_achievements_mask(),
            discovered_districts_mask: self.get_discovered_districts_mask(),
            show_debug: self.get_show_debug(),
            console_open: self.get_console_open(),
            console_text: self.get_console_text().clone(),
            toast_text: self.get_toast_text().clone(),
            achievement_banner: self.get_achievement_banner().clone(),
            prompt_text: prompt,
            active_vehicle: self.get_active_vehicle(),
            active_mission: self.get_missions().get_active(),
            custom_waypoint: self.get_custom_waypoint(),
            gps_route,
            pickups: self.get_pickups().clone(),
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
