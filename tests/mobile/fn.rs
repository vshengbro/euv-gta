use super::*;

fn rects_overlap(a: Rect, b: Rect) -> bool {
    if a.get_width() <= 0.0
        || a.get_height() <= 0.0
        || b.get_width() <= 0.0
        || b.get_height() <= 0.0
    {
        return false;
    }
    let ax2: f32 = a.get_x() + a.get_width();
    let ay2: f32 = a.get_y() + a.get_height();
    let bx2: f32 = b.get_x() + b.get_width();
    let by2: f32 = b.get_y() + b.get_height();
    a.get_x() < bx2 && ax2 > b.get_x() && a.get_y() < by2 && ay2 > b.get_y()
}

fn rect_inside_bounds(r: Rect, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    r.get_x() >= bx - 0.5
        && r.get_y() >= by - 0.5
        && r.get_x() + r.get_width() <= bx + bw + 0.5
        && r.get_y() + r.get_height() <= by + bh + 0.5
}

#[test]
fn mobile_narrow_portrait_and_short_landscape_render_without_panic() {
    let viewports: [(u32, u32); 5] = [(320, 568), (360, 780), (390, 844), (844, 390), (1440, 900)];
    for (vw, vh) in viewports {
        for mode_idx in 0..4_u8 {
            let mut config: AppConfig = EuvGtaApp::build_config(true);
            config.get_mut_window().set_size(vw, vh);
            config.get_mut_window().set_min_window_size(64, 64);
            let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
                PlatformKind::Web,
                2.0,
                SafeAreaInsets::default(),
            ));
            let mut app: App =
                App::with_platform(config, backend).unwrap_or_else(|err: PlatformError| {
                    panic!("app init failed at {vw}x{vh}: {err:?}")
                });
            let mut scene: ViceScene =
                ViceScene::create_with_storage(true, SaveStorage::in_memory());
            scene.bind_safe_area_signal(app.safe_area_signal());
            if mode_idx == 1 {
                scene.start_from_lobby();
                scene.execute_command("/car lambo");
                scene.set_active_vehicle(Some(0));
            } else if mode_idx == 2 {
                scene.start_from_lobby();
                scene.set_phase(GamePhase::Paused);
            } else if mode_idx == 3 {
                scene.start_from_lobby();
                scene.set_active_modal(MenuModal::Settings);
            }
            let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
            app.attach_game_host(host.clone());
            let viewport_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Paint::Background(Color::rgb(12, 10, 22))
            };
            app.mount(move || host.mount_viewport(viewport_style));
            let res: Result<FrameStats, PlatformError> = app.run_frames(Some(2));
            assert!(
                res.is_ok(),
                "frame failed at {vw}x{vh} mode {mode_idx}: {res:?}"
            );
        }
    }
}

