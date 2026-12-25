use super::*;

#[test]
fn city_generation_covers_all_ten_districts_causeway_skyscrapers_and_services() {
    let city: CityWorld = CityWorld::generate();
    assert!(!city.get_static_boxes().is_empty());
    assert!(city.get_buildings().len() >= 100);
    assert!(!city.get_props().is_empty());
    assert!(!city.get_colliders().is_empty());
    assert!(!city.get_road_lanes().is_empty());
    assert!(city.get_services().len() >= 8);
    assert!(city.get_stunt_ramps().len() >= 10);
    assert_eq!(ALL_DISTRICTS.len(), 10);
    for d in ALL_DISTRICTS {
        let sp: [f32; 3] = d.spawn_point();
        assert_eq!(city.district_at(sp[0], sp[2]), d);
    }
    assert!(!city.is_water(850.0, 0.0));
    assert!(city.ground_height_at(850.0, 0.0) > 1.5);
    assert!(city.is_water(900.0, 200.0));
    assert!(!city.is_water(1180.0, 0.0));
    assert!(!city.is_water(0.0, 0.0));
}

#[test]
fn asset_mesh_library_packs_all_27_blender_glbs_with_pbr_materials() {
    assert_eq!(ALL_BLENDER_GLBS.len(), 27);
    for &(label, glb_bytes) in &ALL_BLENDER_GLBS {
        let scene = MemoryGltfResolver::parse_glb_bytes(glb_bytes)
            .unwrap_or_else(|e| panic!("failed to parse Blender GLB {label}: {e:?}"));
        assert!(
            scene.get_generator().contains("Blender"),
            "{label} missing Blender glTF generator: {}",
            scene.get_generator()
        );
        assert!(
            !scene.get_meshes().is_empty(),
            "{label} has zero mesh primitives"
        );
        assert!(
            !scene.get_materials().is_empty(),
            "{label} has zero Principled BSDF materials"
        );
    }
    let city: CityWorld = CityWorld::generate();
    let lib: AssetMeshLibrary = AssetMeshLibrary::build(&city);
    assert_eq!(lib.get_prototypes().len(), 33);
    assert!(lib.prototype(MeshAssetId::SportBike).get_triangle_count() > 20);
    assert!(lib.prototype(MeshAssetId::HeavyTruck).get_triangle_count() > 20);
    assert!(
        lib.prototype(MeshAssetId::TrafficLight)
            .get_triangle_count()
            > 10
    );
    assert!(lib.prototype(MeshAssetId::FuelBarrel).get_triangle_count() > 10);
    assert!(lib.prototype(MeshAssetId::PickupCrate).get_triangle_count() > 10);
    assert!(lib.get_extra_materials().len() >= 35);
    assert!(lib.get_static_triangles() > 500);
    assert!(
        lib.prototype(MeshAssetId::LamboSupercar)
            .get_triangle_count()
            > 200
    );
    assert!(
        lib.prototype(MeshAssetId::MustangMuscle)
            .get_triangle_count()
            > 100
    );
    assert!(
        lib.prototype(MeshAssetId::PoliceCruiser)
            .get_triangle_count()
            > 100
    );
    assert!(lib.prototype(MeshAssetId::AlloyWheel).get_triangle_count() > 50);
    assert_eq!(lib.prototype(MeshAssetId::AlloyWheel).get_slices().len(), 3);
    assert!(lib.prototype(MeshAssetId::Helicopter).get_triangle_count() > 200);
    assert!(lib.prototype(MeshAssetId::CharMichael).get_triangle_count() > 200);
    assert!(
        lib.prototype(MeshAssetId::CharArmUpper)
            .get_triangle_count()
            > 50
    );
    assert!(lib.prototype(MeshAssetId::CharArmFore).get_triangle_count() > 50);
    assert!(
        lib.prototype(MeshAssetId::CharLegThigh)
            .get_triangle_count()
            > 50
    );
    assert!(lib.prototype(MeshAssetId::CharLegShin).get_triangle_count() > 50);
}

