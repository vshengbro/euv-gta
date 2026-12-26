use super::*;

/// Default graphics, audio, camera, and HUD preferences for [`GameSettings`].
impl Default for GameSettings {
    /// Creates default High-preset Steam-ready settings.
    ///
    /// # Returns
    ///
    /// - `Self` - Default game settings.
    fn default() -> Self {
        Self {
            quality: GraphicsQuality::High,
            tonemap: TonemapMode::AgX,
            fov_deg: SETTINGS_DEFAULT_FOV_DEG,
            mouse_sensitivity: SETTINGS_DEFAULT_SENSITIVITY,
            invert_y: false,
            master_volume: SETTINGS_DEFAULT_MASTER_VOL,
            sfx_volume: SETTINGS_DEFAULT_SFX_VOL,
            radio_volume: SETTINGS_DEFAULT_RADIO_VOL,
            muted: false,
            show_fps: true,
            hud_scale: SETTINGS_DEFAULT_HUD_SCALE,
        }
    }
}

/// Default clean new-game snapshot for [`SaveSlotData`].
impl Default for SaveSlotData {
    /// Creates a baseline v1 save slot positioned in Downtown Financial.
    ///
    /// # Returns
    ///
    /// - `Self` - Clean default save snapshot.
    fn default() -> Self {
        let protagonist: Protagonist = Protagonist::Michael;
        let district: District = District::Downtown;
        Self {
            schema_version: SAVE_SCHEMA_VERSION,
            slot_index: 0,
            timestamp_secs: 0,
            play_time_secs: 0.0,
            protagonist,
            district,
            player_pos: PLAYER_SPAWN_POS,
            player_yaw: 0.0,
            health: 100.0,
            armor: 50.0,
            cash: 2_500,
            skills: protagonist.base_skills(),
            reputation: 0,
            stunt_count: 0,
            kill_streak: 0,
            wasted_count: 0,
            busted_count: 0,
            time_of_day: 12.5,
            weather: WeatherKind::Clear,
            active_weapon_slot: 0,
            missions_completed: 0,
            next_mission_idx: 0,
            discovered_districts_mask: district_bit_mask(district),
            achievements_mask: 0,
            garage_vehicles: Vec::new(),
            custom_waypoint_active: false,
            custom_waypoint_xz: [0.0, 0.0],
        }
    }
}

/// Preset scaling parameters and wire conversions for [`GraphicsQuality`].
impl GraphicsQuality {
    /// Returns the human-readable display name of this quality preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Quality preset label.
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => QUALITY_NAME_LOW,
            Self::Medium => QUALITY_NAME_MEDIUM,
            Self::High => QUALITY_NAME_HIGH,
            Self::Ultra => QUALITY_NAME_ULTRA,
        }
    }

    /// Advances to the next higher quality preset with wrap-around.
    ///
    /// # Returns
    ///
    /// - `Self` - Next quality preset.
    pub fn next(self) -> Self {
        match self {
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Ultra,
            Self::Ultra => Self::Low,
        }
    }

    /// Steps to the previous lower quality preset with wrap-around.
    ///
    /// # Returns
    ///
    /// - `Self` - Previous quality preset.
    pub fn prev(self) -> Self {
        match self {
            Self::Low => Self::Ultra,
            Self::Medium => Self::Low,
            Self::High => Self::Medium,
            Self::Ultra => Self::High,
        }
    }

    /// Returns the city geometry and prop draw-distance multiplier for this preset.
    ///
    /// # Returns
    ///
    /// - `f32` - Draw distance scale factor.
    pub fn draw_distance_scale(self) -> f32 {
        match self {
            Self::Low => 0.55,
            Self::Medium => 0.78,
            Self::High => 1.0,
            Self::Ultra => 1.35,
        }
    }

    /// Returns the maximum number of dynamic GPU local lights uploaded per frame.
    ///
    /// # Returns
    ///
    /// - `usize` - Dynamic local light budget (`8..=32`).
    pub fn max_local_lights(self) -> usize {
        match self {
            Self::Low => 8,
            Self::Medium => 16,
            Self::High => 24,
            Self::Ultra => 32,
        }
    }

    /// Returns the precipitation particle density multiplier for rain and storm presets.
    ///
    /// # Returns
    ///
    /// - `f32` - Rain density scale factor.
    pub fn rain_density_scale(self) -> f32 {
        match self {
            Self::Low => 0.35,
            Self::Medium => 0.65,
            Self::High => 1.0,
            Self::Ultra => 1.35,
        }
    }

    /// Returns the maximum logical-to-physical HiDPI framebuffer render scale cap.
    ///
    /// # Returns
    ///
    /// - `f32` - Render scale cap (`0.85..=2.0`).
    pub fn render_scale_cap(self) -> f32 {
        match self {
            Self::Low => 0.85,
            Self::Medium => 1.15,
            Self::High => 1.5,
            Self::Ultra => 2.0,
        }
    }

    /// Encodes this quality preset into a stable numeric wire code (`0..=3`).
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant.
    pub fn to_u8(self) -> u8 {
        match self {
            Self::Low => 0,
            Self::Medium => 1,
            Self::High => 2,
            Self::Ultra => 3,
        }
    }

    /// Decodes a quality preset from its wire code, falling back to [`GraphicsQuality::High`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded quality preset.
    pub fn from_u8(val: u8) -> Self {
        match val {
            0 => Self::Low,
            1 => Self::Medium,
            2 => Self::High,
            3 => Self::Ultra,
            _ => Self::High,
        }
    }
}

