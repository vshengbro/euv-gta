use super::*;

#[test]
fn city_landmarks_overpass_lighthouse_pickups_barrels_and_traffic_signals() {
    let city: CityWorld = CityWorld::generate();
    assert_eq!(ALL_LANDMARKS.len(), 12);
    for lm in &ALL_LANDMARKS {
        assert!(!lm.get_name().is_empty());
        let p: [f32; 3] = lm.get_pos();
        assert!(p[0].abs() <= CITY_HALF_EXTENT);
        assert!(p[2].abs() <= CITY_HALF_EXTENT);
    }
    let overpass_deck_h: f32 = city.ground_height_at(120.0, OVERPASS_Z);
    assert!(overpass_deck_h >= OVERPASS_DECK_Y - 0.1);
    let overpass_ramp_h: f32 = city.ground_height_at(OVERPASS_X_MIN - 30.0, OVERPASS_Z);
    assert!(overpass_ramp_h > 2.0 && overpass_ramp_h < OVERPASS_DECK_Y);
    assert!(!city.is_water(940.0, 240.0));
    assert!(city.get_initial_pickups().len() >= 20);
    assert!(!city.get_traffic_signals().is_empty());
    let fuel_barrel_count: usize = city
        .get_initial_street_props()
        .iter()
        .filter(|sp: &&StreetProp| sp.get_kind() == StreetPropKind::FuelBarrel)
        .count();
    assert!(fuel_barrel_count >= 12);
    assert!(CityWorld::is_green_for_axis(2.0, false));
    assert!(!CityWorld::is_green_for_axis(2.0, true));
    assert!(!CityWorld::is_green_for_axis(10.0, false));
    assert!(CityWorld::is_green_for_axis(10.0, true));
    assert!(!CityWorld::is_green_for_axis(7.5, false));
    assert!(!CityWorld::is_green_for_axis(7.5, true));
}

#[test]
fn city_spatial_chunk_partitioning_and_gps_route_planning() {
    let city: CityWorld = CityWorld::generate();
    assert_eq!(city.get_chunks().len(), CITY_CHUNK_DIM * CITY_CHUNK_DIM);
    let mut total_bldg_refs: usize = 0;
    let mut total_prop_refs: usize = 0;
    for cz in 0..CITY_CHUNK_DIM {
        for cx in 0..CITY_CHUNK_DIM {
            let chunk_opt: Option<&CityChunk> = city.chunk_at(cx, cz);
            assert!(chunk_opt.is_some());
            if let Some(chunk) = chunk_opt {
                total_bldg_refs += chunk.get_building_indices().len();
                total_prop_refs += chunk.get_prop_indices().len();
            }
        }
    }
    assert_eq!(total_bldg_refs, city.get_buildings().len());
    assert_eq!(total_prop_refs, city.get_props().len());
    let (x0, x1, z0, z1): (usize, usize, usize, usize) =
        city.query_chunks_in_radius(0.0, 0.0, 260.0);
    assert!(x1 >= x0 && z1 >= z0);
    assert!(x1 < CITY_CHUNK_DIM && z1 < CITY_CHUNK_DIM);
    let local_route: Vec<[f32; 2]> = city.compute_gps_route([0.0, 22.0], [384.0, 480.0]);
    assert!(local_route.len() >= 3);
    assert_eq!(local_route[0], [0.0, 22.0]);
    assert_eq!(local_route[local_route.len() - 1], [384.0, 480.0]);
    let island_route: Vec<[f32; 2]> = city.compute_gps_route([0.0, 22.0], [1180.0, 0.0]);
    assert!(island_route.len() >= 4);
    let crosses_causeway: bool = island_route
        .iter()
        .any(|pt: &[f32; 2]| pt[0] > 760.0 && pt[0] < 1050.0 && pt[1].abs() < 30.0);
    assert!(crosses_causeway);
}