#[test]
fn vehicle_driving_wheels_reverse_obb_foot_collision_and_helicopter_work() {
    let city: CityWorld = CityWorld::generate();
    let mut fleet: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
    assert!(fleet.get_vehicles().len() >= 100);
    let lambo_idx: usize = fleet.spawn_vehicle(
        VehicleKind::Lambo,
        VehicleRole::PlayerSpawn,
        [-640.0, 0.25, 640.0],
        0.0,
    );
    let ([px, pz], pushed): ([f32; 2], bool) =
        fleet.resolve_foot_collision(-640.0, 640.0, 0.48, 0.25);
    assert!(pushed);
    assert!((px + 640.0).abs() > 1.0 || (pz - 640.0).abs() > 1.0);
    let drive: DriveInput = DriveInput::new(1.0, 0.35, false, true, 0.0);
    for _ in 0..40_usize {
        let _ = fleet.step_all(
            0.025,
            &city,
            Some(lambo_idx),
            drive,
            [-640.0, 0.25, 640.0],
            0,
        );
    }
    let lambo_speed: f32 = fleet.get_vehicles()[lambo_idx].get_speed();
    let lambo_spin: f32 = fleet.get_vehicles()[lambo_idx].get_wheel_spin();
    let lambo_steer: f32 = fleet.get_vehicles()[lambo_idx].get_wheel_steer();
    let lambo_yaw_right: f32 = fleet.get_vehicles()[lambo_idx].get_yaw();
    assert!(lambo_speed > 15.0);
    assert!(lambo_spin.abs() > 1.0);
    assert!(lambo_steer < -0.05);
    assert!(lambo_yaw_right < -0.1);
    assert!(fleet.get_vehicles()[lambo_idx].get_nitro() < 100.0);
    let brake_rev: DriveInput = DriveInput::new(-1.0, 0.0, false, false, 0.0);
    for _ in 0..120_usize {
        let _ = fleet.step_all(0.025, &city, Some(lambo_idx), brake_rev, [0.0, 0.0, 0.0], 0);
    }
    assert!(fleet.get_vehicles()[lambo_idx].get_reversing());
    assert!(fleet.get_vehicles()[lambo_idx].get_speed() > 1.0);
    let heli_idx: usize = fleet.spawn_vehicle(
        VehicleKind::Helicopter,
        VehicleRole::PlayerSpawn,
        [36.0, 0.65, 36.0],
        0.0,
    );
    let fly: DriveInput = DriveInput::new(0.6, 0.0, false, false, 1.0);
    for _ in 0..30_usize {
        let _ = fleet.step_all(0.03, &city, Some(heli_idx), fly, [36.0, 1.0, 36.0], 0);
    }
    assert!(fleet.get_vehicles()[heli_idx].get_pos()[1] > 4.0);
}

#[test]
fn combat_twelve_weapons_infinite_ammo_and_rpg_detonation() {
    let city: CityWorld = CityWorld::generate();
    let mut combat: CombatSystem = CombatSystem::new_loaded();
    assert_eq!(WEAPON_SLOT_COUNT, 12);
    combat.select_slot(11);
    assert_eq!(combat.active_weapon().get_kind(), WeaponKind::Rpg);
    assert_eq!(combat.active_weapon().get_reserve_ammo(), INFINITE_AMMO);
    let fired: Option<WeaponKind> = combat.try_fire([0.0, 2.0, 0.0], [0.0, -0.5, 0.86]);
    assert_eq!(fired, Some(WeaponKind::Rpg));
    let mut exploded: bool = false;
    for _ in 0..60_usize {
        let exps = combat.step_projectiles(0.02, &city);
        if !exps.is_empty() {
            exploded = true;
            break;
        }
    }
    assert!(exploded);
    assert!(combat.reload());
    assert_eq!(combat.active_weapon().get_reserve_ammo(), INFINITE_AMMO);
    combat.cycle_slot(1);
    assert_eq!(combat.active_weapon().get_kind(), WeaponKind::Fists);
}