/// Shader uniform flag and wire conversions for [`TonemapMode`].
impl TonemapMode {
    /// Returns the human-readable display name of this tonemap operator.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Tonemap mode label.
    pub fn name(self) -> &'static str {
        match self {
            Self::AgX => TONEMAP_NAME_AGX,
            Self::Aces => TONEMAP_NAME_ACES,
        }
    }

    /// Toggles to the alternate filmic tonemapping operator.
    ///
    /// # Returns
    ///
    /// - `Self` - Next tonemap mode.
    pub fn next(self) -> Self {
        match self {
            Self::AgX => Self::Aces,
            Self::Aces => Self::AgX,
        }
    }

    /// Returns the GPU uniform float selector (`1.0` for AgX, `0.0` for ACES).
    ///
    /// # Returns
    ///
    /// - `f32` - Shader uniform flag.
    pub fn agx_uniform_flag(self) -> f32 {
        match self {
            Self::AgX => 1.0,
            Self::Aces => 0.0,
        }
    }

    /// Encodes this tonemap mode into a stable numeric wire code (`0..=1`).
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant.
    pub fn to_u8(self) -> u8 {
        match self {
            Self::AgX => 0,
            Self::Aces => 1,
        }
    }

    /// Decodes a tonemap mode from its wire code, falling back to [`TonemapMode::AgX`].
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant.
    ///
    /// # Returns
    ///
    /// - `Self` - Decoded tonemap mode.
    pub fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Aces,
            _ => Self::AgX,
        }
    }
}

/// Bitmask helpers and localized metadata for [`AchievementId`].
impl AchievementId {
    /// Returns the unique single-bit flag representing this achievement in a 32-bit bitmask.
    ///
    /// # Returns
    ///
    /// - `u32` - Single-bit achievement flag.
    pub fn bit_mask(self) -> u32 {
        match self {
            Self::FirstRide => 1_u32 << 0,
            Self::StuntMaster => 1_u32 << 1,
            Self::HighRoller => 1_u32 << 2,
            Self::FiveStarSurvivor => 1_u32 << 3,
            Self::MissionVeteran => 1_u32 << 4,
            Self::WorldExplorer => 1_u32 << 5,
            Self::DriftKing => 1_u32 << 6,
            Self::SkyCaptain => 1_u32 << 7,
            Self::SeaWolf => 1_u32 << 8,
            Self::Marksman => 1_u32 << 9,
            Self::ArsenalMaster => 1_u32 << 10,
            Self::PhotoArtist => 1_u32 << 11,
        }
    }

    /// Returns the short achievement title displayed on unlock banners and the profile list.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Achievement title.
    pub fn title(self) -> &'static str {
        match self {
            Self::FirstRide => ACH_TITLE_FIRST_RIDE,
            Self::StuntMaster => ACH_TITLE_STUNT_MASTER,
            Self::HighRoller => ACH_TITLE_HIGH_ROLLER,
            Self::FiveStarSurvivor => ACH_TITLE_FIVE_STAR,
            Self::MissionVeteran => ACH_TITLE_MISSION_VETERAN,
            Self::WorldExplorer => ACH_TITLE_WORLD_EXPLORER,
            Self::DriftKing => ACH_TITLE_DRIFT_KING,
            Self::SkyCaptain => ACH_TITLE_SKY_CAPTAIN,
            Self::SeaWolf => ACH_TITLE_SEA_WOLF,
            Self::Marksman => ACH_TITLE_MARKSMAN,
            Self::ArsenalMaster => ACH_TITLE_ARSENAL_MASTER,
            Self::PhotoArtist => ACH_TITLE_PHOTO_ARTIST,
        }
    }

    /// Returns the human-readable unlock criterion description for this achievement.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Achievement description.
    pub fn description(self) -> &'static str {
        match self {
            Self::FirstRide => ACH_DESC_FIRST_RIDE,
            Self::StuntMaster => ACH_DESC_STUNT_MASTER,
            Self::HighRoller => ACH_DESC_HIGH_ROLLER,
            Self::FiveStarSurvivor => ACH_DESC_FIVE_STAR,
            Self::MissionVeteran => ACH_DESC_MISSION_VETERAN,
            Self::WorldExplorer => ACH_DESC_WORLD_EXPLORER,
            Self::DriftKing => ACH_DESC_DRIFT_KING,
            Self::SkyCaptain => ACH_DESC_SKY_CAPTAIN,
            Self::SeaWolf => ACH_DESC_SEA_WOLF,
            Self::Marksman => ACH_DESC_MARKSMAN,
            Self::ArsenalMaster => ACH_DESC_ARSENAL_MASTER,
            Self::PhotoArtist => ACH_DESC_PHOTO_ARTIST,
        }
    }

    /// Checks whether `id` is already unlocked in `mask`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Achievement bitmask.
    /// - `Self` - Achievement identifier to test.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if unlocked.
    pub fn is_unlocked(mask: u32, id: Self) -> bool {
        (mask & id.bit_mask()) != 0
    }

    /// Sets the bit for `id` in `mask`, returning the updated mask and whether it was newly unlocked.
    ///
    /// # Arguments
    ///
    /// - `u32` - Existing achievement bitmask.
    /// - `Self` - Achievement identifier to unlock.
    ///
    /// # Returns
    ///
    /// - `(u32, bool)` - Updated bitmask and `true` when transitioning from locked to unlocked.
    pub fn unlock(mask: u32, id: Self) -> (u32, bool) {
        let bit: u32 = id.bit_mask();
        let newly_unlocked: bool = (mask & bit) == 0;
        ((mask | bit) & ALL_ACHIEVEMENTS_MASK, newly_unlocked)
    }

    /// Counts how many valid Vice Coast achievements are unlocked in `mask`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Achievement bitmask.
    ///
    /// # Returns
    ///
    /// - `u32` - Unlocked achievement tally (`0..=12`).
    pub fn count_unlocked(mask: u32) -> u32 {
        (mask & ALL_ACHIEVEMENTS_MASK).count_ones()
    }
}

