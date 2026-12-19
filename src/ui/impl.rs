use super::*;

impl GtaHudRenderer {
    /// Renders the active UI screen (Main Lobby, Pause Menu, Wasted/Busted, or full GTA5 HUD).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active 2D/3D render context.
    /// - `&CityWorld` - City road grid and service markers.
    /// - `&VehicleSystem` - Active vehicles for radar blips and speedometer.
    /// - `&NpcSystem` - Active NPCs and bounties.
    /// - `&CombatSystem` - Equipped weapon and ammo readout.
    /// - `&HudSnapshot` - Current frame HUD and menu state.
    pub fn render(
        ctx: &mut GameRenderContext<'_>,
        city: &CityWorld,
        vehicles: &VehicleSystem,
        npcs: &NpcSystem,
        combat: &CombatSystem,
        snap: &HudSnapshot,
    ) {
        let w: f32 = snap.get_vp_w();
        let h: f32 = snap.get_vp_h();
        match snap.get_phase() {
            GamePhase::Lobby => {
                Self::draw_lobby(ctx, snap, w, h);
                return;
            }
            GamePhase::Wasted => {
                Self::draw_status_overlay(
                    ctx,
                    w,
                    h,
                    OVERLAY_WASTED,
                    OVERLAY_WASTED_SUB,
                    Color::rgba(245, 42, 48, 255),
                );
                return;
            }
            GamePhase::Busted => {
                Self::draw_status_overlay(
                    ctx,
                    w,
                    h,
                    OVERLAY_BUSTED,
                    OVERLAY_BUSTED_SUB,
                    Color::rgba(56, 152, 255, 255),
                );
                return;
            }
            _ => {}
        }
        if snap.get_damage_flash() > 0.02 {
            let a: u8 = (snap.get_damage_flash() * 90.0).clamp(0.0, 110.0) as u8;
            ctx.fill_rect(Rect::new(0.0, 0.0, w, h), Color::rgba(240, 26, 32, a));
        }
        Self::draw_minimap(ctx, city, vehicles, npcs, snap);
        Self::draw_top_right_panel(ctx, combat, snap);
        if let Some(v_idx) = snap.get_active_vehicle()
            && let Some(v) = vehicles.get_vehicles().get(v_idx)
        {
            Self::draw_speedometer(ctx, v, w, h);
        }
        if let Some(mission) = snap.get_active_mission() {
            Self::draw_mission_banner(ctx, mission, w, snap.get_safe_top());
        }
        if snap.get_profile().get_busted_progress() > 0.05 {
            let bw: f32 = (w - 24.0).clamp(180.0, 360.0);
            let bx: f32 = (w - bw) * 0.5;
            let by: f32 = snap.get_safe_top() + if w < 860.0 { 232.0 } else { 124.0 };
            ctx.fill_rect(Rect::new(bx, by, bw, 34.0), Color::rgba(24, 16, 46, 232));
            ctx.fill_rect(
                Rect::new(
                    bx + 6.0,
                    by + 24.0,
                    (bw - 12.0) * snap.get_profile().get_busted_progress().clamp(0.0, 1.0),
                    6.0,
                ),
                Color::rgba(255, 42, 62, 255),
            );
            ctx.draw_text(
                Point::new(bx + 14.0, by + 4.0),
                HUD_ARREST_WARNING.to_string(),
                13.0,
                Color::rgba(255, 224, 62, 255),
            );
        }
        if snap.get_pointer_locked()
            && snap.get_active_vehicle().is_none()
            && snap.get_phase() == GamePhase::Playing
        {
            let cx: f32 = w * 0.5;
            let cy: f32 = h * 0.5;
            let spread: f32 = 3.0 + combat.get_recoil_kick() * 64.0;
            let col: Color = Color::rgba(246, 250, 255, 224);
            ctx.fill_rect(Rect::new(cx - spread - 5.0, cy - 1.0, 5.0, 2.0), col);
            ctx.fill_rect(Rect::new(cx + spread, cy - 1.0, 5.0, 2.0), col);
            ctx.fill_rect(Rect::new(cx - 1.0, cy - spread - 5.0, 2.0, 5.0), col);
            ctx.fill_rect(Rect::new(cx - 1.0, cy + spread, 2.0, 5.0), col);
            if snap.get_profile().get_hitmarker_timer() > 0.01 {
                let crit: bool = snap.get_profile().get_hitmarker_crit();
                let hm: Color = if crit {
                    Color::rgba(255, 212, 42, 255)
                } else {
                    Color::rgba(255, 62, 62, 255)
                };
                let ofs: f32 = if crit { 13.0 } else { 9.0 };
                let sz: f32 = if crit { 5.0 } else { 4.0 };
                ctx.fill_rect(Rect::new(cx - ofs, cy - ofs, sz, sz), hm);
                ctx.fill_rect(Rect::new(cx + ofs - sz, cy - ofs, sz, sz), hm);
                ctx.fill_rect(Rect::new(cx - ofs, cy + ofs - sz, sz, sz), hm);
                ctx.fill_rect(Rect::new(cx + ofs - sz, cy + ofs - sz, sz, sz), hm);
            }
        }
        if !snap.get_prompt_text().is_empty() && snap.get_phase() == GamePhase::Playing {
            let pw: f32 = (w - 24.0).clamp(180.0, 360.0);
            let px: f32 = (w - pw) * 0.5;
            let py: f32 = h - 94.0;
            ctx.fill_rect(Rect::new(px, py, pw, 30.0), Color::rgba(16, 20, 36, 214));
            ctx.draw_text(
                Point::new(px + 14.0, py + 7.0),
                snap.get_prompt_text().clone(),
                14.0,
                Color::rgba(62, 245, 255, 255),
            );
        }
        if !snap.get_toast_text().is_empty() {
            let tw: f32 = (w - 24.0).clamp(180.0, 460.0);
            let tx: f32 = (w - tw) * 0.5;
            let ty: f32 = snap.get_safe_top() + if w < 860.0 { 190.0 } else { 82.0 };
            ctx.fill_rect(Rect::new(tx, ty, tw, 32.0), Color::rgba(22, 12, 36, 224));
            ctx.draw_text(
                Point::new(tx + 12.0, ty + 8.0),
                snap.get_toast_text().clone(),
                if w < 480.0 { 11.5 } else { 14.0 },
                Color::rgba(255, 214, 82, 255),
            );
        }
        if !snap.get_pointer_locked()
            && !snap.get_touch_active()
            && !snap.get_console_open()
            && !snap.get_show_help()
            && snap.get_phase() == GamePhase::Playing
        {
            let bw: f32 = (w - 24.0).clamp(200.0, 520.0);
            let bx: f32 = (w - bw) * 0.5;
            let bot_pad: f32 = if h > w && w < 920.0 { 32.0 } else { 0.0 };
            ctx.fill_rect(
                Rect::new(bx, h - 42.0 - bot_pad, bw, 28.0),
                Color::rgba(14, 18, 30, 198),
            );
            ctx.draw_text(
                Point::new(bx + 12.0, h - 35.0 - bot_pad),
                HUD_CLICK_TO_LOCK.to_string(),
                if w < 520.0 { 10.5 } else { 13.0 },
                Color::rgba(236, 240, 250, 242),
            );
        }
        if snap.get_show_debug() {
            Self::draw_debug_telemetry(ctx, snap);
        }
        if snap.get_console_open() {
            Self::draw_console(ctx, snap);
        }
        if snap.get_show_help() {
            Self::draw_help_modal(ctx, w, h);
        }
        if snap.get_phase() == GamePhase::Paused {
            Self::draw_pause_menu(ctx, snap, w, h);
        }
        if snap.get_touch_active()
            && snap.get_phase() == GamePhase::Playing
            && !snap.get_console_open()
            && !snap.get_show_help()
        {
            Self::draw_touch_controls(ctx, snap, w, h);
        }
    }