#[test]
fn dense_crowd_npc_interaction_nine_missions_and_psychology_sociology() {
    let city: CityWorld = CityWorld::generate();
    let mut fleet: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
    let mut npcs: NpcSystem = NpcSystem::spawn_crowd(&city);
    assert!(npcs.get_peds().len() >= 120);
    let ped0_pos: [f32; 3] = npcs.get_peds()[0].get_pos();
    assert!(npcs.nearest_interactable(ped0_pos, false).is_some());
    assert!(npcs.interact_nearest(ped0_pos, false).is_some());
    npcs.add_crime_heat(250.0);
    assert!(npcs.get_wanted().get_stars() >= 3);
    let _: f32 = npcs.step(0.1, &city, &mut fleet, [0.0, 0.2, 0.0], true);
    assert!(fleet.active_police_count() >= 1);
    npcs.clear_wanted();
    assert_eq!(npcs.get_wanted().get_stars(), 0);
    let mut mm: MissionManager = MissionManager::default();
    let mut kinds: Vec<MissionKind> = Vec::new();
    for _ in 0..9_usize {
        kinds.push(mm.start_next_mission().get_kind());
    }
    assert_eq!(kinds.len(), 9);
    assert!(kinds.contains(&MissionKind::BankHeist));
    assert!(kinds.contains(&MissionKind::TaxiFare));
    assert!(kinds.contains(&MissionKind::Vigilante));
    let mut prof: PlayerProfile = PlayerProfile::create(Protagonist::Franklin);
    let m1: u32 = prof.register_combo_action(false);
    let m2: u32 = prof.register_combo_action(true);
    let m3: u32 = prof.register_combo_action(true);
    assert!(m1 >= 1 && m2 >= 2 && m3 >= 3);
    prof.adjust_reputation(70);
    assert_eq!(prof.reputation_title(), REP_TIER_LEGEND);
    assert!(prof.crime_heat_multiplier() < 1.0);
    prof.adjust_reputation(-150);
    assert_eq!(prof.reputation_title(), REP_TIER_KINGPIN);
    assert!(prof.crime_heat_multiplier() > 1.0);
}

#[test]
fn protagonists_weather_lobby_and_headless_app_run() {
    let mut profile: PlayerProfile = PlayerProfile::create(Protagonist::Michael);
    assert_eq!(profile.get_protagonist(), Protagonist::Michael);
    for p in ALL_PROTAGONISTS {
        profile.switch_protagonist(p);
        assert_eq!(profile.get_protagonist(), p);
        assert!(!p.name().is_empty());
        assert!(!p.ability_name().is_empty());
    }
    let day = compute_atmosphere(0.5, WeatherKind::Clear, 0.0);
    let night = compute_atmosphere(0.05, WeatherKind::Clear, 0.0);
    assert!(day.get_ambient_strength() > night.get_ambient_strength());
    let rain = compute_atmosphere(0.5, WeatherKind::Rain, 0.0);
    let storm = compute_atmosphere(0.5, WeatherKind::Thunderstorm, 0.9);
    assert!(rain.get_wetness() > 0.5);
    assert!(storm.get_wetness() >= rain.get_wetness());
    assert_eq!(ALL_WEATHERS.len(), 6);
    let mut scene: ViceScene = ViceScene::create(true);
    assert_eq!(scene.get_phase(), GamePhase::Lobby);
    scene.start_from_lobby();
    assert_eq!(scene.get_phase(), GamePhase::Playing);
    scene.execute_command("/car lambo");
    scene.execute_command("/money 5000");
    assert!(scene.get_cash() >= 30_000);
    let res = EuvGtaApp::run(true);
    assert!(res.is_ok());
}