#[test]
fn mobile_lobby_layout_fits_viewport_without_clipping_or_footer_collision() {
    let cases: [(f32, f32, bool); 6] = [
        (320.0, 568.0, true),
        (360.0, 780.0, true),
        (390.0, 844.0, true),
        (844.0, 390.0, true),
        (932.0, 430.0, true),
        (1440.0, 900.0, false),
    ];
    for (vw, vh, touch) in cases {
        for has_continue in [false, true] {
            let layout: LobbyLayout =
                GtaHudRenderer::lobby_layout(vw, vh, 0.0, 0.0, has_continue, touch);
            let card: Rect = layout.get_card_rect();
            let footer: Rect = layout.get_footer_rect();
            assert!(
                rect_inside_bounds(card, 0.0, 0.0, vw, vh),
                "lobby card out of bounds at {vw}x{vh}: {card:?}"
            );
            assert!(
                rect_inside_bounds(footer, 0.0, 0.0, vw, vh),
                "lobby footer out of bounds at {vw}x{vh}: {footer:?}"
            );
            assert!(
                !rects_overlap(card, footer),
                "lobby card collides with footer at {vw}x{vh}: card={card:?}, footer={footer:?}"
            );
            let mut items: Vec<Rect> = vec![
                layout.get_play_rect(),
                layout.get_protagonist_rect(),
                layout.get_district_rect(),
                layout.get_weather_rect(),
                layout.get_sub_rects()[0],
                layout.get_sub_rects()[1],
                layout.get_sub_rects()[2],
            ];
            if let Some(cont) = layout.get_continue_rect() {
                items.push(cont);
            }
            for (i, item) in items.iter().enumerate() {
                assert!(
                    rect_inside_bounds(
                        *item,
                        card.get_x(),
                        card.get_y(),
                        card.get_width(),
                        card.get_height()
                    ),
                    "lobby item {i} overflows card at {vw}x{vh}: item={item:?}, card={card:?}"
                );
                for (j, other) in items.iter().enumerate().skip(i + 1) {
                    assert!(
                        !rects_overlap(*item, *other),
                        "lobby items {i} and {j} overlap at {vw}x{vh}: {item:?} vs {other:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn mobile_gameplay_hud_layout_has_zero_overlap_and_visible_joystick() {
    let cases: [(f32, f32, bool); 5] = [
        (320.0, 568.0, true),
        (360.0, 780.0, true),
        (390.0, 844.0, true),
        (844.0, 390.0, true),
        (1440.0, 900.0, false),
    ];
    for (vw, vh, touch) in cases {
        let layout: GameplayHudLayout =
            GtaHudRenderer::gameplay_hud_layout(vw, vh, 0.0, 0.0, touch, false);
        if touch {
            assert!(layout.get_joystick_radius() >= 36.0);
            assert!(rect_inside_bounds(
                layout.get_joystick_bounds(),
                0.0,
                0.0,
                vw,
                vh
            ));
        }
        let rects: [(&str, Rect); 11] = [
            ("pause", layout.get_pause_rect()),
            ("fps", layout.get_fps_rect()),
            ("status", layout.get_status_rect()),
            ("toast", layout.get_toast_bounds()),
            ("minimap", layout.get_minimap_rect()),
            ("vitals", layout.get_vitals_rect()),
            ("joystick", layout.get_joystick_bounds()),
            ("fire", layout.get_btn_fire_rect()),
            ("car", layout.get_btn_car_rect()),
            ("jump", layout.get_btn_jump_rect()),
            ("speedo", layout.get_speedo_rect()),
        ];
        for (i, (name_a, ra)) in rects.iter().enumerate() {
            if ra.get_width() > 0.0 && ra.get_height() > 0.0 {
                assert!(
                    rect_inside_bounds(*ra, 0.0, 0.0, vw, vh),
                    "HUD {name_a} out of viewport at {vw}x{vh}: {ra:?}"
                );
            }
            for (name_b, rb) in rects.iter().skip(i + 1) {
                assert!(
                    !rects_overlap(*ra, *rb),
                    "HUD {name_a} overlaps {name_b} at {vw}x{vh}: {ra:?} vs {rb:?}"
                );
            }
        }
        assert!(rect_inside_bounds(
            layout.get_mission_bounds(),
            0.0,
            0.0,
            vw,
            vh
        ));
        assert!(!rects_overlap(
            layout.get_mission_bounds(),
            layout.get_status_rect()
        ));
        assert!(!rects_overlap(
            layout.get_mission_bounds(),
            layout.get_pause_rect()
        ));
        assert!(!rects_overlap(
            layout.get_mission_bounds(),
            layout.get_fps_rect()
        ));
    }
}

#[test]
fn mobile_portrait_fov_hor_plus_preserves_horizontal_framing() {
    let pc_fov_y: f32 = GpuCityRenderer::effective_fov_deg(75.0, 1440.0 / 900.0);
    assert!((pc_fov_y - 75.0).abs() < 0.01);
    let land_fov_y: f32 = GpuCityRenderer::effective_fov_deg(75.0, 844.0 / 390.0);
    assert!((land_fov_y - 75.0).abs() < 0.01);
    let port_aspect: f32 = 390.0 / 844.0;
    let port_fov_y: f32 = GpuCityRenderer::effective_fov_deg(75.0, port_aspect);
    assert!(port_fov_y > 100.0 && port_fov_y <= 112.0);
    let port_fov_x_deg: f32 =
        (2.0 * (port_aspect * (port_fov_y.to_radians() * 0.5).tan()).atan()).to_degrees();
    assert!(
        port_fov_x_deg >= 65.0,
        "portrait horizontal FOV too narrow: {port_fov_x_deg} deg"
    );
    let tablet_aspect: f32 = 768.0 / 1024.0;
    let tablet_fov_y: f32 = GpuCityRenderer::effective_fov_deg(75.0, tablet_aspect);
    let tablet_fov_x_deg: f32 =
        (2.0 * (tablet_aspect * (tablet_fov_y.to_radians() * 0.5).tan()).atan()).to_degrees();
    assert!((tablet_fov_x_deg - 75.0).abs() < 0.5);
}

#[test]
fn mobile_safe_area_and_pointer_lock_guard_behave_cleanly() {
    let scene: ViceScene = ViceScene::create_with_storage(true, SaveStorage::in_memory());
    assert!((scene.effective_safe_top(390.0, 844.0)).abs() < 0.01);
    assert!((scene.effective_safe_bottom(390.0, 844.0)).abs() < 0.01);
    assert!((scene.effective_safe_top(844.0, 390.0)).abs() < 0.01);
    assert!((scene.effective_safe_bottom(844.0, 390.0)).abs() < 0.01);
    assert!(!ViceScene::should_lock_pointer_for_viewport(390.0));
    assert!(!ViceScene::should_lock_pointer_for_viewport(844.0));
    assert!(ViceScene::should_lock_pointer_for_viewport(1440.0));
}

#[test]
fn mobile_staggered_mip_uploads_replay_safely_then_free_memory() {
    let city: CityWorld = CityWorld::generate();
    let mut renderer: GpuCityRenderer = GpuCityRenderer::create(&city, true);
    let mut synthetic: Vec<GpuTextureMipUpload> = Vec::with_capacity(130);
    for idx in 0..130_u32 {
        let mut up: GpuTextureMipUpload = GpuTextureMipUpload::default();
        up.set_texture_slot(idx);
        up.set_width(1);
        up.set_height(1);
        up.set_rgba8(vec![255, 255, 255, 255]);
        synthetic.push(up);
    }
    renderer.set_pending_mip_uploads(synthetic);
    let mut pass0_total: usize = 0;
    let mut pass1_total: usize = 0;
    for frame in 0..50_u32 {
        let batch: Vec<GpuTextureMipUpload> = renderer.step_staggered_mip_uploads();
        if frame < WASM_MIP_REPLAY_START_FRAME {
            pass0_total += batch.len();
        } else {
            pass1_total += batch.len();
        }
        assert!(batch.len() <= WASM_MIP_UPLOADS_PER_FRAME);
    }
    assert_eq!(pass0_total, 130);
    assert_eq!(pass1_total, 130);
    assert!(renderer.get_pending_mip_uploads().is_empty());
    assert!(renderer.step_staggered_mip_uploads().is_empty());
}

#[test]
fn mobile_asset_mesh_library_uses_zero_base_vertex_for_webgl2_parity() {
    let city: CityWorld = CityWorld::generate();
    let lib: AssetMeshLibrary = AssetMeshLibrary::build(&city);
    let vert_len: u32 = lib.get_gpu_buffer().get_vertices().len() as u32;
    let indices: &[u32] = lib.get_gpu_buffer().get_indices().as_slice();
    for proto in lib.get_prototypes() {
        for slice in proto.get_slices() {
            assert_eq!(slice.get_base_vertex(), 0);
            let start: usize = slice.get_index_start() as usize;
            let end: usize = start + slice.get_index_count() as usize;
            assert!(end <= indices.len());
            for &idx in &indices[start..end] {
                assert!(idx < vert_len);
            }
        }
    }
    for slice in lib.get_static_slices() {
        assert_eq!(slice.get_base_vertex(), 0);
        let start: usize = slice.get_index_start() as usize;
        let end: usize = start + slice.get_index_count() as usize;
        assert!(end <= indices.len());
        for &idx in &indices[start..end] {
            assert!(idx < vert_len);
        }
    }
}

#[test]
fn mobile_render_target_dims_preserve_sharp_hidpi_resolution_parity() {
    let (pw_port, ph_port): (u32, u32) =
        GpuCityRenderer::render_target_dims(390.0, 844.0, 3.0, GraphicsQuality::High);
    assert!(
        pw_port >= 585 && ph_port >= 1266,
        "mobile portrait 390x844@3x must render at >= 1.5x scale, got {pw_port}x{ph_port}"
    );
    let (pw_land, ph_land): (u32, u32) =
        GpuCityRenderer::render_target_dims(844.0, 390.0, 3.0, GraphicsQuality::High);
    assert!(
        pw_land >= 1266 && ph_land >= 585,
        "mobile landscape 844x390@3x must render at >= 1.5x scale, got {pw_land}x{ph_land}"
    );
    let (pw_pc, ph_pc): (u32, u32) =
        GpuCityRenderer::render_target_dims(1440.0, 900.0, 2.0, GraphicsQuality::High);
    assert!(
        pw_pc >= 2160 && ph_pc >= 1350,
        "desktop 1440x900@2x High must render at >= 1.5x scale, got {pw_pc}x{ph_pc}"
    );
}
