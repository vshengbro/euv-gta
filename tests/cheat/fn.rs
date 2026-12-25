use super::*;

#[test]
fn classic_cheat_codes_all_27_trigger_case_insensitive_with_sliding_buffer() {
    assert_eq!(CLASSIC_CHEAT_CODES.len(), 27);
    let mut state: CheatState = CheatState::default();
    for &(code, expected_action, expected_label) in &CLASSIC_CHEAT_CODES {
        let mut matched: Option<(CheatAction, &'static str)> = None;
        let _n1: Option<(CheatAction, &'static str)> = state.push_code_char('x');
        let _n2: Option<(CheatAction, &'static str)> = state.push_code_char('z');
        for (idx, ch) in code.chars().enumerate() {
            let input_ch: char = if idx.is_multiple_of(2) {
                ch.to_ascii_lowercase()
            } else {
                ch.to_ascii_uppercase()
            };
            let res: Option<(CheatAction, &'static str)> = state.push_code_char(input_ch);
            if res.is_some() {
                matched = res;
            }
        }
        assert_eq!(matched, Some((expected_action, expected_label)));
    }
    assert!(state.get_code_buffer().len() <= CHEAT_CODE_BUFFER_LEN);
}

#[test]
fn cheat_trainer_seven_tabs_navigation_toggles_and_reset_all() {
    let mut state: CheatState = CheatState::default();
    assert!(!state.get_trainer_open());
    state.toggle_trainer();
    assert!(state.get_trainer_open());
    assert_eq!(ALL_CHEAT_TABS.len(), 7);
    for expected_tab in ALL_CHEAT_TABS {
        assert_eq!(state.get_trainer_tab(), expected_tab);
        let items: Vec<CheatTrainerItem> = state.current_tab_items();
        assert!(!items.is_empty());
        state.move_cursor(1);
        assert!(state.selected_action().is_some());
        state.move_cursor(-1);
        assert_eq!(state.get_trainer_cursor(), 0);
        state.next_tab();
    }
    assert_eq!(state.get_trainer_tab(), CheatTrainerTab::Player);
    state.prev_tab();
    assert_eq!(state.get_trainer_tab(), CheatTrainerTab::PhotoMode);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleGodMode);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleSuperJump);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleSuperRun);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleLowGravity);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleNoReload);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleVehicleIndestructible);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleNeverWanted);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::ToggleFreezeTime);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::CycleSlowMo);
    assert!((state.slow_mo_scale() - 0.5).abs() < 1e-4);
    let _: Option<&'static str> = state.apply_flag_action(CheatAction::CycleSlowMo);
    assert!((state.slow_mo_scale() - 0.25).abs() < 1e-4);
    assert!((state.gravity_scale() - CHEAT_LOW_GRAVITY_SCALE).abs() < 1e-4);
    assert!((state.jump_multiplier() - CHEAT_SUPER_JUMP_MULTIPLIER).abs() < 1e-4);
    assert!((state.run_multiplier() - CHEAT_SUPER_RUN_MULTIPLIER).abs() < 1e-4);
    assert!(state.active_cheat_count() >= 9);
    state.reset_all();
    assert_eq!(state.active_cheat_count(), 0);
    assert!((state.slow_mo_scale() - 1.0).abs() < 1e-4);
    assert!((state.gravity_scale() - 1.0).abs() < 1e-4);
    assert!((state.jump_multiplier() - 1.0).abs() < 1e-4);
    assert!((state.run_multiplier() - 1.0).abs() < 1e-4);
}

#[test]
fn photo_mode_six_dof_camera_filters_and_reset() {
    let mut pm: PhotoModeState = PhotoModeState::default();
    assert!(!pm.get_active());
    pm.enter_from([10.0, 2.0, 20.0], 0.0, 0.0);
    assert!(pm.get_active());
    let start_pos: [f32; 3] = pm.get_cam_pos();
    pm.step_camera(0.5, [1.0, 0.5, 1.0], [0.2, 0.1, 0.3], -10.0);
    let moved_pos: [f32; 3] = pm.get_cam_pos();
    assert!(moved_pos[1] > start_pos[1]);
    assert!((moved_pos[0] - start_pos[0]).abs() > 1.0 || (moved_pos[2] - start_pos[2]).abs() > 1.0);
    assert!(pm.get_cam_roll().abs() <= PHOTO_MAX_ROLL_RAD + 1e-4);
    assert!(pm.get_cam_pitch().abs() <= PHOTO_MAX_PITCH_RAD + 1e-4);
    assert!(pm.get_fov_deg() >= PHOTO_MIN_FOV_DEG && pm.get_fov_deg() <= PHOTO_MAX_FOV_DEG);
    pm.reset_camera();
    assert!((pm.get_cam_roll()).abs() < 1e-4);
    assert!((pm.get_fov_deg() - PHOTO_DEFAULT_FOV_DEG).abs() < 1e-4);
    assert_eq!(ALL_PHOTO_FILTERS.len(), 5);
    for filter in ALL_PHOTO_FILTERS {
        assert!(!filter.name().is_empty());
        assert!(filter.exposure_scale() > 0.5);
        let graded: [f32; 3] = filter.grade_rgb([0.6, 0.45, 0.3]);
        assert!(graded[0].is_finite() && graded[1].is_finite() && graded[2].is_finite());
        assert!(graded[0] >= 0.0 && graded[1] >= 0.0 && graded[2] >= 0.0);
    }
    pm.exit();
    assert!(!pm.get_active());
}