#[test]
fn anti_clipping_rotated_buildings_obb_vehicles_and_grounded_props() {
    let city: CityWorld = CityWorld::generate();
    assert!(city.get_colliders().len() > city.get_buildings().len() + 20);
    let (hx, hz): (f32, f32) = VehicleKind::Lambo.half_extents();
    assert!((hx - 1.17).abs() < 0.01 && (hz - 2.56).abs() < 0.01);
    let rotated_opt = city
        .get_buildings()
        .iter()
        .find(|b| ((b.get_yaw() / core::f32::consts::FRAC_PI_2).round() as i32).abs() % 2 == 1);
    assert!(rotated_opt.is_some());
    if let Some(rotated_bldg) = rotated_opt {
        let bp: [f32; 3] = rotated_bldg.get_pos();
        let bs: [f32; 3] = rotated_bldg.get_scale();
        let test_x: f32 = bp[0] + bs[2] * 0.5 - 0.25;
        let ([rx, _], hit): ([f32; 2], bool) =
            city.resolve_obb_collision(test_x, bp[2], 0.0, (hx, hz), bp[1] + 0.5);
        assert!(hit && rx >= bp[0] + bs[2] * 0.5 + hx - 0.05);
    }
    let ([_, gz], g_hit): ([f32; 2], bool) =
        city.resolve_obb_collision(820.0, 12.6, 0.0, (hx, hz), 1.5);
    assert!(g_hit && gz < 12.6);
}