#[test]
fn vehicles_bike_truck_wheels_low_gravity_and_indestructible_step_config() {
    let city: CityWorld = CityWorld::generate();
    assert_eq!(VehicleKind::Bike.wheel_count(), 2);
    assert!(VehicleKind::Bike.is_motorcycle());
    assert!(!VehicleKind::Bike.is_six_wheeler());
    assert_eq!(VehicleKind::Bike.prototype(), MeshAssetId::SportBike);
    assert_eq!(VehicleKind::Truck.wheel_count(), 6);
    assert!(VehicleKind::Truck.is_six_wheeler());
    assert!(!VehicleKind::Truck.is_motorcycle());
    assert_eq!(VehicleKind::Truck.extra_wheel_hubs().len(), 2);
    assert_eq!(VehicleKind::Truck.prototype(), MeshAssetId::HeavyTruck);
    assert!(VehicleKind::Truck.max_health() > VehicleKind::Lambo.max_health());
    let mut fleet: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
    let bike_idx: usize = fleet.spawn_vehicle(
        VehicleKind::Bike,
        VehicleRole::PlayerSpawn,
        [-480.0, 0.25, 480.0],
        0.0,
    );
    let drive_turn: DriveInput = DriveInput::new(1.0, 0.6, false, true, 0.0);
    let low_g_cfg: VehicleStepConfig = VehicleStepConfig::new(2.0, 0.38, true, Some(bike_idx), 0);
    for _ in 0..35_usize {
        let _ev: VehicleStepEvents =
            fleet.step_all_with_config(0.025, &city, low_g_cfg, drive_turn, [-480.0, 0.25, 480.0]);
    }
    let bike: &Vehicle = &fleet.get_vehicles()[bike_idx];
    assert!(bike.get_speed() > 14.0);
    assert!(bike.get_roll().abs() > 0.05);
    assert!((bike.get_health() - VehicleKind::Bike.max_health()).abs() < 0.01);
    let truck_idx: usize = fleet.spawn_vehicle(
        VehicleKind::Truck,
        VehicleRole::PlayerSpawn,
        [-460.0, 0.25, 480.0],
        0.0,
    );
    let drive_straight: DriveInput = DriveInput::new(1.0, 0.0, false, false, 0.0);
    let truck_cfg: VehicleStepConfig = VehicleStepConfig::new(2.0, 1.0, true, Some(truck_idx), 0);
    for _ in 0..30_usize {
        let _ev: VehicleStepEvents = fleet.step_all_with_config(
            0.025,
            &city,
            truck_cfg,
            drive_straight,
            [-460.0, 0.25, 480.0],
        );
    }
    assert!(fleet.get_vehicles()[truck_idx].get_speed() > 8.0);
    assert!(
        (fleet.get_vehicles()[truck_idx].get_health() - VehicleKind::Truck.max_health()).abs()
            < 0.01
    );
}

#[test]
fn wanted_five_star_roadblocks_swat_helicopters_never_wanted_and_ten_missions() {
    let city: CityWorld = CityWorld::generate();
    let mut fleet: VehicleSystem = VehicleSystem::spawn_initial_fleet(&city);
    let mut npcs: NpcSystem = NpcSystem::spawn_crowd(&city);
    let rb_spawned: usize = fleet.spawn_police_roadblock(&city, [0.0, 0.25, 22.0], 0.0);
    assert_eq!(rb_spawned, 2);
    npcs.add_crime_heat(550.0);
    assert_eq!(npcs.get_wanted().get_stars(), 5);
    for _ in 0..120_usize {
        let _dmg: f32 = npcs.step_with_options(
            0.1,
            &city,
            &mut fleet,
            [0.0, 0.25, 22.0],
            (true, false, 0.0),
        );
    }
    assert!(fleet.active_police_count() >= 3);
    assert!(fleet.active_police_heli_count() >= 1);
    assert!(npcs.alive_swat_count() >= 1);
    let _dmg2: f32 =
        npcs.step_with_options(0.1, &city, &mut fleet, [0.0, 0.25, 22.0], (true, true, 0.0));
    assert_eq!(npcs.get_wanted().get_stars(), 0);
    let mut mm: MissionManager = MissionManager::default();
    let mut kinds: Vec<MissionKind> = Vec::new();
    for _ in 0..MISSION_TEMPLATE_COUNT {
        kinds.push(mm.start_next_mission().get_kind());
    }
    assert_eq!(kinds.len(), 10);
    assert!(kinds.contains(&MissionKind::Rampage));
    assert!(kinds.contains(&MissionKind::BankHeist));
    let before_raiders: usize = npcs.alive_raider_count();
    npcs.spawn_rampage_raiders(&city, [384.0, 0.25, 0.0], 8);
    assert_eq!(npcs.alive_raider_count(), before_raiders + 8);
    assert_eq!(
        MissionManager::parse_command("/car bike"),
        SlashCommand::SpawnCar(VehicleKind::Bike)
    );
    assert_eq!(
        MissionManager::parse_command("/car truck"),
        SlashCommand::SpawnCar(VehicleKind::Truck)
    );
    assert_eq!(
        MissionManager::parse_command("/god"),
        SlashCommand::ToggleGod
    );
    assert_eq!(
        MissionManager::parse_command("/photo"),
        SlashCommand::TogglePhoto
    );
    assert_eq!(
        MissionManager::parse_command("/save"),
        SlashCommand::SaveGame
    );
    assert_eq!(
        MissionManager::parse_command("/load"),
        SlashCommand::LoadGame
    );
    assert_eq!(
        MissionManager::parse_command("/cheat"),
        SlashCommand::OpenTrainer
    );
    let tp_beach: SlashCommand = MissionManager::parse_command("/tp beach");
    assert_eq!(
        tp_beach,
        SlashCommand::Teleport(
            District::ViceBeach.spawn_point()[0],
            District::ViceBeach.spawn_point()[2]
        )
    );
}

