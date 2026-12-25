use super::*;

#[test]
fn save_codec_crc32_ieee_vector_and_settings_roundtrip() {
    let digest: u32 = SaveCodec::crc32_bytes(b"123456789");
    assert_eq!(digest, 0xCBF4_3926);
    let mut settings: GameSettings = GameSettings::default();
    settings.set_quality(GraphicsQuality::Ultra);
    settings.set_tonemap(TonemapMode::Aces);
    settings.set_fov_deg(85.0);
    settings.set_mouse_sensitivity(1.75);
    settings.set_invert_y(true);
    settings.set_master_volume(0.7);
    settings.set_sfx_volume(0.8);
    settings.set_radio_volume(0.4);
    settings.set_muted(false);
    settings.set_show_fps(true);
    settings.set_hud_scale(1.15);
    let encoded: String = SaveCodec::encode_settings(&settings);
    let decoded: Result<GameSettings, SaveLoadError> = SaveCodec::decode_settings(&encoded);
    assert_eq!(decoded, Ok(settings));
    let mut corrupted: String = encoded.clone();
    corrupted = corrupted.replace("fov_deg=85", "fov_deg=99");
    assert_eq!(
        SaveCodec::decode_settings(&corrupted),
        Err(SaveLoadError::CorruptedChecksum)
    );
    let mut dirty: GameSettings = GameSettings::default();
    dirty.set_fov_deg(f32::NAN);
    dirty.set_mouse_sensitivity(f32::INFINITY);
    dirty.set_master_volume(-5.0);
    dirty.set_hud_scale(9.0);
    dirty.sanitize();
    assert!((dirty.get_fov_deg() - SETTINGS_DEFAULT_FOV_DEG).abs() < 1e-4);
    assert!((dirty.get_mouse_sensitivity() - SETTINGS_DEFAULT_SENSITIVITY).abs() < 1e-4);
    assert!((dirty.get_master_volume()).abs() < 1e-4);
    assert!((dirty.get_hud_scale() - SETTINGS_MAX_HUD_SCALE).abs() < 1e-4);
}