/// Sanitization, audio gain computation, and wire codec methods for [`GameSettings`].
impl GameSettings {
    /// Clamps every numerical setting into its valid finite domain, replacing NaN/Inf with defaults.
    pub fn sanitize(&mut self) {
        self.set_fov_deg(sanitize_f32(
            self.get_fov_deg(),
            SETTINGS_DEFAULT_FOV_DEG,
            SETTINGS_MIN_FOV_DEG,
            SETTINGS_MAX_FOV_DEG,
        ));
        self.set_mouse_sensitivity(sanitize_f32(
            self.get_mouse_sensitivity(),
            SETTINGS_DEFAULT_SENSITIVITY,
            SETTINGS_MIN_SENSITIVITY,
            SETTINGS_MAX_SENSITIVITY,
        ));
        self.set_master_volume(sanitize_f32(
            self.get_master_volume(),
            SETTINGS_DEFAULT_MASTER_VOL,
            0.0,
            1.0,
        ));
        self.set_sfx_volume(sanitize_f32(
            self.get_sfx_volume(),
            SETTINGS_DEFAULT_SFX_VOL,
            0.0,
            1.0,
        ));
        self.set_radio_volume(sanitize_f32(
            self.get_radio_volume(),
            SETTINGS_DEFAULT_RADIO_VOL,
            0.0,
            1.0,
        ));
        self.set_hud_scale(sanitize_f32(
            self.get_hud_scale(),
            SETTINGS_DEFAULT_HUD_SCALE,
            SETTINGS_MIN_HUD_SCALE,
            SETTINGS_MAX_HUD_SCALE,
        ));
    }

    /// Returns the effective SFX gain (`0.0` when muted, otherwise `master_volume * sfx_volume`).
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped SFX gain in `[0.0, 1.0]`.
    pub fn effective_sfx_volume(&self) -> f32 {
        if self.get_muted() {
            0.0
        } else {
            (self.get_master_volume() * self.get_sfx_volume()).clamp(0.0, 1.0)
        }
    }

    /// Returns the effective radio gain (`0.0` when muted, otherwise `master_volume * radio_volume`).
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped radio gain in `[0.0, 1.0]`.
    pub fn effective_radio_volume(&self) -> f32 {
        if self.get_muted() {
            0.0
        } else {
            (self.get_master_volume() * self.get_radio_volume()).clamp(0.0, 1.0)
        }
    }

    /// Encodes these settings into a CRC32-verified text wire payload.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized settings payload.
    pub fn encode(&self) -> String {
        encode_game_settings(self)
    }

    /// Decodes and validates a CRC32-protected settings wire payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw serialized settings text.
    ///
    /// # Returns
    ///
    /// - `Result<Self, SaveLoadError>` - Decoded settings or corruption/schema error.
    pub fn decode(raw: &str) -> Result<Self, SaveLoadError> {
        decode_game_settings(raw)
    }
}

/// Construction helpers for [`SaveSlotSummary`].
impl SaveSlotSummary {
    /// Creates an unoccupied slot summary placeholder for `slot_index`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Zero-based save slot index (`0..4`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty save slot summary card.
    pub fn empty(slot_index: u8) -> Self {
        Self {
            slot_index,
            occupied: false,
            timestamp_secs: 0,
            play_time_secs: 0.0,
            protagonist: Protagonist::Michael,
            district: District::Downtown,
            cash: 0,
            missions_completed: 0,
            achievements_count: 0,
        }
    }