#[test]
fn atmosphere_sun_phase_alignment_and_weather_wetness_contract() {
    let noon: AtmosphereParams = compute_atmosphere(0.5, WeatherKind::Clear, 0.0);
    let midnight: AtmosphereParams = compute_atmosphere(0.0, WeatherKind::Clear, 0.0);
    let sunset: AtmosphereParams = compute_atmosphere(0.75, WeatherKind::Clear, 0.0);
    assert!(noon.get_sun_dir()[1] > 0.65);
    assert!(midnight.get_sun_dir()[1] > 0.5);
    assert!(noon.get_sun_color()[0] > 2.5);
    assert!(midnight.get_sun_color()[2] > midnight.get_sun_color()[0]);
    assert!(midnight.get_sun_color()[0] < noon.get_sun_color()[0] * 0.25);
    assert!(noon.get_ambient_strength() > sunset.get_ambient_strength() * 0.5);
    assert!(noon.get_ambient_strength() > midnight.get_ambient_strength());
    assert!(noon.get_shader_tod() >= 0.0 && noon.get_shader_tod() <= 1.0);
    assert!((noon.get_shader_tod() - 0.25).abs() < 0.01);
    assert!((midnight.get_shader_tod() - 0.75).abs() < 0.01);
    let fog: AtmosphereParams = compute_atmosphere(0.5, WeatherKind::Fog, 0.0);
    let clear: AtmosphereParams = compute_atmosphere(0.5, WeatherKind::Clear, 0.0);
    assert!(fog.get_fog_density() > clear.get_fog_density());
}

#[test]
fn manhattan_art_direction_atmosphere_materials_and_branding_contract() {
    assert!((0.40..=0.64).contains(&INITIAL_TIME_OF_DAY));
    let afternoon: AtmosphereParams =
        compute_atmosphere(INITIAL_TIME_OF_DAY, WeatherKind::Clear, 0.0);
    assert!(afternoon.get_sky_zenith()[2] > afternoon.get_sky_zenith()[0]);
    assert!(afternoon.get_sky_horizon()[2] >= afternoon.get_sky_horizon()[0]);
    let golden: AtmosphereParams = compute_atmosphere(0.75, WeatherKind::Clear, 0.0);
    assert!(golden.get_sky_zenith()[2] > golden.get_sky_zenith()[0]);
    assert!(golden.get_sky_horizon()[0] > golden.get_sky_horizon()[2]);
    assert!(golden.get_sun_color()[0] > 1.8);
    let night: AtmosphereParams = compute_atmosphere(0.0, WeatherKind::Clear, 0.0);
    assert!(night.get_sky_horizon()[2] > night.get_sky_horizon()[0]);
    assert!(!MaterialId::NeonCyan.is_emissive());
    assert!(MaterialId::BrickWarehouse.is_emissive());
    assert!(MaterialId::MarblePlaza.is_emissive());
    assert!(!LOBBY_TITLE.to_ascii_uppercase().contains("VICE"));
    assert!(!DISTRICT_NEON_STRIP.to_ascii_uppercase().contains("NEON"));
    assert!(!DISTRICT_VICE_BEACH.to_ascii_uppercase().contains("VICE"));
    assert!(!DISTRICT_PALM_HILLS.to_ascii_uppercase().contains("PALM"));
}