    /// Draws minimal floating swipe-move ring and safe-area-aware mobile action buttons.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state snapshot.
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    fn draw_touch_controls(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        let safe_top: f32 = snap.get_safe_top();
        let pause_r: Rect = Rect::new(12.0, safe_top + 16.0, 40.0, 40.0);
        ctx.fill_rect(pause_r, Color::rgba(14, 18, 34, 206));
        ctx.draw_text(
            Point::new(24.0, safe_top + 27.0),
            TOUCH_LABEL_PAUSE.to_string(),
            14.0,
            Color::rgba(240, 245, 255, 245),
        );
        let bot_safe: f32 = if vp_h > vp_w && vp_w < 920.0 {
            34.0
        } else {
            0.0
        };
        let bs: f32 = 52.0;
        let gap: f32 = 10.0;
        let rx: f32 = vp_w - 14.0 - bs;
        let by: f32 = vp_h - 24.0 - bot_safe - bs;
        let btns: [(Rect, &str, Color); 3] = [
            (
                Rect::new(rx, by, bs, bs),
                if snap.get_active_vehicle().is_some() {
                    TOUCH_LABEL_BRAKE
                } else {
                    TOUCH_LABEL_FIRE
                },
                Color::rgba(235, 62, 118, 206),
            ),
            (
                Rect::new(rx - bs - gap, by, bs, bs),
                TOUCH_LABEL_CAR,
                Color::rgba(46, 178, 128, 206),
            ),
            (
                Rect::new(rx, by - bs - gap, bs, bs),
                if snap.get_active_vehicle().is_some() {
                    TOUCH_LABEL_FIRE
                } else {
                    TOUCH_LABEL_JUMP
                },
                Color::rgba(52, 134, 212, 206),
            ),
        ];
        for (rect, label, bg) in btns {
            ctx.fill_rect(rect, bg);
            ctx.draw_text(
                Point::new(rect.get_x() + 10.0, rect.get_y() + 18.0),
                label.to_string(),
                11.5,
                Color::rgba(255, 255, 255, 250),
            );
        }
        if snap.get_touch_move_active() {
            let [ox, oy]: [f32; 2] = snap.get_touch_move_origin();
            let [vx, vy]: [f32; 2] = snap.get_touch_move_vec();
            let rad: f32 = 46.0;
            ctx.fill_circle(Point::new(ox, oy), rad, Color::rgba(255, 255, 255, 40));
            ctx.fill_circle(
                Point::new(ox + vx * rad * 0.72, oy + vy * rad * 0.72),
                20.0,
                Color::rgba(255, 255, 255, 112),
            );
        }
    }