    /// Creates an occupied slot summary card projected from a decoded [`SaveSlotData`].
    ///
    /// # Arguments
    ///
    /// - `&SaveSlotData` - Decoded save snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated occupied save slot summary card.
    pub fn from_slot(data: &SaveSlotData) -> Self {
        Self {
            slot_index: data.get_slot_index(),
            occupied: true,
            timestamp_secs: data.get_timestamp_secs(),
            play_time_secs: data.get_play_time_secs(),
            protagonist: data.get_protagonist(),
            district: data.get_district(),
            cash: data.get_cash(),
            missions_completed: data.get_missions_completed(),
            achievements_count: AchievementId::count_unlocked(data.get_achievements_mask()),
        }
    }
}

/// Sanitization, summary projection, and wire codec methods for [`SaveSlotData`].
impl SaveSlotData {
    /// Clamps every numeric field, bitmask, skill rating, and coordinate to safe finite bounds.
    pub fn sanitize(&mut self) {
        let max_slot: u8 = (SAVE_SLOT_COUNT.saturating_sub(1)) as u8;
        self.set_slot_index(self.get_slot_index().min(max_slot));
        self.set_play_time_secs(sanitize_f32(
            self.get_play_time_secs(),
            0.0,
            0.0,
            SAVE_MAX_PLAY_TIME_SECS,
        ));
        let pos: [f32; 3] = self.get_player_pos();
        let safe_pos: [f32; 3] = [
            sanitize_f32(
                pos[0],
                PLAYER_SPAWN_POS[0],
                -CITY_HALF_EXTENT,
                CITY_HALF_EXTENT,
            ),
            sanitize_f32(pos[1], PLAYER_SPAWN_POS[1], -20.0, 600.0),
            sanitize_f32(
                pos[2],
                PLAYER_SPAWN_POS[2],
                -CITY_HALF_EXTENT,
                CITY_HALF_EXTENT,
            ),
        ];
        self.set_player_pos(safe_pos);
        let raw_yaw: f32 = self.get_player_yaw();
        let safe_yaw: f32 = if raw_yaw.is_finite() {
            raw_yaw.rem_euclid(TAU)
        } else {
            0.0
        };
        self.set_player_yaw(safe_yaw);
        self.set_health(sanitize_f32(self.get_health(), 100.0, 0.0, 100.0));
        self.set_armor(sanitize_f32(self.get_armor(), 0.0, 0.0, 100.0));
        self.set_cash(self.get_cash().min(SAVE_MAX_CASH));
        let mut skills: PlayerSkills = self.get_skills();
        let base: PlayerSkills = self.get_protagonist().base_skills();
        skills.set_stamina(sanitize_f32(
            skills.get_stamina(),
            base.get_stamina(),
            0.0,
            100.0,
        ));
        skills.set_driving(sanitize_f32(
            skills.get_driving(),
            base.get_driving(),
            0.0,
            100.0,
        ));
        skills.set_shooting(sanitize_f32(
            skills.get_shooting(),
            base.get_shooting(),
            0.0,
            100.0,
        ));
        skills.set_flying(sanitize_f32(
            skills.get_flying(),
            base.get_flying(),
            0.0,
            100.0,
        ));
        skills.set_strength(sanitize_f32(
            skills.get_strength(),
            base.get_strength(),
            0.0,
            100.0,
        ));
        self.set_skills(skills);
        self.set_reputation(self.get_reputation().clamp(MIN_REPUTATION, MAX_REPUTATION));
        let raw_tod: f32 = self.get_time_of_day();
        let safe_tod: f32 = if raw_tod.is_finite() {
            raw_tod.rem_euclid(24.0)
        } else {
            12.5
        };
        self.set_time_of_day(safe_tod);
        let max_weapon_slot: usize = WEAPON_SLOT_COUNT.saturating_sub(1);
        self.set_active_weapon_slot(self.get_active_weapon_slot().min(max_weapon_slot));
        let disc_mask: u16 = (self.get_discovered_districts_mask()
            | district_bit_mask(self.get_district()))
            & ALL_DISTRICTS_MASK;
        self.set_discovered_districts_mask(disc_mask);
        self.set_achievements_mask(self.get_achievements_mask() & ALL_ACHIEVEMENTS_MASK);
        if self.get_garage_vehicles().len() > SAVE_MAX_GARAGE_VEHICLES {
            self.get_mut_garage_vehicles()
                .truncate(SAVE_MAX_GARAGE_VEHICLES);
        }
        let wp: [f32; 2] = self.get_custom_waypoint_xz();
        let safe_wp: [f32; 2] = [
            sanitize_f32(wp[0], 0.0, -CITY_HALF_EXTENT, CITY_HALF_EXTENT),
            sanitize_f32(wp[1], 0.0, -CITY_HALF_EXTENT, CITY_HALF_EXTENT),
        ];
        self.set_custom_waypoint_xz(safe_wp);
    }