#[test]
fn save_slot_v1_roundtrip_v0_migration_and_future_schema_rejection() {
    let mut slot: SaveSlotData = SaveSlotData::default();
    slot.set_slot_index(2);
    slot.set_timestamp_secs(1_735_000_123);
    slot.set_play_time_secs(428.5);
    slot.set_protagonist(Protagonist::Trevor);
    slot.set_district(District::HarborDocks);
    slot.set_player_pos([480.0, 0.25, 576.0]);
    slot.set_player_yaw(1.25);
    slot.set_health(88.0);
    slot.set_armor(64.0);
    slot.set_cash(125_400);
    slot.set_reputation(42);
    slot.set_stunt_count(5);
    slot.set_kill_streak(7);
    slot.set_wasted_count(1);
    slot.set_busted_count(2);
    slot.set_time_of_day(19.5);
    slot.set_weather(WeatherKind::Rain);
    slot.set_active_weapon_slot(6);
    slot.set_missions_completed(4);
    slot.set_next_mission_idx(4);
    slot.set_discovered_districts_mask(0b11_1111_1111);
    slot.set_achievements_mask(0b1011);
    slot.set_garage_vehicles(vec![
        VehicleKind::Lambo,
        VehicleKind::Bike,
        VehicleKind::Truck,
    ]);
    slot.set_custom_waypoint_active(true);
    slot.set_custom_waypoint_xz([940.0, 240.0]);
    let raw: String = SaveCodec::encode_slot(&slot);
    let parsed_res: Result<SaveSlotData, SaveLoadError> = SaveCodec::decode_slot(&raw);
    assert!(parsed_res.is_ok());
    if let Ok(parsed) = parsed_res {
        assert_eq!(parsed.get_schema_version(), SAVE_SCHEMA_VERSION);
        assert_eq!(parsed.get_slot_index(), 2);
        assert_eq!(parsed.get_timestamp_secs(), 1_735_000_123);
        assert_eq!(parsed.get_protagonist(), Protagonist::Trevor);
        assert_eq!(parsed.get_district(), District::HarborDocks);
        assert_eq!(parsed.get_cash(), 125_400);
        assert_eq!(parsed.get_weather(), WeatherKind::Rain);
        assert_eq!(parsed.get_active_weapon_slot(), 6);
        assert_eq!(parsed.get_missions_completed(), 4);
        assert_eq!(parsed.get_achievements_mask(), 0b1011);
        assert_eq!(parsed.get_garage_vehicles().len(), 3);
        assert!(parsed.get_custom_waypoint_active());
    }
    let v0_body: &str = "magic=EUVGTA_SAVE\nschema=0\nslot=1\nprotagonist=1\ncash=54321\n";
    let v0_crc: u32 = SaveCodec::crc32_bytes(v0_body.as_bytes());
    let v0_payload: String = format!("{v0_body}crc={v0_crc:08x}\n");
    let v0_res: Result<SaveSlotData, SaveLoadError> = SaveCodec::decode_slot(&v0_payload);
    assert!(v0_res.is_ok());
    if let Ok(migrated) = v0_res {
        assert_eq!(migrated.get_schema_version(), SAVE_SCHEMA_VERSION);
        assert_eq!(migrated.get_cash(), 54_321);
        assert_eq!(migrated.get_protagonist(), Protagonist::Franklin);
    }
    let future_body: &str = "magic=EUVGTA_SAVE\nschema=999\nslot=1\ncash=100\n";
    let future_crc: u32 = SaveCodec::crc32_bytes(future_body.as_bytes());
    let future_payload: String = format!("{future_body}crc={future_crc:08x}\n");
    let future_res: Result<SaveSlotData, SaveLoadError> = SaveCodec::decode_slot(&future_payload);
    assert!(matches!(
        future_res,
        Err(SaveLoadError::UnsupportedSchema(999))
    ));
    assert!(SaveCodec::decode_slot("GARBAGE_TRUNCATED").is_err());
    assert!(SaveCodec::decode_slot("").is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn disk_atomic_save_backend_roundtrip_and_bak_corruption_recovery() {
    let dir: PathBuf = temp_dir().join("euv_gta_test_atomic_save_v1");
    drop(remove_dir_all(&dir));
    let mut storage: SaveStorage = SaveStorage::at_directory(dir.clone());
    let mut snap1: SaveSlotData = SaveSlotData::default();
    snap1.set_slot_index(1);
    snap1.set_cash(77_777);
    snap1.set_timestamp_secs(1000);
    assert_eq!(storage.save_slot(1, &snap1), Ok(()));
    let mut snap2: SaveSlotData = snap1.clone();
    snap2.set_cash(88_888);
    snap2.set_timestamp_secs(2000);
    assert_eq!(storage.save_slot(1, &snap2), Ok(()));
    let loaded_ok: Result<SaveSlotData, SaveLoadError> = storage.load_slot(1);
    assert!(loaded_ok.is_ok());
    if let Ok(ok_data) = loaded_ok {
        assert_eq!(ok_data.get_cash(), 88_888);
    }
    let primary_key: String = SaveStorage::slot_key(1);
    assert_eq!(
        storage.write_raw_key(&primary_key, "CORRUPTED_BY_POWER_LOSS"),
        Ok(())
    );
    let recovered: Result<SaveSlotData, SaveLoadError> = storage.load_slot(1);
    assert!(recovered.is_ok());
    if let Ok(bak_data) = recovered {
        assert_eq!(bak_data.get_cash(), 77_777);
    }
    storage.delete_slot(1);
    assert!(matches!(storage.load_slot(1), Err(SaveLoadError::NotFound)));
    drop(remove_dir_all(&dir));
}

#[test]
fn vice_scene_save_load_continue_settings_and_twelve_achievements() {
    let mut scene: ViceScene = ViceScene::create_with_storage(true, SaveStorage::in_memory());
    scene.start_from_lobby();
    scene.set_cash(66_600);
    scene.set_time_of_day(0.75);
    scene.set_weather(WeatherKind::SunsetHaze);
    scene.set_custom_waypoint(Some([712.0, 240.0]));
    scene.cycle_protagonist();
    let expected_protag: Protagonist = scene.get_profile().get_protagonist();
    assert_eq!(scene.save_to_slot(2), Ok(()));
    scene.set_cash(100);
    scene.set_time_of_day(0.1);
    scene.set_weather(WeatherKind::Fog);
    scene.cycle_protagonist();
    assert_eq!(scene.load_from_slot(2), Ok(()));
    assert_eq!(scene.get_cash(), 66_600);
    assert_eq!(scene.get_profile().get_protagonist(), expected_protag);
    assert_eq!(scene.get_weather(), WeatherKind::SunsetHaze);
    assert!((scene.get_time_of_day() - 0.75).abs() < 1e-3);
    assert_eq!(scene.get_custom_waypoint(), Some([712.0, 240.0]));
    scene.set_phase(GamePhase::Lobby);
    assert!(scene.continue_latest_save());
    assert_eq!(scene.get_phase(), GamePhase::Playing);
    let mut custom_st: GameSettings = scene.get_settings();
    custom_st.set_quality(GraphicsQuality::Medium);
    custom_st.set_tonemap(TonemapMode::Aces);
    custom_st.set_show_fps(true);
    scene.set_settings(custom_st);
    scene.apply_and_persist_settings();
    assert_eq!(
        scene.get_storage().load_settings().get_quality(),
        GraphicsQuality::Medium
    );
    assert_eq!(ALL_ACHIEVEMENTS.len(), 12);
    for ach in ALL_ACHIEVEMENTS {
        assert!(!ach.title().is_empty());
        assert!(!ach.description().is_empty());
        scene.unlock_achievement(ach);
    }
    assert_eq!(
        AchievementId::count_unlocked(scene.get_achievements_mask()),
        12
    );
    scene.unlock_achievement(AchievementId::FirstRide);
    assert_eq!(
        AchievementId::count_unlocked(scene.get_achievements_mask()),
        12
    );
}

#[test]
fn ui_modals_and_headless_options_run_cleanly() {
    let mut scene: ViceScene = ViceScene::create_with_storage(true, SaveStorage::in_memory());
    assert_eq!(scene.get_active_modal(), MenuModal::None);
    scene.set_active_modal(MenuModal::Settings);
    assert_eq!(scene.get_active_modal(), MenuModal::Settings);
    scene.set_active_modal(MenuModal::SaveSlots);
    assert_eq!(scene.get_active_modal(), MenuModal::SaveSlots);
    scene.set_active_modal(MenuModal::Achievements);
    assert_eq!(scene.get_active_modal(), MenuModal::Achievements);
    scene.set_active_modal(MenuModal::WeaponWheel);
    assert_eq!(scene.get_active_modal(), MenuModal::WeaponWheel);
    let res_trainer: Result<(), PlatformError> =
        EuvGtaApp::run_with_options(true, true, true, false, None);
    assert!(res_trainer.is_ok());
    let res_settings: Result<(), PlatformError> =
        EuvGtaApp::run_with_options(true, true, false, true, None);
    assert!(res_settings.is_ok());
}