#[test]
fn character_skeleton_rig_glb_skinning_fk_and_gpu_buffers() {
    let character_glbs: [(&str, MeshAssetId); 5] = [
        ("character_michael.glb", MeshAssetId::CharMichael),
        ("character_franklin.glb", MeshAssetId::CharFranklin),
        ("character_trevor.glb", MeshAssetId::CharTrevor),
        ("character_police.glb", MeshAssetId::CharPolice),
        ("character_civilian.glb", MeshAssetId::CharCivilian),
    ];
    for &(label, _) in &character_glbs {
        let maybe_asset = ALL_BLENDER_GLBS.iter().find(|&&(name, _)| name == label);
        assert!(maybe_asset.is_some(), "missing character GLB {label}");
        let Some(asset) = maybe_asset else {
            continue;
        };
        let parsed_scene = MemoryGltfResolver::parse_glb_bytes(asset.1);
        assert!(
            parsed_scene.is_ok(),
            "failed to parse {label}: {parsed_scene:?}"
        );
        let Ok(scene) = parsed_scene else {
            continue;
        };
        assert!(
            !scene.get_skins().is_empty(),
            "{label} must export a real glTF skin / armature"
        );
        let skin = &scene.get_skins()[0];
        assert!(
            skin.get_joints().len() >= HUMANOID_BONE_COUNT,
            "{label} must have at least {HUMANOID_BONE_COUNT} joints, got {}",
            skin.get_joints().len()
        );
        assert_eq!(
            skin.get_inverse_bind_matrices().len(),
            skin.get_joints().len(),
            "{label} inverse bind matrices must match joint count"
        );
        let mut min_y: f32 = f32::MAX;
        let mut max_y: f32 = f32::MIN;
        for mesh in scene.get_meshes() {
            assert_eq!(
                mesh.get_skin_influences().len(),
                mesh.get_vertices().len(),
                "{label} mesh primitive must carry per-vertex JOINTS_0/WEIGHTS_0 skin influences"
            );
            for vert in mesh.get_vertices() {
                let y: f32 = vert.get_position().get_y();
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
            for inf in mesh.get_skin_influences() {
                let w: [f32; 4] = inf.get_weights_0();
                let wsum: f32 = w[0] + w[1] + w[2] + w[3];
                assert!(
                    (wsum - 1.0).abs() < 0.05,
                    "{label} vertex skin weights must be normalized, got {wsum}"
                );
            }
        }
        assert!(
            min_y <= 0.05 && max_y >= 1.65,
            "{label} must be a unified full-body character (min_y={min_y}, max_y={max_y})"
        );
    }

    let city: CityWorld = CityWorld::generate();
    let lib: AssetMeshLibrary = AssetMeshLibrary::build(&city);
    let gpu_buf = lib.get_gpu_buffer();
    assert_eq!(
        gpu_buf.get_skin_vertices().len(),
        gpu_buf.get_vertices().len(),
        "GPU mesh buffer skin_vertices must align 1:1 with vertices"
    );

    for &(_, asset_id) in &character_glbs {
        let proto: &MeshPrototype = lib.prototype(asset_id);
        let maybe_rig: Option<&CharacterSkeletonRig> = proto.try_get_skeleton();
        assert!(
            maybe_rig.is_some(),
            "{asset_id:?} prototype missing CharacterSkeletonRig"
        );
        let Some(rig) = maybe_rig else {
            continue;
        };
        assert!(rig.is_complete_humanoid());
        assert_eq!(rig.joint_count(), HUMANOID_BONE_COUNT);

        let rest: EvaluatedSkeletonPose = rig.evaluate_rest_pose();
        assert_eq!(rest.get_skin_matrices().len(), HUMANOID_BONE_COUNT);
        for (j, mat) in rest.get_skin_matrices().iter().enumerate() {
            for col in 0..4_usize {
                for row in 0..4_usize {
                    let expected: f32 = if col == row { 1.0 } else { 0.0 };
                    let actual: f32 = mat[col * 4 + row];
                    assert!(
                        (actual - expected).abs() < 1e-2,
                        "{asset_id:?} joint {j} rest skin matrix[{col},{row}]={actual}, expected {expected}"
                    );
                }
            }
        }

        let walk_pose: EvaluatedSkeletonPose =
            rig.evaluate_pose(&CharacterPoseParams::new(1.1, 4.5, false, false, 0.0));
        let maybe_thigh_l: Option<usize> = rig.bone_index(HumanoidBone::ThighL);
        let maybe_shin_l: Option<usize> = rig.bone_index(HumanoidBone::ShinL);
        let maybe_thigh_r: Option<usize> = rig.bone_index(HumanoidBone::ThighR);
        let maybe_arm_l: Option<usize> = rig.bone_index(HumanoidBone::UpperArmL);
        assert!(maybe_thigh_l.is_some());
        assert!(maybe_shin_l.is_some());
        assert!(maybe_thigh_r.is_some());
        assert!(maybe_arm_l.is_some());
        let (Some(thigh_l), Some(shin_l), Some(thigh_r), Some(arm_l)) =
            (maybe_thigh_l, maybe_shin_l, maybe_thigh_r, maybe_arm_l)
        else {
            continue;
        };
        assert_ne!(
            walk_pose.get_skin_matrices()[thigh_l],
            rest.get_skin_matrices()[thigh_l],
            "ThighL must deform during walk cycle"
        );
        assert_ne!(
            walk_pose.get_skin_matrices()[shin_l],
            walk_pose.get_skin_matrices()[thigh_l],
            "ShinL must apply child knee rotation on top of ThighL"
        );
        assert_ne!(
            walk_pose.get_skin_matrices()[thigh_l],
            walk_pose.get_skin_matrices()[thigh_r],
            "Left and right thighs must swing out of phase"
        );
        assert_ne!(
            walk_pose.get_skin_matrices()[arm_l],
            rest.get_skin_matrices()[arm_l],
            "UpperArmL must counter-swing during walk cycle"
        );
        let right_hand: Option<[f32; 16]> = rig.joint_world_matrix(
            &walk_pose,
            HumanoidBone::HandR,
            [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        );
        assert!(right_hand.is_some());
    }
}