    /// Projects this full save snapshot into a lightweight [`SaveSlotSummary`] UI card.
    ///
    /// # Returns
    ///
    /// - `SaveSlotSummary` - Occupied slot summary metadata.
    pub fn to_summary(&self) -> SaveSlotSummary {
        SaveSlotSummary::from_slot(self)
    }

    /// Encodes this save snapshot into a CRC32-protected text wire payload.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized save payload.
    pub fn encode(&self) -> String {
        encode_save_slot(self)
    }

    /// Decodes and validates a CRC32-protected save payload, migrating legacy `schema=0` saves cleanly to v1.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw serialized save text.
    ///
    /// # Returns
    ///
    /// - `Result<Self, SaveLoadError>` - Decoded and sanitized save snapshot or error.
    pub fn decode(raw: &str) -> Result<Self, SaveLoadError> {
        decode_save_slot(raw)
    }
}

/// Static checksum and wire serialization helpers grouped under [`SaveCodec`].
impl SaveCodec {
    /// Computes the standard IEEE 802.3 CRC32 checksum of `bytes`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Input byte slice.
    ///
    /// # Returns
    ///
    /// - `u32` - 32-bit IEEE CRC32 digest.
    pub fn crc32_bytes(bytes: &[u8]) -> u32 {
        compute_crc32(bytes)
    }

    /// Encodes a [`SaveSlotData`] snapshot into a CRC32-protected text payload.
    ///
    /// # Arguments
    ///
    /// - `&SaveSlotData` - Save snapshot to encode.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized save text.
    pub fn encode_slot(data: &SaveSlotData) -> String {
        encode_save_slot(data)
    }

    /// Decodes and validates a [`SaveSlotData`] payload with legacy v0 migration support.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw serialized save text.
    ///
    /// # Returns
    ///
    /// - `Result<SaveSlotData, SaveLoadError>` - Decoded save snapshot or error.
    pub fn decode_slot(raw: &str) -> Result<SaveSlotData, SaveLoadError> {
        decode_save_slot(raw)
    }

    /// Encodes [`GameSettings`] into a CRC32-protected text payload.
    ///
    /// # Arguments
    ///
    /// - `&GameSettings` - Settings snapshot to encode.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized settings text.
    pub fn encode_settings(settings: &GameSettings) -> String {
        encode_game_settings(settings)
    }

    /// Decodes and validates a [`GameSettings`] wire payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw serialized settings text.
    ///
    /// # Returns
    ///
    /// - `Result<GameSettings, SaveLoadError>` - Decoded settings or error.
    pub fn decode_settings(raw: &str) -> Result<GameSettings, SaveLoadError> {
        decode_game_settings(raw)
    }
}

/// [`SaveBackend`] implementation for [`InMemorySaveBackend`].
impl SaveBackend for InMemorySaveBackend {
    /// Reads a key from the in-memory map.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `Result<String, SaveLoadError>` - Stored payload or [`SaveLoadError::NotFound`].
    fn read_key(&self, key: &str) -> Result<String, SaveLoadError> {
        match self.get_entries().get(key) {
            Some(val) => Ok(val.clone()),
            None => Err(SaveLoadError::NotFound),
        }
    }

    /// Inserts or replaces a key inside the in-memory map.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    /// - `&str` - Payload string to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Always returns `Ok(())`.
    fn write_key(&mut self, key: &str, payload: &str) -> Result<(), SaveLoadError> {
        let _: Option<String> = self
            .get_mut_entries()
            .insert(key.to_string(), payload.to_string());
        Ok(())
    }

    /// Removes a key from the in-memory map if present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    fn delete_key(&mut self, key: &str) {
        let _: Option<String> = self.get_mut_entries().remove(key);
    }
}

