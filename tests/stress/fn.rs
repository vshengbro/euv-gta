use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stress_city_chunk_culling_and_collision_budget() {
    let city: CityWorld = CityWorld::generate();
    let start: Instant = Instant::now();
    let mut hits: usize = 0;
    let mut chunk_cells: usize = 0;
    for i in 0..10_000_usize {
        let fx: f32 = ((i as f32 * 37.3) % 2400.0) - 1200.0;
        let fz: f32 = ((i as f32 * 53.7) % 2400.0) - 1200.0;
        let (x0, x1, z0, z1): (usize, usize, usize, usize) =
            city.query_chunks_in_radius(fx, fz, 320.0);
        chunk_cells += (x1 - x0 + 1) * (z1 - z0 + 1);
        let (_, collided): ([f32; 2], bool) =
            city.resolve_obb_collision(fx, fz, 0.35, (1.17, 2.56), 0.25);
        if collided {
            hits += 1;
        }
        if i.is_multiple_of(4) {
            let ray: Option<f32> = city.raycast_building([fx, 1.8, fz], [0.707, 0.0, 0.707], 140.0);
            if ray.is_some() {
                hits += 1;
            }
        }
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(chunk_cells > 10_000);
    assert!(hits > 0);
    let budget_ms: u128 = if cfg!(debug_assertions) { 4_000 } else { 300 };
    assert!(
        elapsed_ms <= budget_ms,
        "city query stress exceeded budget: {elapsed_ms}ms > {budget_ms}ms"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stress_simulation_frame_budget_600_ticks() {
    let mut scene: ViceScene = ViceScene::create_with_storage(true, SaveStorage::in_memory());
    scene.start_from_lobby();
    scene.execute_cheat_action(CheatAction::SetWantedStars(5));
    scene.execute_cheat_action(CheatAction::SetWeather(WeatherKind::Rain));
    let input: InputState = InputState::default();
    let start: Instant = Instant::now();
    for _ in 0..600_usize {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    assert!(scene.get_anim_time() > 5.0);
    assert!(scene.get_vehicles().get_vehicles().len() >= 100);
    let budget_ms: u128 = if cfg!(debug_assertions) {
        15_000
    } else {
        2_500
    };
    assert!(
        elapsed_ms <= budget_ms,
        "600-tick simulation exceeded frame budget: {elapsed_ms}ms > {budget_ms}ms"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stress_instanced_render_batch_compression() {
    let city: CityWorld = CityWorld::generate();
    let lib: AssetMeshLibrary = AssetMeshLibrary::build(&city);
    let mut buckets: HashMap<InstanceBatchKey, usize> = HashMap::new();
    let mut total_instances: usize = 0;
    for b in city.get_buildings() {
        let proto: &MeshPrototype = lib.prototype(b.get_mesh());
        for slice in proto.get_slices() {
            let key: InstanceBatchKey = InstanceBatchKey::new(
                slice.get_base_vertex(),
                slice.get_index_start(),
                slice.get_index_count(),
                slice.get_material_index(),
                PBR_PSO_VARIANT_OPAQUE,
                0,
                false,
            );
            let entry: &mut usize = buckets.entry(key).or_insert(0);
            *entry += 1;
            total_instances += 1;
        }
    }
    for pr in city.get_props() {
        let proto: &MeshPrototype = lib.prototype(pr.get_mesh());
        for slice in proto.get_slices() {
            let key: InstanceBatchKey = InstanceBatchKey::new(
                slice.get_base_vertex(),
                slice.get_index_start(),
                slice.get_index_count(),
                slice.get_material_index(),
                PBR_PSO_VARIANT_OPAQUE,
                0,
                false,
            );
            let entry: &mut usize = buckets.entry(key).or_insert(0);
            *entry += 1;
            total_instances += 1;
        }
    }
    assert!(total_instances >= 500);
    assert!(buckets.len() < 120);
    assert!(total_instances / buckets.len().max(1) >= 8);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stress_save_persistence_roundtrip_budget() {
    let mut storage: SaveStorage = SaveStorage::in_memory();
    let mut slot: SaveSlotData = SaveSlotData::default();
    slot.set_cash(250_000);
    slot.set_garage_vehicles(vec![
        VehicleKind::Lambo,
        VehicleKind::Mustang,
        VehicleKind::Bike,
        VehicleKind::Truck,
    ]);
    let settings: GameSettings = GameSettings::default();
    let start: Instant = Instant::now();
    for i in 0..200_u32 {
        slot.set_timestamp_secs(1_700_000_000 + u64::from(i));
        slot.set_cash(10_000 + i * 100);
        assert_eq!(storage.save_slot(1, &slot), Ok(()));
        let loaded: Result<SaveSlotData, SaveLoadError> = storage.load_slot(1);
        assert!(loaded.is_ok());
        assert_eq!(storage.save_settings(&settings), Ok(()));
        let st_back: GameSettings = storage.load_settings();
        assert_eq!(st_back, settings);
    }
    let elapsed_ms: u128 = start.elapsed().as_millis();
    let budget_ms: u128 = if cfg!(debug_assertions) { 2_500 } else { 400 };
    assert!(
        elapsed_ms <= budget_ms,
        "200 save/load cycles exceeded budget: {elapsed_ms}ms > {budget_ms}ms"
    );
}