    /// Draws the AAA production-grade GTA5 Main Lobby UI over the live 3D Vice Coast flyover camera.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current lobby selections.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_lobby(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot, vp_w: f32, vp_h: f32) {
        let compact: bool = vp_w < 540.0;
        let px: f32 = if compact { 12.0 } else { 44.0 };
        let py: f32 = snap.get_safe_top() + if compact { 16.0 } else { 46.0 };
        let pw: f32 = (vp_w - px * 2.0).clamp(240.0, 420.0);
        let ph: f32 = (vp_h - py - 64.0).clamp(380.0, 560.0);
        let prot: Protagonist = snap.get_profile().get_protagonist();
        let accent: Color = prot.accent_color();
        ctx.fill_rect(
            Rect::new(px - 3.0, py - 3.0, pw + 6.0, ph + 6.0),
            Color::rgba(255, 62, 184, 215),
        );
        ctx.fill_rect(Rect::new(px, py, pw, ph), Color::rgba(10, 14, 28, 224));
        ctx.draw_text(
            Point::new(px + 24.0, py + 22.0),
            LOBBY_TITLE.to_string(),
            30.0,
            Color::rgba(255, 255, 255, 255),
        );
        ctx.draw_text(
            Point::new(px + 24.0, py + 62.0),
            LOBBY_SUBTITLE.to_string(),
            11.0,
            Color::rgba(72, 238, 255, 240),
        );
        ctx.fill_rect(Rect::new(px + 24.0, py + 94.0, pw - 48.0, 50.0), accent);
        ctx.draw_text(
            Point::new(px + 44.0, py + 111.0),
            LOBBY_BTN_PLAY.to_string(),
            16.0,
            Color::rgba(10, 14, 24, 255),
        );
        ctx.fill_rect(
            Rect::new(px + 24.0, py + 162.0, pw - 48.0, 86.0),
            Color::rgba(20, 28, 48, 225),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 170.0),
            LOBBY_HINT_CHAR.to_string(),
            10.0,
            Color::rgba(182, 198, 226, 230),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 188.0),
            prot.name().to_string(),
            18.0,
            accent,
        );
        let sk: PlayerSkills = snap.get_profile().get_skills();
        let ab_line: String = format!(
            "Ability: {}  |  DRV {:.0}  SHT {:.0}  FLY {:.0}",
            prot.ability_name(),
            sk.get_driving(),
            sk.get_shooting(),
            sk.get_flying()
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 218.0),
            ab_line,
            11.0,
            Color::rgba(232, 238, 250, 235),
        );
        ctx.fill_rect(
            Rect::new(px + 24.0, py + 264.0, pw - 48.0, 62.0),
            Color::rgba(20, 28, 48, 225),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 272.0),
            LOBBY_HINT_DISTRICT.to_string(),
            10.0,
            Color::rgba(182, 198, 226, 230),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 292.0),
            snap.get_start_district().name().to_string(),
            17.0,
            Color::rgba(255, 214, 82, 255),
        );
        ctx.fill_rect(
            Rect::new(px + 24.0, py + 342.0, pw - 48.0, 62.0),
            Color::rgba(20, 28, 48, 225),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 350.0),
            LOBBY_HINT_WEATHER.to_string(),
            10.0,
            Color::rgba(182, 198, 226, 230),
        );
        ctx.draw_text(
            Point::new(px + 36.0, py + 370.0),
            snap.get_weather().name().to_string(),
            17.0,
            Color::rgba(82, 236, 255, 255),
        );
        let foot_w: f32 = (vp_w - 88.0).min(860.0);
        ctx.fill_rect(
            Rect::new(px, vp_h - 46.0, foot_w, 30.0),
            Color::rgba(10, 14, 28, 210),
        );
        ctx.draw_text(
            Point::new(px + 16.0, vp_h - 38.0),
            LOBBY_FOOTER.to_string(),
            12.0,
            Color::rgba(232, 240, 252, 240),
        );
    }

    /// Draws the interactive Pause Menu overlay (`Esc`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current state.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_pause_menu(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot, vp_w: f32, vp_h: f32) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 148));
        let mw: f32 = (vp_w - 24.0).clamp(220.0, 440.0);
        let mh: f32 = 340.0;
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(62, 235, 255, 230),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 18, 34, 242));
        ctx.draw_text(
            Point::new(mx + 24.0, my + 20.0),
            PAUSE_TITLE.to_string(),
            20.0,
            Color::rgba(255, 255, 255, 255),
        );
        let rows: [(&str, Color); 5] = [
            (PAUSE_BTN_RESUME, Color::rgba(64, 224, 132, 245)),
            (PAUSE_BTN_CHAR, Color::rgba(32, 46, 76, 235)),
            (PAUSE_BTN_WEATHER, Color::rgba(32, 46, 76, 235)),
            (PAUSE_BTN_TRAVEL, Color::rgba(32, 46, 76, 235)),
            (PAUSE_BTN_LOBBY, Color::rgba(165, 38, 62, 235)),
        ];
        for (i, (label, bg)) in rows.iter().enumerate() {
            let ry: f32 = my + 66.0 + i as f32 * 50.0;
            ctx.fill_rect(Rect::new(mx + 24.0, ry, mw - 48.0, 40.0), *bg);
            let txt_col: Color = if i == 0 {
                Color::rgba(10, 16, 22, 255)
            } else {
                Color::rgba(242, 248, 255, 255)
            };
            ctx.draw_text(
                Point::new(mx + 40.0, ry + 11.0),
                (*label).to_string(),
                14.0,
                txt_col,
            );
        }
        let info: String = format!(
            "{}  |  {}  |  {}",
            snap.get_profile().get_protagonist().name(),
            snap.get_district_name(),
            snap.get_weather().name()
        );
        ctx.draw_text(
            Point::new(mx + 24.0, my + mh - 24.0),
            info,
            11.0,
            Color::rgba(196, 212, 236, 230),
        );
    }

    /// Draws the dramatic full-screen Wasted or Busted cinematic banner.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    /// - `&'static str` - Main headline.
    /// - `&'static str` - Penalty subtitle.
    /// - `Color` - Accent headline color.
    fn draw_status_overlay(
        ctx: &mut GameRenderContext<'_>,
        vp_w: f32,
        vp_h: f32,
        title: &'static str,
        sub: &'static str,
        accent: Color,
    ) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(8, 8, 16, 175));
        let bh: f32 = 136.0;
        let by: f32 = (vp_h - bh) * 0.5;
        ctx.fill_rect(Rect::new(0.0, by, vp_w, bh), Color::rgba(14, 14, 24, 235));
        ctx.draw_text(
            Point::new(vp_w * 0.5 - 92.0, by + 24.0),
            title.to_string(),
            46.0,
            accent,
        );
        ctx.draw_text(
            Point::new(vp_w * 0.5 - 165.0, by + 88.0),
            sub.to_string(),
            16.0,
            Color::rgba(240, 244, 252, 245),
        );
    }

    /// Draws the bottom-left Vice Coast radar minimap plus Health, Armor, Stamina, and Special Ability bars.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CityWorld` - City roads and service locations.
    /// - `&VehicleSystem` - Vehicles for radar blips.
    /// - `&NpcSystem` - Living bounty targets.
    /// - `&HudSnapshot` - Current HUD state.
    fn draw_minimap(
        ctx: &mut GameRenderContext<'_>,
        city: &CityWorld,
        vehicles: &VehicleSystem,
        npcs: &NpcSystem,
        snap: &HudSnapshot,
    ) {
        let compact: bool = snap.get_vp_w() < 540.0;
        let pad: f32 = if compact { 12.0 } else { 18.0 };
        let bot_safe: f32 = if snap.get_vp_h() > snap.get_vp_w() && snap.get_vp_w() < 920.0 {
            34.0
        } else {
            0.0
        };
        let map_x: f32 = pad;
        let map_y: f32 = snap.get_vp_h() - MINIMAP_SIZE - 58.0 - bot_safe;
        let sz: f32 = MINIMAP_SIZE;
        ctx.fill_rect(
            Rect::new(map_x - 3.0, map_y - 3.0, sz + 6.0, sz + 6.0),
            Color::rgba(242, 56, 174, 218),
        );
        ctx.fill_rect(
            Rect::new(map_x, map_y, sz, sz),
            Color::rgba(18, 26, 40, 235),
        );
        let ppos: [f32; 3] = snap.get_player_pos();
        let scale: f32 = (sz * 0.5) / MINIMAP_WORLD_RADIUS;
        let cx: f32 = map_x + sz * 0.5;
        let cy: f32 = map_y + sz * 0.5;
        let ocean_sx: f32 = (cx + (OCEAN_START_X - ppos[0]) * scale).clamp(map_x, map_x + sz);
        if ocean_sx < map_x + sz {
            ctx.fill_rect(
                Rect::new(ocean_sx, map_y, map_x + sz - ocean_sx, sz),
                Color::rgba(16, 92, 134, 224),
            );
        }
        let beach_sx: f32 = (cx + (BEACH_START_X - ppos[0]) * scale).clamp(map_x, map_x + sz);
        if beach_sx < ocean_sx {
            ctx.fill_rect(
                Rect::new(beach_sx, map_y, ocean_sx - beach_sx, sz),
                Color::rgba(194, 168, 112, 184),
            );
        }
        for &rc in city.get_road_coords() {
            let rx: f32 = cx + (rc - ppos[0]) * scale;
            if rx >= map_x && rx <= map_x + sz {
                ctx.fill_rect(
                    Rect::new(rx - 1.5, map_y, 3.0, sz),
                    Color::rgba(82, 90, 108, 218),
                );
            }
            let rz: f32 = cy - (rc - ppos[2]) * scale;
            if rz >= map_y && rz <= map_y + sz {
                ctx.fill_rect(
                    Rect::new(map_x, rz - 1.5, sz, 3.0),
                    Color::rgba(82, 90, 108, 218),
                );
            }
        }
        for svc in city.get_services() {
            let sp: [f32; 3] = svc.get_pos();
            let sx: f32 = cx + (sp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (sp[2] - ppos[2]) * scale;
            if sx >= map_x + 3.0
                && sx <= map_x + sz - 3.0
                && sy >= map_y + 3.0
                && sy <= map_y + sz - 3.0
            {
                let col: Color = match svc.get_kind() {
                    ServiceKind::PayNSpray => Color::rgba(40, 235, 255, 255),
                    ServiceKind::AmmuNation => Color::rgba(255, 198, 46, 255),
                    ServiceKind::Helipad => Color::rgba(198, 108, 255, 255),
                    ServiceKind::Safehouse => Color::rgba(62, 240, 122, 255),
                    ServiceKind::MissionStart => Color::rgba(255, 62, 184, 255),
                };
                ctx.fill_rect(Rect::new(sx - 3.5, sy - 3.5, 7.0, 7.0), col);
            }
        }
        for v in vehicles.get_vehicles() {
            if v.get_destroyed() {
                continue;
            }
            let vp: [f32; 3] = v.get_pos();
            let sx: f32 = cx + (vp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (vp[2] - ppos[2]) * scale;
            if sx >= map_x + 2.0
                && sx <= map_x + sz - 2.0
                && sy >= map_y + 2.0
                && sy <= map_y + sz - 2.0
            {
                let col: Color = if v.get_role() == VehicleRole::PolicePursuit {
                    if snap.get_anim_time().sin() >= 0.0 {
                        Color::rgba(255, 38, 38, 255)
                    } else {
                        Color::rgba(46, 122, 255, 255)
                    }
                } else {
                    Color::rgba(224, 230, 242, 192)
                };
                ctx.fill_rect(Rect::new(sx - 2.0, sy - 2.0, 4.0, 4.0), col);
            }
        }
        for p in npcs.get_peds() {
            if !p.get_alive() || p.get_role() != PedRole::BountyTarget {
                continue;
            }
            let pp: [f32; 3] = p.get_pos();
            let sx: f32 = (cx + (pp[0] - ppos[0]) * scale).clamp(map_x + 4.0, map_x + sz - 4.0);
            let sy: f32 = (cy - (pp[2] - ppos[2]) * scale).clamp(map_y + 4.0, map_y + sz - 4.0);
            ctx.fill_rect(
                Rect::new(sx - 4.0, sy - 4.0, 8.0, 8.0),
                Color::rgba(255, 42, 52, 255),
            );
        }
        if let Some(mission) = snap.get_active_mission() {
            let tp: [f32; 3] = mission.get_target_pos();
            let sx: f32 = (cx + (tp[0] - ppos[0]) * scale).clamp(map_x + 4.0, map_x + sz - 4.0);
            let sy: f32 = (cy - (tp[2] - ppos[2]) * scale).clamp(map_y + 4.0, map_y + sz - 4.0);
            ctx.fill_rect(
                Rect::new(sx - 4.5, sy - 4.5, 9.0, 9.0),
                Color::rgba(255, 66, 194, 255),
            );
        }
        ctx.fill_rect(
            Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0),
            Color::rgba(255, 255, 255, 255),
        );
        let bar_y1: f32 = map_y + sz + 8.0;
        let bar_y2: f32 = bar_y1 + 16.0;
        let half_w: f32 = (sz - 6.0) * 0.5;
        let hp_frac: f32 = (snap.get_health() / 100.0).clamp(0.0, 1.0);
        let ar_frac: f32 = (snap.get_armor() / 100.0).clamp(0.0, 1.0);
        let stm_frac: f32 = (snap.get_profile().get_stamina() / MAX_STAMINA).clamp(0.0, 1.0);
        let sp_frac: f32 =
            (snap.get_profile().get_special_meter() / MAX_SPECIAL_METER).clamp(0.0, 1.0);
        ctx.fill_rect(
            Rect::new(map_x, bar_y1, half_w, 12.0),
            Color::rgba(26, 36, 30, 224),
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y1, half_w * hp_frac, 12.0),
            Color::rgba(46, 220, 112, 245),
        );
        ctx.draw_text(
            Point::new(map_x + 4.0, bar_y1 - 1.0),
            HUD_LABEL_HP.to_string(),
            10.0,
            Color::rgba(255, 255, 255, 255),
        );
        let ar_x: f32 = map_x + half_w + 6.0;
        ctx.fill_rect(
            Rect::new(ar_x, bar_y1, half_w, 12.0),
            Color::rgba(20, 36, 56, 224),
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y1, half_w * ar_frac, 12.0),
            Color::rgba(56, 174, 255, 245),
        );
        ctx.draw_text(
            Point::new(ar_x + 4.0, bar_y1 - 1.0),
            HUD_LABEL_ARMOR.to_string(),
            10.0,
            Color::rgba(255, 255, 255, 255),
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y2, half_w, 12.0),
            Color::rgba(40, 36, 20, 224),
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y2, half_w * stm_frac, 12.0),
            Color::rgba(245, 210, 56, 245),
        );
        ctx.draw_text(
            Point::new(map_x + 4.0, bar_y2 - 1.0),
            HUD_LABEL_STAMINA.to_string(),
            10.0,
            Color::rgba(255, 255, 255, 255),
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y2, half_w, 12.0),
            Color::rgba(28, 22, 46, 224),
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y2, half_w * sp_frac, 12.0),
            snap.get_profile().get_protagonist().accent_color(),
        );
        ctx.draw_text(
            Point::new(ar_x + 4.0, bar_y2 - 1.0),
            HUD_LABEL_SPECIAL.to_string(),
            9.0,
            Color::rgba(255, 255, 255, 255),
        );
    }

    /// Draws the top-right Wanted stars, protagonist badge, cash wallet, weapon/ammo, weather, and district clock.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CombatSystem` - Active weapon slot.
    /// - `&HudSnapshot` - Current HUD state.
    fn draw_top_right_panel(
        ctx: &mut GameRenderContext<'_>,
        combat: &CombatSystem,
        snap: &HudSnapshot,
    ) {
        let vp_w: f32 = snap.get_vp_w();
        let pw: f32 = (vp_w - 24.0).clamp(200.0, 278.0);
        let px: f32 = vp_w - pw - if vp_w < 540.0 { 12.0 } else { 18.0 };
        let py: f32 = snap.get_safe_top() + 16.0;
        ctx.fill_rect(Rect::new(px, py, pw, 166.0), Color::rgba(14, 18, 34, 220));
        let w_state: WantedState = snap.get_wanted();
        let stars: u8 = w_state.get_stars();
        let flash: bool = (snap.get_anim_time() * 6.0).sin() >= 0.0;
        for i in 0..5_u8 {
            let sx: f32 = px + 14.0 + i as f32 * 24.0;
            let sy: f32 = py + 12.0;
            let col: Color = if i < stars {
                if !w_state.get_los_visible() {
                    if flash {
                        Color::rgba(242, 246, 255, 245)
                    } else {
                        Color::rgba(110, 120, 140, 165)
                    }
                } else if flash {
                    Color::rgba(255, 210, 42, 255)
                } else {
                    Color::rgba(255, 48, 62, 255)
                }
            } else {
                Color::rgba(82, 92, 112, 165)
            };
            ctx.fill_rect(Rect::new(sx, sy, 16.0, 16.0), col);
        }
        let prot: Protagonist = snap.get_profile().get_protagonist();
        ctx.draw_text(
            Point::new(px + 14.0, py + 34.0),
            prot.name().to_string(),
            12.0,
            prot.accent_color(),
        );
        let cash_str: String = format!("${:06}", snap.get_cash());
        ctx.draw_text(
            Point::new(px + 14.0, py + 50.0),
            cash_str,
            20.0,
            Color::rgba(72, 240, 122, 255),
        );
        let wep: WeaponSlot = combat.active_weapon();
        let wep_str: String = if wep.get_kind().mag_size() == 0 {
            format!(
                "[{}] {}",
                combat.get_active_slot() + 1,
                wep.get_kind().name()
            )
        } else if wep.get_reserve_ammo() >= INFINITE_AMMO {
            format!(
                "[{}] {}  {}/INF",
                combat.get_active_slot() + 1,
                wep.get_kind().name(),
                wep.get_ammo_in_mag()
            )
        } else {
            format!(
                "[{}] {}  {}/{}",
                combat.get_active_slot() + 1,
                wep.get_kind().name(),
                wep.get_ammo_in_mag(),
                wep.get_reserve_ammo()
            )
        };
        ctx.draw_text(
            Point::new(px + 14.0, py + 78.0),
            wep_str,
            13.0,
            Color::rgba(242, 246, 255, 245),
        );
        let total_mins: u32 = ((snap.get_time_of_day() * 1440.0) as u32) % 1440;
        let hh: u32 = total_mins / 60;
        let mm: u32 = total_mins % 60;
        let loc_str: String = format!("{:02}:{:02} | {}", hh, mm, snap.get_district_name());
        ctx.draw_text(
            Point::new(px + 14.0, py + 100.0),
            loc_str,
            12.0,
            Color::rgba(72, 235, 255, 242),
        );
        let rep: i32 = snap.get_profile().get_reputation();
        let rep_col: Color = if rep >= 20 {
            Color::rgba(82, 245, 168, 255)
        } else if rep <= -20 {
            Color::rgba(255, 108, 72, 255)
        } else {
            Color::rgba(218, 224, 242, 240)
        };
        let rep_str: String = format!("{} ({:+})", snap.get_profile().reputation_title(), rep);
        ctx.draw_text(Point::new(px + 14.0, py + 120.0), rep_str, 11.0, rep_col);
        let combo_mult: u32 = snap.get_profile().combo_multiplier();
        let wx_str: String = if combo_mult > 1 {
            format!(
                "{}  |  FLOW COMBO x{}",
                snap.get_weather().name(),
                combo_mult
            )
        } else {
            format!(
                "{}  |  Streak: {}",
                snap.get_weather().name(),
                snap.get_profile().get_kill_streak()
            )
        };
        let wx_col: Color = if combo_mult > 1 {
            Color::rgba(255, 214, 62, 255)
        } else {
            Color::rgba(208, 218, 238, 230)
        };
        ctx.draw_text(Point::new(px + 14.0, py + 140.0), wx_str, 11.0, wx_col);
    }

    /// Draws the bottom-right digital speedometer, gear indicator, drift/fire badges, nitrous bar, and vehicle HP.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&Vehicle` - Currently occupied vehicle.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_speedometer(ctx: &mut GameRenderContext<'_>, v: &Vehicle, vp_w: f32, vp_h: f32) {
        let pw: f32 = 236.0;
        let ph: f32 = 104.0;
        let px: f32 = vp_w - pw - 18.0;
        let py: f32 = vp_h - ph - 22.0;
        ctx.fill_rect(Rect::new(px, py, pw, ph), Color::rgba(14, 18, 34, 224));
        ctx.draw_text(
            Point::new(px + 12.0, py + 8.0),
            v.get_kind().name().to_string(),
            12.0,
            Color::rgba(255, 92, 198, 255),
        );
        let spd_str: String = format!(
            "{:3.0} {}  [{}]",
            v.speed_kmh(),
            HUD_UNIT_KMH,
            v.gear_label()
        );
        ctx.draw_text(
            Point::new(px + 12.0, py + 28.0),
            spd_str,
            22.0,
            Color::rgba(250, 250, 255, 255),
        );
        if v.get_on_fire() {
            ctx.draw_text(
                Point::new(px + pw - 96.0, py + 8.0),
                HUD_BADGE_FIRE.to_string(),
                11.0,
                Color::rgba(255, 76, 42, 255),
            );
        } else if v.get_drifting() {
            ctx.draw_text(
                Point::new(px + pw - 56.0, py + 8.0),
                HUD_BADGE_DRIFT.to_string(),
                11.0,
                Color::rgba(255, 214, 62, 255),
            );
        }
        let nitro_frac: f32 = (v.get_nitro() / MAX_NITRO).clamp(0.0, 1.0);
        ctx.fill_rect(
            Rect::new(px + 12.0, py + 66.0, pw - 24.0, 10.0),
            Color::rgba(26, 40, 62, 230),
        );
        ctx.fill_rect(
            Rect::new(px + 12.0, py + 66.0, (pw - 24.0) * nitro_frac, 10.0),
            Color::rgba(42, 224, 255, 255),
        );
        ctx.draw_text(
            Point::new(px + 16.0, py + 64.0),
            HUD_LABEL_NITRO.to_string(),
            9.0,
            Color::rgba(255, 255, 255, 255),
        );
        let hp_frac: f32 = (v.get_health() / v.get_max_health().max(1.0)).clamp(0.0, 1.0);
        ctx.fill_rect(
            Rect::new(px + 12.0, py + 82.0, pw - 24.0, 8.0),
            Color::rgba(40, 30, 30, 230),
        );
        ctx.fill_rect(
            Rect::new(px + 12.0, py + 82.0, (pw - 24.0) * hp_frac, 8.0),
            Color::rgba(245, 158, 46, 255),
        );
    }

    /// Draws the top-center active mission title, objective, and countdown timer.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `ActiveMission` - Active mission data.
    /// - `f32` - Viewport width.
    fn draw_mission_banner(
        ctx: &mut GameRenderContext<'_>,
        m: ActiveMission,
        vp_w: f32,
        safe_top: f32,
    ) {
        let bw: f32 = (vp_w - 24.0).clamp(180.0, 460.0);
        let bx: f32 = (vp_w - bw) * 0.5;
        let by: f32 = safe_top + if vp_w < 860.0 { 190.0 } else { 16.0 };
        ctx.fill_rect(Rect::new(bx, by, bw, 56.0), Color::rgba(20, 12, 38, 224));
        let title_line: String = format!(
            "{}  ({}/{})  {:.0}s",
            m.get_title(),
            m.get_checkpoints_done(),
            m.get_checkpoints_total(),
            m.get_time_left()
        );
        ctx.draw_text(
            Point::new(bx + 14.0, by + 6.0),
            title_line,
            14.0,
            Color::rgba(255, 86, 198, 255),
        );
        ctx.draw_text(
            Point::new(bx + 14.0, by + 28.0),
            m.get_objective().to_string(),
            12.0,
            Color::rgba(240, 245, 255, 240),
        );
    }

    /// Draws F3 performance and spatial telemetry in the top-left corner.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state.
    fn draw_debug_telemetry(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot) {
        let st: RenderStats = snap.get_stats();
        let p: [f32; 3] = snap.get_player_pos();
        let ry: f32 = snap.get_safe_top() + 16.0;
        let dw: f32 = (snap.get_vp_w() - 24.0).clamp(200.0, 340.0);
        ctx.fill_rect(Rect::new(12.0, ry, dw, 86.0), Color::rgba(10, 16, 26, 210));
        let l1: String = format!(
            "FPS: {:.0}  |  Tris: {}  |  Batches: {}",
            snap.get_fps(),
            st.get_triangles(),
            st.get_draw_batches()
        );
        let l2: String = format!(
            "Instances: {}  |  GPU Lights: {}/32",
            st.get_instances(),
            st.get_local_lights()
        );
        let l3: String = format!("XYZ: {:.1}, {:.1}, {:.1}", p[0], p[1], p[2]);
        ctx.draw_text(
            Point::new(26.0, ry + 8.0),
            l1,
            12.0,
            Color::rgba(72, 245, 142, 255),
        );
        ctx.draw_text(
            Point::new(26.0, ry + 28.0),
            l2,
            12.0,
            Color::rgba(72, 230, 255, 255),
        );
        ctx.draw_text(
            Point::new(26.0, ry + 48.0),
            l3,
            12.0,
            Color::rgba(240, 240, 250, 242),
        );
    }

    /// Draws the interactive `/` slash command console bar.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state.
    fn draw_console(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot) {
        let cw: f32 = 560.0;
        let cx: f32 = (snap.get_vp_w() - cw) * 0.5;
        let cy: f32 = snap.get_vp_h() - 140.0;
        ctx.fill_rect(Rect::new(cx, cy, cw, 54.0), Color::rgba(10, 16, 30, 240));
        let line: String = format!("/{}", snap.get_console_text());
        ctx.draw_text(
            Point::new(cx + 14.0, cy + 8.0),
            line,
            16.0,
            Color::rgba(72, 250, 224, 255),
        );
        ctx.draw_text(
            Point::new(cx + 14.0, cy + 32.0),
            HUD_CONSOLE_HINT.to_string(),
            11.0,
            Color::rgba(192, 198, 220, 230),
        );
    }

    /// Draws the centered controls & command reference modal (`H`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_help_modal(ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32) {
        let mw: f32 = (vp_w - 24.0).clamp(240.0, 680.0);
        let mh: f32 = 216.0;
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        let white: Color = Color::rgba(255, 255, 255, 255);
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(245, 62, 184, 230),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 18, 36, 242));
        ctx.draw_text(
            Point::new(mx + 20.0, my + 16.0),
            HUD_TITLE_HELP.to_string(),
            18.0,
            Color::rgba(62, 240, 255, 255),
        );
        ctx.draw_text(
            Point::new(mx + 20.0, my + 52.0),
            HELP_LINE_MOVE.to_string(),
            13.0,
            white,
        );
        ctx.draw_text(
            Point::new(mx + 20.0, my + 80.0),
            HELP_LINE_ACTION.to_string(),
            13.0,
            white,
        );
        ctx.draw_text(
            Point::new(mx + 20.0, my + 108.0),
            HELP_LINE_COMBAT.to_string(),
            13.0,
            white,
        );
        ctx.draw_text(
            Point::new(mx + 20.0, my + 136.0),
            HELP_LINE_WORLD.to_string(),
            13.0,
            white,
        );
        ctx.draw_text(
            Point::new(mx + 20.0, my + 168.0),
            HELP_LINE_CMDS.to_string(),
            12.0,
            Color::rgba(255, 214, 86, 255),
        );
    }
}