/// Native filesystem path helpers for [`DiskAtomicSaveBackend`].
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DiskAtomicSaveBackend`].
impl DiskAtomicSaveBackend {
    /// Creates a native atomic disk backend rooted at `dir`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Save directory path.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured disk backend.
    pub fn at_directory(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Returns the root save directory as a borrowed [`Path`].
    ///
    /// # Returns
    ///
    /// - `&Path` - Root save directory path.
    pub fn dir_path(&self) -> &Path {
        self.get_dir().as_path()
    }

    /// Resolves a logical storage key to a sanitized file path inside the save directory.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Sanitized target file path.
    pub fn resolve_path(&self, key: &str) -> PathBuf {
        let filename: String = sanitize_disk_filename(key);
        self.get_dir().join(filename)
    }
}

/// Atomic native disk [`SaveBackend`] implementation for [`DiskAtomicSaveBackend`].
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`SaveBackend`] for [`DiskAtomicSaveBackend`].
impl SaveBackend for DiskAtomicSaveBackend {
    /// Reads the UTF-8 contents of the file backing `key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `Result<String, SaveLoadError>` - File contents, [`SaveLoadError::NotFound`], or [`SaveLoadError::IoFailure`].
    fn read_key(&self, key: &str) -> Result<String, SaveLoadError> {
        let path: PathBuf = self.resolve_path(key);
        if !path.exists() {
            return Err(SaveLoadError::NotFound);
        }
        match read_to_string(&path) {
            Ok(text) => Ok(text),
            Err(_) => {
                if !path.exists() {
                    Err(SaveLoadError::NotFound)
                } else {
                    Err(SaveLoadError::IoFailure)
                }
            }
        }
    }

    /// Durably writes `payload` to `<path>.tmp`, flushes/syncs, and atomically renames over `<path>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    /// - `&str` - Serialized payload text.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Ok on atomic commit, or [`SaveLoadError::IoFailure`].
    fn write_key(&mut self, key: &str, payload: &str) -> Result<(), SaveLoadError> {
        if create_dir_all(self.get_dir()).is_err() {
            return Err(SaveLoadError::IoFailure);
        }
        let final_path: PathBuf = self.resolve_path(key);
        let tmp_name: String = format!("{}.tmp", sanitize_disk_filename(key));
        let tmp_path: PathBuf = self.get_dir().join(tmp_name);
        let mut file: File = match File::create(&tmp_path) {
            Ok(handle) => handle,
            Err(_) => return Err(SaveLoadError::IoFailure),
        };
        if file.write_all(payload.as_bytes()).is_err() {
            let _: bool = remove_file(&tmp_path).is_ok();
            return Err(SaveLoadError::IoFailure);
        }
        if file.flush().is_err() || file.sync_all().is_err() {
            let _: bool = remove_file(&tmp_path).is_ok();
            return Err(SaveLoadError::IoFailure);
        }
        drop(file);
        match rename(&tmp_path, &final_path) {
            Ok(()) => Ok(()),
            Err(_) => {
                let _: bool = remove_file(&tmp_path).is_ok();
                Err(SaveLoadError::IoFailure)
            }
        }
    }

    /// Deletes the file backing `key` if it exists.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    fn delete_key(&mut self, key: &str) {
        let path: PathBuf = self.resolve_path(key);
        let _: bool = remove_file(&path).is_ok();
    }
}

/// Browser `localStorage` construction helpers for [`WebLocalSaveBackend`].
#[cfg(target_arch = "wasm32")]
/// Inherent implementation of [`WebLocalSaveBackend`].
impl WebLocalSaveBackend {
    /// Creates a browser `localStorage` backend using the default Vice Coast key prefix.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured WebAssembly storage backend.
    pub fn create_default() -> Self {
        Self {
            key_prefix: WEB_STORAGE_KEY_PREFIX.to_string(),
        }
    }

    /// Builds the namespaced `localStorage` key for `key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `String` - Prefixed `localStorage` key.
    fn full_key(&self, key: &str) -> String {
        format!("{}{}", self.get_key_prefix(), key)
    }

    /// Acquires the browser `window.localStorage` handle when available.
    ///
    /// # Returns
    ///
    /// - `Option<Storage>` - Browser `Storage` object if permitted and available.
    fn acquire_storage() -> Option<Storage> {
        window().and_then(|win: Window| win.local_storage().ok().flatten())
    }
}

/// Browser `localStorage` [`SaveBackend`] implementation for [`WebLocalSaveBackend`].
#[cfg(target_arch = "wasm32")]
/// Implements [`SaveBackend`] for [`WebLocalSaveBackend`].
impl SaveBackend for WebLocalSaveBackend {
    /// Reads a prefixed item from `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `Result<String, SaveLoadError>` - Stored string, [`SaveLoadError::NotFound`], or [`SaveLoadError::IoFailure`].
    fn read_key(&self, key: &str) -> Result<String, SaveLoadError> {
        let storage: Storage = match Self::acquire_storage() {
            Some(st) => st,
            None => return Err(SaveLoadError::IoFailure),
        };
        let full: String = self.full_key(key);
        match storage.get_item(&full) {
            Ok(Some(val)) => Ok(val),
            Ok(None) => Err(SaveLoadError::NotFound),
            Err(_) => Err(SaveLoadError::IoFailure),
        }
    }

    /// Persists a prefixed item into `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    /// - `&str` - Serialized payload text.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Ok on success or [`SaveLoadError::IoFailure`].
    fn write_key(&mut self, key: &str, payload: &str) -> Result<(), SaveLoadError> {
        let storage: Storage = match Self::acquire_storage() {
            Some(st) => st,
            None => return Err(SaveLoadError::IoFailure),
        };
        let full: String = self.full_key(key);
        match storage.set_item(&full, payload) {
            Ok(()) => Ok(()),
            Err(_) => Err(SaveLoadError::IoFailure),
        }
    }