#[test]
fn vice_scene_cheat_actions_god_mode_no_reload_vehicles_and_teleport() {
    let mut scene: ViceScene = ViceScene::create_with_storage(true, SaveStorage::in_memory());
    scene.start_from_lobby();
    let initial_cash: u32 = scene.get_cash();
    scene.execute_cheat_action(CheatAction::MaxCash);
    assert!(scene.get_cash() >= initial_cash + CHEAT_MAX_CASH_GRANT);
    assert!(AchievementId::is_unlocked(
        scene.get_achievements_mask(),
        AchievementId::HighRoller
    ));
    scene.execute_cheat_action(CheatAction::ToggleGodMode);
    assert!(scene.get_cheats().get_god_mode());
    scene.execute_cheat_action(CheatAction::GiveAllWeapons);
    scene.execute_cheat_action(CheatAction::ToggleNoReload);
    scene.get_mut_combat().select_slot(4);
    scene.get_mut_input_tracker().set_pointer_locked(true);
    let mag_before: u16 = scene.get_combat().active_weapon().get_ammo_in_mag();
    let mut fire_input: InputState = InputState::default();
    let _: bool = fire_input
        .get_mut_buttons_down()
        .insert(PointerButton::Primary);
    scene.fixed_update(0.016, &fire_input);
    assert_eq!(
        scene.get_combat().active_weapon().get_ammo_in_mag(),
        mag_before
    );
    assert!(scene.get_weapons_fired_mask() != 0);
    let fleet_before: usize = scene.get_vehicles().get_vehicles().len();
    scene.execute_cheat_action(CheatAction::SpawnVehicle(VehicleKind::Bike));
    scene.execute_cheat_action(CheatAction::SpawnVehicle(VehicleKind::Truck));
    assert_eq!(scene.get_vehicles().get_vehicles().len(), fleet_before + 2);
    scene.execute_cheat_action(CheatAction::SetWantedStars(5));
    assert_eq!(scene.get_npcs().get_wanted().get_stars(), 5);
    scene.execute_cheat_action(CheatAction::ToggleNeverWanted);
    assert_eq!(scene.get_npcs().get_wanted().get_stars(), 0);
    scene.execute_cheat_action(CheatAction::TeleportLandmark(4));
    let lm4: [f32; 3] = ALL_LANDMARKS[4].get_pos();
    assert!((scene.get_player_pos()[0] - lm4[0]).abs() < 2.0);
    assert!((scene.get_player_pos()[2] - lm4[2]).abs() < 2.0);
    scene.execute_cheat_action(CheatAction::TeleportDistrict(District::StarfishIsland));
    let si: [f32; 3] = District::StarfishIsland.spawn_point();
    assert!((scene.get_player_pos()[0] - si[0]).abs() < 2.0);
    scene.execute_cheat_action(CheatAction::TogglePhotoMode);
    assert!(scene.get_cheats().get_photo().get_active());
    let photo_eye: [f32; 3] = scene.get_cheats().get_photo().get_cam_pos();
    assert!((photo_eye[0] - si[0]).abs() < 25.0);
    assert!((photo_eye[2] - si[2]).abs() < 25.0);
    assert!(AchievementId::is_unlocked(
        scene.get_achievements_mask(),
        AchievementId::PhotoArtist
    ));
    scene.execute_cheat_action(CheatAction::SetTimeHour(6.5));
    assert_eq!(
        scene.get_cheats().get_last_activated_label(),
        "CHEAT: Time set to 06:30"
    );
    assert_eq!(scene.get_toast_text(), "CHEAT: Time set to 06:30");
    assert!(((scene.get_time_of_day() * 24.0) - 6.5).abs() < 1e-3);
    assert!(CheatAction::ToggleGodMode.is_toggle());
    assert!(CheatAction::CycleSlowMo.is_toggle());
    assert!(!CheatAction::FullHealArmor.is_toggle());
    assert!(!CheatAction::ResetAllCheats.is_toggle());
    assert!(!CheatAction::SetTimeHour(12.5).is_toggle());
}