    /// Removes a prefixed item from `window.localStorage`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    fn delete_key(&mut self, key: &str) {
        if let Some(storage) = Self::acquire_storage() {
            let full: String = self.full_key(key);
            let _: bool = storage.remove_item(&full).is_ok();
        }
    }
}

/// High-level save slot, backup-rotation, corruption-recovery, and settings storage API for [`SaveStorage`].
impl SaveStorage {
    /// Creates an isolated in-memory [`SaveStorage`] suitable for unit tests and headless verification.
    ///
    /// # Returns
    ///
    /// - `Self` - In-memory save storage coordinator.
    pub fn in_memory() -> Self {
        Self {
            backend: Box::new(InMemorySaveBackend::default()),
            backend_name: BACKEND_NAME_MEMORY,
        }
    }

    /// Creates the default platform [`SaveStorage`] (atomic disk on native, `localStorage` on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Self` - Platform-backed save storage coordinator.
    pub fn platform_default() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::at_directory(default_native_save_dir())
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                backend: Box::new(WebLocalSaveBackend::create_default()),
                backend_name: BACKEND_NAME_WEB,
            }
        }
    }

    /// Creates a native atomic disk [`SaveStorage`] storing all slots and settings under `dir`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Destination directory path.
    ///
    /// # Returns
    ///
    /// - `Self` - Atomic disk save storage coordinator.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn at_directory(dir: PathBuf) -> Self {
        Self {
            backend: Box::new(DiskAtomicSaveBackend::at_directory(dir)),
            backend_name: BACKEND_NAME_DISK,
        }
    }

    /// Wraps a caller-provided [`SaveBackend`] trait object.
    ///
    /// # Arguments
    ///
    /// - `Box<dyn SaveBackend>` - Custom storage backend instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Save storage coordinator backed by the supplied backend.
    pub fn from_backend(backend: Box<dyn SaveBackend>) -> Self {
        Self {
            backend,
            backend_name: BACKEND_NAME_CUSTOM,
        }
    }

    /// Returns the primary storage key for save `slot`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index (`0..4`).
    ///
    /// # Returns
    ///
    /// - `String` - Primary slot storage key.
    pub fn slot_key(slot: u8) -> String {
        slot_key_name(slot)
    }

    /// Returns the `.bak` backup storage key for save `slot`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index (`0..4`).
    ///
    /// # Returns
    ///
    /// - `String` - Backup slot storage key.
    pub fn slot_backup_key(slot: u8) -> String {
        slot_backup_key_name(slot)
    }

    /// Returns the primary storage key for persisted game settings.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Primary settings key.
    pub fn settings_key() -> &'static str {
        STORAGE_KEY_SETTINGS
    }

    /// Returns the `.bak` backup storage key for persisted game settings.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Backup settings key.
    pub fn settings_backup_key() -> &'static str {
        STORAGE_KEY_SETTINGS_BAK
    }

    /// Writes a raw payload string directly under `key` (useful for migration and corruption-recovery testing).
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    /// - `&str` - Raw payload string.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Backend write result.
    pub fn write_raw_key(&mut self, key: &str, payload: &str) -> Result<(), SaveLoadError> {
        self.get_mut_backend().write_key(key, payload)
    }

    /// Reads the raw payload string stored directly under `key`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage key.
    ///
    /// # Returns
    ///
    /// - `Result<String, SaveLoadError>` - Stored raw text or backend error.
    pub fn read_raw_key(&self, key: &str) -> Result<String, SaveLoadError> {
        self.get_backend().read_key(key)
    }

    /// Rotates any valid existing primary slot file into `.bak`, then atomically writes the new save snapshot.
    ///
    /// # Arguments
    ///
    /// - `u8` - Target save slot index (`0` = Autosave, `1..=3` = Manual).
    /// - `&SaveSlotData` - Save snapshot to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Ok on durable commit, or validation/I/O error.
    pub fn save_slot(&mut self, slot: u8, data: &SaveSlotData) -> Result<(), SaveLoadError> {
        if usize::from(slot) >= SAVE_SLOT_COUNT {
            return Err(SaveLoadError::MalformedPayload);
        }
        let mut normalized: SaveSlotData = data.clone();
        normalized.set_schema_version(SAVE_SCHEMA_VERSION);
        normalized.set_slot_index(slot);
        if normalized.get_timestamp_secs() == 0 {
            normalized.set_timestamp_secs(current_unix_timestamp_secs());
        }
        normalized.sanitize();
        let primary_key: String = Self::slot_key(slot);
        let backup_key: String = Self::slot_backup_key(slot);
        if let Ok(existing) = self.get_backend().read_key(&primary_key)
            && SaveSlotData::decode(&existing).is_ok()
        {
            let _: Result<(), SaveLoadError> =
                self.get_mut_backend().write_key(&backup_key, &existing);
        }
        let encoded: String = normalized.encode();
        self.get_mut_backend().write_key(&primary_key, &encoded)
    }

    /// Loads save `slot`, automatically falling back to `.bak` if primary is corrupted or malformed.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index (`0..4`).
    ///
    /// # Returns
    ///
    /// - `Result<SaveSlotData, SaveLoadError>` - Loaded snapshot or load error.
    pub fn load_slot(&self, slot: u8) -> Result<SaveSlotData, SaveLoadError> {
        if usize::from(slot) >= SAVE_SLOT_COUNT {
            return Err(SaveLoadError::NotFound);
        }
        let primary_key: String = Self::slot_key(slot);
        let primary_err: SaveLoadError = match self.get_backend().read_key(&primary_key) {
            Ok(raw) => match SaveSlotData::decode(&raw) {
                Ok(data) => return Ok(data),
                Err(err) => err,
            },
            Err(err) => err,
        };
        if matches!(
            primary_err,
            SaveLoadError::CorruptedChecksum
                | SaveLoadError::MalformedPayload
                | SaveLoadError::NotFound
        ) {
            let backup_key: String = Self::slot_backup_key(slot);
            if let Ok(bak_raw) = self.get_backend().read_key(&backup_key)
                && let Ok(bak_data) = SaveSlotData::decode(&bak_raw)
            {
                return Ok(bak_data);
            }
        }
        Err(primary_err)
    }

    /// Permanently deletes both the primary and `.bak` backup data for `slot`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Save slot index (`0..4`).
    pub fn delete_slot(&mut self, slot: u8) {
        if usize::from(slot) >= SAVE_SLOT_COUNT {
            return;
        }
        let primary_key: String = Self::slot_key(slot);
        let backup_key: String = Self::slot_backup_key(slot);
        self.get_mut_backend().delete_key(&primary_key);
        self.get_mut_backend().delete_key(&backup_key);
    }

    /// Builds card metadata summaries for all four save slots (`0` = Autosave, `1..=3` = Manual).
    ///
    /// # Returns
    ///
    /// - `[SaveSlotSummary; SAVE_SLOT_COUNT]` - Fixed array of slot summaries ordered by slot index.
    pub fn slot_summaries(&self) -> [SaveSlotSummary; SAVE_SLOT_COUNT] {
        let mut out: [SaveSlotSummary; SAVE_SLOT_COUNT] = [
            SaveSlotSummary::empty(0),
            SaveSlotSummary::empty(1),
            SaveSlotSummary::empty(2),
            SaveSlotSummary::empty(3),
        ];
        for (idx, item) in out.iter_mut().enumerate() {
            let slot: u8 = idx as u8;
            if let Ok(data) = self.load_slot(slot) {
                *item = data.to_summary();
            }
        }
        out
    }

    /// Returns the slot index of the most recently saved occupied slot for the Continue button.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Most recent occupied slot index, or `None` when all slots are empty.
    pub fn latest_occupied_slot(&self) -> Option<u8> {
        let summaries: [SaveSlotSummary; SAVE_SLOT_COUNT] = self.slot_summaries();
        let mut best_slot: Option<u8> = None;
        let mut best_ts: u64 = 0;
        for summary in summaries {
            if !summary.get_occupied() {
                continue;
            }
            let ts: u64 = summary.get_timestamp_secs();
            if best_slot.is_none() || ts >= best_ts {
                best_slot = Some(summary.get_slot_index());
                best_ts = ts;
            }
        }
        best_slot
    }

    /// Rotates any valid existing settings file to `.bak`, then atomically persists `settings`.
    ///
    /// # Arguments
    ///
    /// - `&GameSettings` - Settings snapshot to save.
    ///
    /// # Returns
    ///
    /// - `Result<(), SaveLoadError>` - Ok on durable commit or I/O error.
    pub fn save_settings(&mut self, settings: &GameSettings) -> Result<(), SaveLoadError> {
        if let Ok(existing) = self.get_backend().read_key(STORAGE_KEY_SETTINGS)
            && GameSettings::decode(&existing).is_ok()
        {
            let _: Result<(), SaveLoadError> = self
                .get_mut_backend()
                .write_key(STORAGE_KEY_SETTINGS_BAK, &existing);
        }
        let encoded: String = settings.encode();
        self.get_mut_backend()
            .write_key(STORAGE_KEY_SETTINGS, &encoded)
    }

    /// Loads persisted [`GameSettings`], falling back automatically to `.bak` and then [`GameSettings::default`].
    ///
    /// # Returns
    ///
    /// - `GameSettings` - Loaded or safely defaulted game settings.
    pub fn load_settings(&self) -> GameSettings {
        if let Ok(raw) = self.get_backend().read_key(STORAGE_KEY_SETTINGS)
            && let Ok(settings) = GameSettings::decode(&raw)
        {
            return settings;
        }
        if let Ok(bak_raw) = self.get_backend().read_key(STORAGE_KEY_SETTINGS_BAK)
            && let Ok(settings) = GameSettings::decode(&bak_raw)
        {
            return settings;
        }
        GameSettings::default()
    }
}
