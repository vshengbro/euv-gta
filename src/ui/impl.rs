use super::*;

/// Inherent implementation of [`GtaHudRenderer`].
impl GtaHudRenderer {
    /// Clamps `val` safely even when dynamic upper bounds dip below `lo` on narrow viewports.
    ///
    /// # Arguments
    ///
    /// - `f32` - Input scalar value.
    /// - `f32` - Desired minimum bound.
    /// - `f32` - Dynamic maximum bound.
    ///
    /// # Returns
    ///
    /// - `f32` - Finite value clamped into `[lo.min(hi.max(1.0)), hi.max(1.0)]`.
    pub fn safe_clamp_f32(val: f32, lo: f32, hi: f32) -> f32 {
        let upper: f32 = if hi.is_finite() { hi.max(1.0) } else { 1.0 };
        let lower: f32 = if lo.is_finite() { lo.min(upper) } else { upper };
        if !val.is_finite() {
            return lower;
        }
        val.clamp(lower, upper)
    }

    /// Fits a panel width inside `vp_w - margin` without ever panicking or overflowing narrow phones.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Combined horizontal margin to preserve.
    /// - `f32` - Preferred minimum panel width when viewport permits.
    /// - `f32` - Maximum panel width.
    ///
    /// # Returns
    ///
    /// - `f32` - Safe panel width strictly inside available horizontal space.
    pub fn fit_panel_width(vp_w: f32, margin: f32, min_w: f32, max_w: f32) -> f32 {
        let avail: f32 = (vp_w - margin).max(1.0);
        let upper: f32 = max_w.min(avail).max(1.0);
        let lower: f32 = min_w.min(upper);
        avail.clamp(lower, upper)
    }

    /// Returns whether point `(px, py)` falls inside `rect`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Target bounding rectangle.
    /// - `f32` - Pointer X coordinate.
    /// - `f32` - Pointer Y coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `(px, py)` lies inside `rect`.
    pub fn rect_contains(rect: Rect, px: f32, py: f32) -> bool {
        rect.get_width() > 0.0
            && rect.get_height() > 0.0
            && px >= rect.get_x()
            && px <= rect.get_x() + rect.get_width()
            && py >= rect.get_y()
            && py <= rect.get_y() + rect.get_height()
    }

    /// Shrinks a font size down to `min_sz` when `text` would overflow `max_w`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Text string to fit.
    /// - `f32` - Maximum horizontal text budget in logical points.
    /// - `f32` - Preferred font size.
    /// - `f32` - Minimum readable font size.
    ///
    /// # Returns
    ///
    /// - `f32` - Fitted font size in `[min_sz, preferred]`.
    fn fit_text_size(text: &str, max_w: f32, preferred: f32, min_sz: f32) -> f32 {
        let measured: f32 = Self::measure_text_width(text, preferred);
        if measured <= max_w || measured <= 1.0 {
            return preferred;
        }
        let ratio: f32 = (max_w / measured).clamp(0.45, 1.0);
        (preferred * ratio).clamp(min_sz, preferred)
    }

    /// Computes shared responsive geometry for the Main Title Lobby across Desktop, Portrait, and Landscape viewports.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Effective top safe-area inset.
    /// - `f32` - Effective bottom safe-area inset.
    /// - `bool` - Whether a Continue Saved Game action is present.
    /// - `bool` - Whether mobile touch hints and compact layout rules are active.
    ///
    /// # Returns
    ///
    /// - `LobbyLayout` - Exact card, button, and footer rectangles shared by draw and input hit-testing.
    pub fn lobby_layout(
        vp_w: f32,
        vp_h: f32,
        safe_top: f32,
        safe_bottom: f32,
        has_continue: bool,
        touch_active: bool,
    ) -> LobbyLayout {
        let foot_text: &str = if touch_active {
            LOBBY_FOOTER_MOBILE
        } else {
            LOBBY_FOOTER
        };
        let foot_h: f32 = 26.0;
        let foot_margin: f32 = if vp_h < 500.0 { 8.0 } else { 14.0 } + safe_bottom;
        let foot_y: f32 = (vp_h - foot_margin - foot_h).max(safe_top + 8.0);
        let max_foot_w: f32 = (vp_w - 24.0).max(120.0);
        let foot_sz: f32 = Self::fit_text_size(foot_text, max_foot_w - 20.0, 11.5, 8.0);
        let desired_foot_w: f32 = Self::measure_text_width(foot_text, foot_sz) + 28.0;
        let foot_w: f32 = Self::safe_clamp_f32(desired_foot_w, 180.0, max_foot_w);
        let foot_x: f32 = ((vp_w - foot_w) * 0.5).max(12.0);
        let footer_rect: Rect = Rect::new(foot_x, foot_y, foot_w, foot_h);
        let compact_w: bool = vp_w < 540.0;
        let compact_h: bool = vp_h < 520.0;
        let top_pad: f32 = if compact_h {
            10.0
        } else if compact_w {
            14.0
        } else {
            36.0
        };
        let py: f32 = safe_top + top_pad;
        let avail_h: f32 = (foot_y - py - 10.0).max(180.0);
        if compact_h && !compact_w {
            let px: f32 = 28.0;
            let pw: f32 = Self::fit_panel_width(vp_w, 56.0, 280.0, 476.0);
            let pad_x: f32 = 18.0;
            let inner_w: f32 = (pw - pad_x * 2.0).max(120.0);
            let title_pos: [f32; 2] = [px + pad_x, py + 12.0];
            let subtitle_pos: [f32; 2] = [px + pad_x, py + 36.0];
            let mut cur_y: f32 = py + 54.0;
            let (continue_rect, play_rect): (Option<Rect>, Rect) = if has_continue {
                let half_w: f32 = (inner_w - 8.0) * 0.5;
                let cont: Rect = Rect::new(px + pad_x, cur_y, half_w, 34.0);
                let play: Rect = Rect::new(px + pad_x + half_w + 8.0, cur_y, half_w, 34.0);
                cur_y += 42.0;
                (Some(cont), play)
            } else {
                let play: Rect = Rect::new(px + pad_x, cur_y, inner_w, 36.0);
                cur_y += 44.0;
                (None, play)
            };
            let protagonist_rect: Rect = Rect::new(px + pad_x, cur_y, inner_w, 54.0);
            cur_y += 62.0;
            let sel_w: f32 = (inner_w - 8.0) * 0.5;
            let district_rect: Rect = Rect::new(px + pad_x, cur_y, sel_w, 48.0);
            let weather_rect: Rect = Rect::new(px + pad_x + sel_w + 8.0, cur_y, sel_w, 48.0);
            cur_y += 56.0;
            let sub_w: f32 = (inner_w - 16.0) / 3.0;
            let sub_rects: [Rect; 3] = [
                Rect::new(px + pad_x, cur_y, sub_w, 30.0),
                Rect::new(px + pad_x + sub_w + 8.0, cur_y, sub_w, 30.0),
                Rect::new(px + pad_x + (sub_w + 8.0) * 2.0, cur_y, sub_w, 30.0),
            ];
            let ph: f32 = (cur_y + 30.0 + 12.0 - py).min(avail_h);
            return LobbyLayout {
                card_rect: Rect::new(px, py, pw, ph),
                title_pos,
                title_size: 20.0,
                subtitle_pos,
                subtitle_size: 9.0,
                continue_rect,
                play_rect,
                protagonist_rect,
                district_rect,
                weather_rect,
                sub_rects,
                footer_rect,
                compact_height: true,
                side_by_side_selectors: true,
            };
        }
        let px: f32 = if compact_w { 12.0 } else { 44.0 };
        let pw: f32 = Self::fit_panel_width(vp_w, px * 2.0, 220.0, 448.0);
        let pad_x: f32 = if vp_w < 360.0 { 14.0 } else { 22.0 };
        let inner_w: f32 = (pw - pad_x * 2.0).max(120.0);
        let base_ph: f32 = if has_continue { 482.0 } else { 428.0 };
        let scale_y: f32 = (avail_h / base_ph).clamp(0.62, 1.0);
        let title_size: f32 = if compact_w {
            24.0 * scale_y.max(0.82)
        } else {
            28.0 * scale_y.max(0.82)
        };
        let subtitle_size: f32 = if compact_w { 9.5 } else { 10.5 };
        let title_pos: [f32; 2] = [px + pad_x, py + 18.0 * scale_y];
        let subtitle_pos: [f32; 2] = [px + pad_x, py + 52.0 * scale_y];
        let mut cur_y: f32 = py + 80.0 * scale_y;
        let continue_rect: Option<Rect> = if has_continue {
            let h: f32 = 42.0 * scale_y;
            let r: Rect = Rect::new(px + pad_x, cur_y, inner_w, h);
            cur_y += 52.0 * scale_y;
            Some(r)
        } else {
            None
        };
        let play_h: f32 = 44.0 * scale_y;
        let play_rect: Rect = Rect::new(px + pad_x, cur_y, inner_w, play_h);
        cur_y += 56.0 * scale_y;
        let prot_h: f32 = 76.0 * scale_y;
        let protagonist_rect: Rect = Rect::new(px + pad_x, cur_y, inner_w, prot_h);
        cur_y += 86.0 * scale_y;
        let dist_h: f32 = 54.0 * scale_y;
        let district_rect: Rect = Rect::new(px + pad_x, cur_y, inner_w, dist_h);
        cur_y += 64.0 * scale_y;
        let wx_h: f32 = 54.0 * scale_y;
        let weather_rect: Rect = Rect::new(px + pad_x, cur_y, inner_w, wx_h);
        cur_y += 66.0 * scale_y;
        let sub_h: f32 = 34.0 * scale_y;
        let sub_w: f32 = (inner_w - 16.0) / 3.0;
        let sub_rects: [Rect; 3] = [
            Rect::new(px + pad_x, cur_y, sub_w, sub_h),
            Rect::new(px + pad_x + sub_w + 8.0, cur_y, sub_w, sub_h),
            Rect::new(px + pad_x + (sub_w + 8.0) * 2.0, cur_y, sub_w, sub_h),
        ];
        let ph: f32 = (cur_y + sub_h + 16.0 * scale_y - py).min(avail_h);
        LobbyLayout {
            card_rect: Rect::new(px, py, pw, ph),
            title_pos,
            title_size,
            subtitle_pos,
            subtitle_size,
            continue_rect,
            play_rect,
            protagonist_rect,
            district_rect,
            weather_rect,
            sub_rects,
            footer_rect,
            compact_height: scale_y < 0.92,
            side_by_side_selectors: false,
        }
    }

    /// Computes non-overlapping gameplay HUD rectangles across Desktop, Mobile Portrait, and Mobile Landscape viewports.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Effective top safe-area inset.
    /// - `f32` - Effective bottom safe-area inset.
    /// - `bool` - Whether mobile touch controls and layout rules are active.
    /// - `bool` - Whether any cheat flags are active (widens desktop FPS badge).
    ///
    /// # Returns
    ///
    /// - `GameplayHudLayout` - Non-overlapping HUD and touch geometry shared by render and input handling.
    pub fn gameplay_hud_layout(
        vp_w: f32,
        vp_h: f32,
        safe_top: f32,
        safe_bottom: f32,
        touch_active: bool,
        has_active_cheats: bool,
    ) -> GameplayHudLayout {
        let zero_rect: Rect = Rect::new(0.0, 0.0, 0.0, 0.0);
        if !touch_active {
            let fps_w: f32 = if has_active_cheats { 286.0 } else { 208.0 };
            let fps_rect: Rect = Rect::new(18.0, safe_top + 16.0, fps_w, 26.0);
            let status_w: f32 = Self::fit_panel_width(vp_w, 36.0, 210.0, 286.0);
            let status_rect: Rect =
                Rect::new(vp_w - status_w - 18.0, safe_top + 16.0, status_w, 184.0);
            let sz: f32 = MINIMAP_SIZE;
            let vitals_h: f32 = 34.0;
            let map_y: f32 = (vp_h - safe_bottom - 20.0 - vitals_h - 7.0 - sz).max(safe_top + 56.0);
            let minimap_rect: Rect = Rect::new(18.0, map_y, sz, sz);
            let vitals_rect: Rect = Rect::new(18.0, map_y + sz + 7.0, sz, vitals_h);
            let speedo_rect: Rect = Rect::new(
                (vp_w - 242.0 - 18.0).max(18.0 + sz + 12.0),
                (vp_h - safe_bottom - 104.0 - 22.0).max(safe_top + 210.0),
                242.0,
                104.0,
            );
            let center_left: f32 = fps_rect.get_x() + fps_rect.get_width() + 16.0;
            let center_right: f32 = status_rect.get_x() - 16.0;
            let center_w: f32 = (center_right - center_left).clamp(180.0, 560.0);
            let center_x: f32 =
                center_left + ((center_right - center_left) - center_w).max(0.0) * 0.5;
            let mission_bounds: Rect =
                Rect::new(center_x, safe_top + 16.0, center_w.min(460.0), 56.0);
            let toast_bounds: Rect = Rect::new(center_x, safe_top + 82.0, center_w, 32.0);
            return GameplayHudLayout {
                pause_rect: zero_rect,
                fps_rect,
                status_rect,
                toast_bounds,
                mission_bounds,
                minimap_rect,
                vitals_rect,
                joystick_center: [0.0, 0.0],
                joystick_radius: 0.0,
                joystick_bounds: zero_rect,
                btn_fire_rect: zero_rect,
                btn_car_rect: zero_rect,
                btn_jump_rect: zero_rect,
                speedo_rect,
                compact_status: false,
                compact_fps: false,
            };
        }
        let pad: f32 = if vp_w < 360.0 { 10.0 } else { 12.0 };
        let top_y: f32 = safe_top + 12.0;
        let pause_rect: Rect = Rect::new(pad, top_y, 38.0, 38.0);
        if vp_w < 640.0 {
            let status_w: f32 = Self::safe_clamp_f32(vp_w * 0.56, 176.0, 224.0);
            let status_h: f32 = 152.0;
            let status_x: f32 = (vp_w - status_w - pad).max(pad);
            let status_rect: Rect = Rect::new(status_x, top_y, status_w, status_h);
            let fps_max_w: f32 = (status_x - pad - 8.0).max(74.0);
            let fps_w: f32 = fps_max_w.min(116.0);
            let fps_rect: Rect = Rect::new(pad, top_y + 44.0, fps_w, 22.0);
            let toast_y: f32 = status_rect.get_y() + status_rect.get_height() + 10.0;
            let banner_w: f32 = Self::fit_panel_width(vp_w, pad * 2.0, 160.0, 560.0);
            let banner_x: f32 = (vp_w - banner_w) * 0.5;
            let toast_bounds: Rect = Rect::new(banner_x, toast_y, banner_w, 32.0);
            let mission_bounds: Rect = Rect::new(banner_x, toast_y, banner_w.min(460.0), 56.0);
            let joy_r: f32 = if vp_w < 360.0 { 38.0 } else { 44.0 };
            let joy_cx: f32 = pad + joy_r + 6.0;
            let joy_cy: f32 = vp_h - safe_bottom - 16.0 - joy_r;
            let joystick_bounds: Rect =
                Rect::new(joy_cx - joy_r, joy_cy - joy_r, joy_r * 2.0, joy_r * 2.0);
            let minimap_sz: f32 = if vp_w < 360.0 || vp_h < 640.0 {
                92.0
            } else {
                112.0
            };
            let vitals_h: f32 = 30.0;
            let map_y: f32 =
                (joy_cy - joy_r - 14.0 - vitals_h - 6.0 - minimap_sz).max(toast_y + 40.0);
            let minimap_rect: Rect = Rect::new(pad, map_y, minimap_sz, minimap_sz);
            let vitals_rect: Rect = Rect::new(pad, map_y + minimap_sz + 6.0, minimap_sz, vitals_h);
            let bs: f32 = if vp_w < 360.0 { 44.0 } else { 50.0 };
            let gap: f32 = 8.0;
            let rx: f32 = vp_w - pad - bs;
            let by: f32 = vp_h - safe_bottom - 16.0 - bs;
            let btn_fire_rect: Rect = Rect::new(rx, by, bs, bs);
            let btn_car_rect: Rect = Rect::new(rx - bs - gap, by, bs, bs);
            let btn_jump_rect: Rect = Rect::new(rx, by - bs - gap, bs, bs);
            let sp_avail_w: f32 = (vp_w - (pad + minimap_sz + 14.0) - pad).max(120.0);
            let sp_w: f32 = Self::safe_clamp_f32(sp_avail_w, 128.0, 168.0);
            let sp_h: f32 = 82.0;
            let sp_x: f32 = vp_w - pad - sp_w;
            let sp_y: f32 = (btn_jump_rect.get_y() - 12.0 - sp_h).max(toast_y + 40.0);
            let speedo_rect: Rect = Rect::new(sp_x, sp_y, sp_w, sp_h);
            return GameplayHudLayout {
                pause_rect,
                fps_rect,
                status_rect,
                toast_bounds,
                mission_bounds,
                minimap_rect,
                vitals_rect,
                joystick_center: [joy_cx, joy_cy],
                joystick_radius: joy_r,
                joystick_bounds,
                btn_fire_rect,
                btn_car_rect,
                btn_jump_rect,
                speedo_rect,
                compact_status: true,
                compact_fps: true,
            };
        }
        let status_w: f32 = 248.0;
        let status_h: f32 = 148.0;
        let status_rect: Rect = Rect::new(vp_w - pad - status_w, top_y, status_w, status_h);
        let fps_max_w: f32 = (status_rect.get_x() - (pad + 46.0) - 12.0).max(120.0);
        let fps_pref: f32 = if has_active_cheats { 250.0 } else { 196.0 };
        let fps_rect: Rect = Rect::new(pad + 46.0, top_y, fps_pref.min(fps_max_w), 24.0);
        let lane_left: f32 = pad;
        let lane_right: f32 = (status_rect.get_x() - 12.0).max(lane_left + 140.0);
        let lane_w: f32 = (lane_right - lane_left).min(480.0);
        let lane_x: f32 = lane_left + ((lane_right - lane_left) - lane_w).max(0.0) * 0.5;
        let lane_y: f32 = pause_rect.get_y() + pause_rect.get_height() + 8.0;
        let toast_bounds: Rect = Rect::new(lane_x, lane_y, lane_w, 32.0);
        let mission_bounds: Rect = Rect::new(lane_x, lane_y, lane_w.min(420.0), 56.0);
        let joy_r: f32 = 42.0;
        let joy_cx: f32 = pad + joy_r + 6.0;
        let joy_cy: f32 = vp_h - safe_bottom - 14.0 - joy_r;
        let joystick_bounds: Rect =
            Rect::new(joy_cx - joy_r, joy_cy - joy_r, joy_r * 2.0, joy_r * 2.0);
        let minimap_sz: f32 = 104.0;
        let vitals_h: f32 = 30.0;
        let map_x: f32 = joy_cx + joy_r + 14.0;
        let map_y: f32 =
            (vp_h - safe_bottom - 12.0 - vitals_h - 6.0 - minimap_sz).max(top_y + 56.0);
        let minimap_rect: Rect = Rect::new(map_x, map_y, minimap_sz, minimap_sz);
        let vitals_rect: Rect = Rect::new(map_x, map_y + minimap_sz + 6.0, minimap_sz, vitals_h);
        let bs: f32 = 48.0;
        let gap: f32 = 8.0;
        let rx: f32 = vp_w - pad - bs;
        let by: f32 = vp_h - safe_bottom - 12.0 - bs;
        let btn_fire_rect: Rect = Rect::new(rx, by, bs, bs);
        let btn_car_rect: Rect = Rect::new(rx - bs - gap, by, bs, bs);
        let btn_jump_rect: Rect = Rect::new(rx, by - bs - gap, bs, bs);
        let sp_w: f32 = 156.0;
        let sp_h: f32 = 80.0;
        let sp_x: f32 = (btn_car_rect.get_x() - 12.0 - sp_w).max(map_x + minimap_sz + 12.0);
        let sp_y: f32 = vp_h - safe_bottom - 12.0 - sp_h;
        let speedo_rect: Rect = Rect::new(sp_x, sp_y, sp_w, sp_h);
        GameplayHudLayout {
            pause_rect,
            fps_rect,
            status_rect,
            toast_bounds,
            mission_bounds,
            minimap_rect,
            vitals_rect,
            joystick_center: [joy_cx, joy_cy],
            joystick_radius: joy_r,
            joystick_bounds,
            btn_fire_rect,
            btn_car_rect,
            btn_jump_rect,
            speedo_rect,
            compact_status: true,
            compact_fps: false,
        }
    }

    /// Computes shared responsive bounds `(x, y, w, h, rows_y, row_pitch)` for the Pause Menu modal.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32, f32, f32)` - Modal `(mx, my, mw, mh, rows_y, row_pitch)`.
    pub fn pause_modal_metrics(vp_w: f32, vp_h: f32) -> (f32, f32, f32, f32, f32, f32) {
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 220.0, 440.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 240.0, 434.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        let header_h: f32 = if mh < 360.0 { 44.0 } else { 62.0 };
        let footer_h: f32 = if mh < 360.0 { 26.0 } else { 36.0 };
        let row_pitch: f32 = ((mh - header_h - footer_h) / 7.0).clamp(24.0, 48.0);
        (mx, my, mw, mh, my + header_h, row_pitch)
    }

    /// Computes shared responsive bounds `(x, y, w, h, rows_y, row_pitch)` for the Settings modal.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32, f32, f32)` - Modal `(mx, my, mw, mh, rows_y, row_pitch)`.
    pub fn settings_modal_metrics(vp_w: f32, vp_h: f32) -> (f32, f32, f32, f32, f32, f32) {
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 240.0, 540.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 260.0, 436.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        let header_h: f32 = if mh < 360.0 { 42.0 } else { 56.0 };
        let footer_h: f32 = if mh < 360.0 { 26.0 } else { 38.0 };
        let row_pitch: f32 =
            ((mh - header_h - footer_h) / SETTINGS_ROW_COUNT as f32).clamp(20.0, 33.0);
        (mx, my, mw, mh, my + header_h, row_pitch)
    }

    /// Computes shared responsive bounds `(x, y, w, h, rows_y, row_pitch)` for the Save Slots modal.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32, f32, f32)` - Modal `(mx, my, mw, mh, rows_y, row_pitch)`.
    pub fn save_slots_modal_metrics(vp_w: f32, vp_h: f32) -> (f32, f32, f32, f32, f32, f32) {
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 240.0, 560.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 240.0, 380.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        let header_h: f32 = if mh < 320.0 { 42.0 } else { 60.0 };
        let footer_h: f32 = if mh < 320.0 { 28.0 } else { 40.0 };
        let row_pitch: f32 =
            ((mh - header_h - footer_h) / SAVE_SLOT_COUNT as f32).clamp(42.0, 68.0);
        (mx, my, mw, mh, my + header_h, row_pitch)
    }

    /// Computes the shared dynamic layout bounds `(x, y, width, height, max_visible_rows)` for the Cheat Trainer panel.
    ///
    /// # Arguments
    ///
    /// - `f32` - Viewport width in logical points.
    /// - `f32` - Viewport height in logical points.
    /// - `f32` - Effective top safe-area inset in logical points.
    /// - `usize` - Number of items in the currently selected trainer tab.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32, usize)` - Panel `(x, y, w, h, max_vis)` geometry shared by draw and hit-test logic.
    pub fn trainer_panel_metrics(
        vp_w: f32,
        vp_h: f32,
        safe_top: f32,
        item_count: usize,
    ) -> (f32, f32, f32, f32, usize) {
        let tx: f32 = if vp_w < 540.0 { 12.0 } else { 22.0 };
        let tw: f32 = Self::fit_panel_width(vp_w, tx * 2.0, 220.0, 524.0);
        let ty: f32 = safe_top + if vp_h < 500.0 { 14.0 } else { 54.0 };
        let avail_h: f32 = (vp_h - ty - 16.0).max(180.0);
        let max_vis: usize = (((avail_h - 140.0).max(30.0) / 30.0) as usize).clamp(3, 12);
        let visible_rows: usize = item_count.clamp(1, max_vis);
        let th: f32 = (140.0 + visible_rows as f32 * 30.0).min(avail_h);
        (tx, ty, tw, th, max_vis)
    }

    /// Measures exact rendered logical text width using `euv`'s glyph advance metrics.
    ///
    /// # Arguments
    ///
    /// - `&str` - Text string to measure.
    /// - `f32` - Font size in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact rendered width in logical points.
    fn measure_text_width(text: &str, font_size: f32) -> f32 {
        let mut style: TextStyle = TextStyle::default();
        style.set_font_size(font_size);
        let mut width: f32 = 0.0;
        for ch in text.chars() {
            width += SystemFontInfo::measure_effective_glyph_advance_phys(ch, style, 1.0);
        }
        width
    }

    /// Computes a horizontally centered text origin inside `[box_x, box_x + box_w]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Container left X coordinate.
    /// - `f32` - Container width.
    /// - `&str` - Text string to center.
    /// - `f32` - Font size in logical points.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped centered X draw coordinate.
    fn centered_text_x(box_x: f32, box_w: f32, text: &str, font_size: f32) -> f32 {
        let est_w: f32 = Self::measure_text_width(text, font_size);
        (box_x + (box_w - est_w) * 0.5).max(box_x + 6.0)
    }

    /// Converts linear atmospheric RGB into a graded 8-bit `Color`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Input linear RGB triplet.
    /// - `PhotoFilter` - Active Photo Mode grading filter.
    /// - `u8` - Output alpha channel.
    ///
    /// # Returns
    ///
    /// - `Color` - Tonemapped 8-bit RGBA color.
    fn rgb_to_color(rgb: [f32; 3], filter: PhotoFilter, alpha: u8) -> Color {
        let g: [f32; 3] = filter.grade_rgb(rgb);
        let r: u8 = ((g[0] / (1.0 + g[0] * 0.65)).clamp(0.0, 1.0).powf(0.48) * 255.0) as u8;
        let gr: u8 = ((g[1] / (1.0 + g[1] * 0.65)).clamp(0.0, 1.0).powf(0.48) * 255.0) as u8;
        let b: u8 = ((g[2] / (1.0 + g[2] * 0.65)).clamp(0.0, 1.0).powf(0.48) * 255.0) as u8;
        Color::rgba(r, gr, b, alpha)
    }

    /// Draws an intentional Vice Coast coastal-metropolis software preview vista when hardware direct GPU 3D is inactive.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active 2D software render context.
    /// - `&CityWorld` - Generated city world providing skyline towers.
    /// - `CityRenderParams` - Active camera pose, diurnal clock, weather, and color grading state.
    pub fn draw_software_viewport_preview(
        ctx: &mut GameRenderContext<'_>,
        city: &CityWorld,
        params: CityRenderParams,
    ) {
        let w: f32 = params.get_vp_w();
        let h: f32 = params.get_vp_h();
        let filter: PhotoFilter = params.get_photo_filter();
        let atmo: AtmosphereParams = compute_atmosphere(
            params.get_time_of_day(),
            params.get_weather(),
            params.get_lightning_flash(),
        );
        let fwd: [f32; 3] = params.get_camera().get_forward();
        let cam_yaw: f32 = fwd[0].atan2(fwd[2]);
        let horizon_y: f32 = (h * 0.56 + fwd[1] * h * 0.22).clamp(h * 0.38, h * 0.68);
        let zenith: [f32; 3] = atmo.get_sky_zenith();
        let horizon: [f32; 3] = atmo.get_sky_horizon();
        let bands: usize = 36;
        let band_h: f32 = (horizon_y / bands as f32) + 1.0;
        for i in 0..bands {
            let t: f32 = (i as f32 / (bands - 1) as f32).powf(1.25);
            let rgb: [f32; 3] = [
                zenith[0] + (horizon[0] - zenith[0]) * t,
                zenith[1] + (horizon[1] - zenith[1]) * t,
                zenith[2] + (horizon[2] - zenith[2]) * t,
            ];
            ctx.fill_rect(
                Rect::new(0.0, i as f32 * (horizon_y / bands as f32), w, band_h),
                Self::rgb_to_color(rgb, filter, 255),
            );
        }
        let sun_x: f32 = (w * 0.68 + (cam_yaw * 0.35).sin() * w * 0.14).clamp(w * 0.28, w * 0.84);
        let sun_y: f32 = Self::safe_clamp_f32(horizon_y - h * 0.14, 56.0, horizon_y - 36.0);
        let sun_glow: [f32; 3] = [
            (horizon[0] * 1.35 + 0.25).min(2.2),
            (horizon[1] * 1.15 + 0.12).min(1.8),
            (horizon[2] * 0.85 + 0.08).min(1.5),
        ];
        for ring in 0..4_usize {
            let rad: f32 = 112.0 - ring as f32 * 22.0;
            let alpha: u8 = 26 + ring as u8 * 24;
            ctx.fill_rect(
                Rect::new(sun_x - rad, sun_y - rad * 0.68, rad * 2.0, rad * 1.36),
                Self::rgb_to_color(sun_glow, filter, alpha),
            );
        }
        ctx.fill_rect(
            Rect::new(sun_x - 32.0, sun_y - 32.0, 64.0, 64.0),
            Color::rgba(255, 224, 142, 232),
        );
        ctx.fill_rect(
            Rect::new(sun_x - 24.0, sun_y - 24.0, 48.0, 48.0),
            Color::rgba(255, 244, 214, 248),
        );
        let ocean_bottom: f32 = h * 0.77;
        let ocean_bands: usize = 16;
        let ocean_h: f32 = ocean_bottom - horizon_y;
        for i in 0..ocean_bands {
            let t: f32 = i as f32 / (ocean_bands - 1) as f32;
            let rgb: [f32; 3] = [
                horizon[0] * (0.28 - t * 0.18) + 0.02,
                horizon[1] * (0.34 - t * 0.14) + 0.08,
                horizon[2] * (0.48 - t * 0.16) + 0.18,
            ];
            ctx.fill_rect(
                Rect::new(
                    0.0,
                    horizon_y + t * ocean_h,
                    w,
                    (ocean_h / ocean_bands as f32) + 1.5,
                ),
                Self::rgb_to_color(rgb, filter, 255),
            );
        }
        for s in 0..14_usize {
            let t: f32 = s as f32 / 14.0;
            let ry: f32 = horizon_y + 4.0 + t * (ocean_h - 10.0);
            let rw: f32 = (140.0 * (1.0 - t * 0.55)).max(24.0);
            let drift: f32 = (params.get_anim_time() * 1.4 + s as f32 * 0.9).sin() * 12.0;
            ctx.fill_rect(
                Rect::new(sun_x - rw * 0.5 + drift, ry, rw, 2.5),
                Color::rgba(255, 206, 128, (150.0 * (1.0 - t * 0.5)) as u8),
            );
        }
        let bldgs: &[BuildingInstance] = city.get_buildings().as_slice();
        let tower_count: usize = 26;
        for i in 0..tower_count {
            let b_idx: usize = (i * 7) % bldgs.len().max(1);
            let scale_h: f32 = bldgs
                .get(b_idx)
                .map(|b: &BuildingInstance| b.get_scale()[1])
                .unwrap_or(28.0);
            let tx: f32 = (i as f32 / tower_count as f32) * w - 8.0;
            let tw: f32 = (w / tower_count as f32) * (0.76 + ((i * 5) % 4) as f32 * 0.08);
            let th: f32 = (44.0 + scale_h * 2.25 + ((i * 11) % 5) as f32 * 18.0).clamp(48.0, 240.0);
            let top_y: f32 = horizon_y - th + 6.0;
            let body_col: Color = if i.is_multiple_of(3) {
                Color::rgba(18, 22, 44, 242)
            } else {
                Color::rgba(24, 28, 56, 236)
            };
            ctx.fill_rect(Rect::new(tx, top_y, tw, th), body_col);
            let crown_col: Color = match i % 3 {
                0 => Color::rgba(255, 62, 184, 210),
                1 => Color::rgba(62, 236, 255, 205),
                _ => Color::rgba(255, 208, 72, 195),
            };
            ctx.fill_rect(Rect::new(tx + 2.0, top_y, tw - 4.0, 3.0), crown_col);
            let win_rows: usize = ((th - 18.0) / 14.0).clamp(2.0, 12.0) as usize;
            let win_cols: usize = ((tw - 10.0) / 10.0).clamp(2.0, 5.0) as usize;
            for r in 0..win_rows {
                for c in 0..win_cols {
                    if (i + r * 3 + c * 5).is_multiple_of(2) {
                        let wx: f32 = tx + 6.0 + c as f32 * 9.5;
                        let wy: f32 = top_y + 10.0 + r as f32 * 13.0;
                        let wcol: Color = if (i + r + c).is_multiple_of(4) {
                            Color::rgba(92, 236, 255, 160)
                        } else {
                            Color::rgba(255, 224, 148, 165)
                        };
                        ctx.fill_rect(Rect::new(wx, wy, 5.0, 6.0), wcol);
                    }
                }
            }
        }
        ctx.fill_rect(
            Rect::new(0.0, ocean_bottom, w, h - ocean_bottom),
            Color::rgba(22, 24, 38, 255),
        );
        ctx.fill_rect(
            Rect::new(0.0, ocean_bottom, w, 4.0),
            Color::rgba(255, 72, 192, 215),
        );
        ctx.fill_rect(
            Rect::new(0.0, ocean_bottom + 4.0, w, 3.0),
            Color::rgba(64, 238, 255, 185),
        );
        let road_mid_y: f32 = ocean_bottom + (h - ocean_bottom) * 0.48;
        for d in 0..18_usize {
            let dx: f32 = d as f32 * (w / 18.0) + 12.0;
            ctx.fill_rect(
                Rect::new(dx, road_mid_y, 38.0, 4.0),
                Color::rgba(255, 206, 72, 190),
            );
        }
        for p_idx in 0..7_usize {
            let px: f32 = w * (0.52 + p_idx as f32 * 0.072);
            let trunk_h: f32 = 88.0 + (p_idx % 3) as f32 * 24.0;
            let base_y: f32 = ocean_bottom + 6.0;
            let top_y: f32 = base_y - trunk_h;
            ctx.fill_rect(
                Rect::new(px - 3.0, top_y, 6.0, trunk_h),
                Color::rgba(14, 16, 30, 238),
            );
            ctx.fill_rect(
                Rect::new(px - 28.0, top_y - 6.0, 56.0, 7.0),
                Color::rgba(18, 28, 44, 235),
            );
            ctx.fill_rect(
                Rect::new(px - 22.0, top_y - 12.0, 44.0, 6.0),
                Color::rgba(22, 34, 52, 232),
            );
            ctx.fill_rect(
                Rect::new(px - 32.0, top_y + 1.0, 22.0, 5.0),
                Color::rgba(16, 26, 42, 228),
            );
            ctx.fill_rect(
                Rect::new(px + 10.0, top_y + 1.0, 22.0, 5.0),
                Color::rgba(16, 26, 42, 228),
            );
        }
    }

    /// Draws a crisp 5-point geometric GTA Wanted star centered at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `f32` - Star center X coordinate.
    /// - `f32` - Star center Y coordinate.
    /// - `Color` - Star fill color.
    fn draw_star_icon(ctx: &mut GameRenderContext<'_>, cx: f32, cy: f32, col: Color) {
        ctx.fill_rect(Rect::new(cx - 1.5, cy - 8.0, 3.0, 4.0), col);
        ctx.fill_rect(Rect::new(cx - 2.5, cy - 5.0, 5.0, 3.0), col);
        ctx.fill_rect(Rect::new(cx - 8.0, cy - 2.5, 16.0, 3.0), col);
        ctx.fill_rect(Rect::new(cx - 6.0, cy + 0.0, 12.0, 2.5), col);
        ctx.fill_rect(Rect::new(cx - 4.0, cy + 2.0, 8.0, 2.5), col);
        ctx.fill_rect(Rect::new(cx - 5.5, cy + 4.0, 4.0, 2.5), col);
        ctx.fill_rect(Rect::new(cx - 6.5, cy + 6.0, 3.0, 2.0), col);
        ctx.fill_rect(Rect::new(cx + 1.5, cy + 4.0, 4.0, 2.5), col);
        ctx.fill_rect(Rect::new(cx + 3.5, cy + 6.0, 3.0, 2.0), col);
    }

    /// Renders the active UI screen (Title Lobby, Pause Menu, Modals, Cheat Trainer, Photo Mode, or Diegetic HUD).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active 2D/3D render context.
    /// - `&CityWorld` - City road grid and service markers.
    /// - `&VehicleSystem` - Active vehicles for radar blips and speedometer.
    /// - `&NpcSystem` - Active NPCs, police, and bounties.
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
        if snap.get_photo().get_active() && snap.get_phase() == GamePhase::Playing {
            if !snap.get_photo().get_hide_hud() {
                Self::draw_photo_mode_hud(ctx, snap, w, h);
            }
            return;
        }
        match snap.get_phase() {
            GamePhase::Lobby => {
                Self::draw_lobby(ctx, snap, w, h);
                Self::draw_active_modal(ctx, combat, snap, w, h);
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
        let hud_layout: GameplayHudLayout = Self::gameplay_hud_layout(
            w,
            h,
            snap.get_safe_top(),
            snap.get_safe_bottom(),
            snap.get_touch_active(),
            snap.get_active_cheats_count() > 0,
        );
        Self::draw_minimap(ctx, city, vehicles, npcs, snap, hud_layout);
        Self::draw_top_right_panel(ctx, combat, snap, hud_layout);
        if snap.get_settings().get_show_fps() && !snap.get_show_debug() {
            Self::draw_compact_fps_badge(ctx, snap, hud_layout);
        }
        if let Some(v_idx) = snap.get_active_vehicle()
            && let Some(v) = vehicles.get_vehicles().get(v_idx)
        {
            Self::draw_speedometer(ctx, v, hud_layout);
        }
        if let Some(mission) = snap.get_active_mission() {
            Self::draw_mission_banner(ctx, mission, hud_layout.get_mission_bounds());
        }
        if snap.get_profile().get_busted_progress() > 0.05 {
            let tb: Rect = hud_layout.get_toast_bounds();
            let bw: f32 = tb.get_width().min(360.0);
            let bx: f32 = tb.get_x() + (tb.get_width() - bw) * 0.5;
            let by: f32 = tb.get_y()
                + if snap.get_active_mission().is_some() {
                    64.0
                } else {
                    40.0
                };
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
            && snap.get_active_modal() == MenuModal::None
            && !snap.get_trainer_open()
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
        if !snap.get_prompt_text().is_empty()
            && snap.get_phase() == GamePhase::Playing
            && snap.get_active_modal() == MenuModal::None
        {
            let pw: f32 = Self::fit_panel_width(w, 24.0, 180.0, 380.0);
            let px: f32 = (w - pw) * 0.5;
            let py: f32 = h - 94.0 - snap.get_safe_bottom();
            ctx.fill_rect(
                Rect::new(px - 1.0, py - 1.0, pw + 2.0, 32.0),
                Color::rgba(62, 245, 255, 160),
            );
            ctx.fill_rect(Rect::new(px, py, pw, 30.0), Color::rgba(14, 18, 34, 224));
            let prompt_sz: f32 = Self::fit_text_size(snap.get_prompt_text(), pw - 24.0, 13.5, 9.5);
            let prompt_x: f32 = Self::centered_text_x(px, pw, snap.get_prompt_text(), prompt_sz);
            ctx.draw_text(
                Point::new(prompt_x, py + 7.0),
                snap.get_prompt_text().clone(),
                prompt_sz,
                Color::rgba(62, 245, 255, 255),
            );
        }
        if !snap.get_achievement_banner().is_empty() {
            let aw: f32 = Self::fit_panel_width(w, 24.0, 200.0, 440.0);
            let ax: f32 = (w - aw) * 0.5;
            let ay: f32 = snap.get_safe_top() + 18.0;
            ctx.fill_rect(
                Rect::new(ax - 2.0, ay - 2.0, aw + 4.0, 46.0),
                Color::rgba(255, 208, 64, 240),
            );
            ctx.fill_rect(Rect::new(ax, ay, aw, 42.0), Color::rgba(22, 16, 36, 244));
            ctx.draw_text(
                Point::new(ax + 16.0, ay + 12.0),
                snap.get_achievement_banner().clone(),
                14.0,
                Color::rgba(255, 224, 92, 255),
            );
        }
        if !snap.get_toast_text().is_empty() {
            let tb: Rect = hud_layout.get_toast_bounds();
            let max_tw: f32 = tb.get_width().max(120.0);
            let pref_sz: f32 = if w < 480.0 { 11.5 } else { 13.0 };
            let font_sz: f32 =
                Self::fit_text_size(snap.get_toast_text(), max_tw - 24.0, pref_sz, 8.5);
            let text_w: f32 = Self::measure_text_width(snap.get_toast_text(), font_sz) + 28.0;
            let tw: f32 = Self::safe_clamp_f32(text_w, 160.0, max_tw);
            let tx: f32 = tb.get_x() + (tb.get_width() - tw) * 0.5;
            let ty: f32 = if snap.get_trainer_open() {
                h - 92.0 - snap.get_safe_bottom()
            } else if snap.get_active_mission().is_some() && snap.get_touch_active() {
                hud_layout.get_mission_bounds().get_y() + 62.0
            } else {
                tb.get_y()
            };
            ctx.fill_rect(
                Rect::new(tx - 1.0, ty - 1.0, tw + 2.0, 34.0),
                Color::rgba(255, 214, 82, 110),
            );
            ctx.fill_rect(Rect::new(tx, ty, tw, 32.0), Color::rgba(14, 12, 30, 234));
            let text_x: f32 = Self::centered_text_x(tx, tw, snap.get_toast_text(), font_sz);
            ctx.draw_text(
                Point::new(text_x, ty + 8.0),
                snap.get_toast_text().clone(),
                font_sz,
                Color::rgba(255, 214, 82, 255),
            );
        }
        if !snap.get_pointer_locked()
            && !snap.get_touch_active()
            && !snap.get_console_open()
            && !snap.get_trainer_open()
            && snap.get_active_modal() == MenuModal::None
            && snap.get_phase() == GamePhase::Playing
        {
            let max_bw: f32 = (w - 24.0).max(120.0);
            let pref_hint: f32 = if w < 520.0 { 10.5 } else { 12.0 };
            let hint_sz: f32 =
                Self::fit_text_size(HUD_CLICK_TO_LOCK, max_bw - 24.0, pref_hint, 8.0);
            let bw: f32 = Self::safe_clamp_f32(
                Self::measure_text_width(HUD_CLICK_TO_LOCK, hint_sz) + 32.0,
                160.0,
                max_bw,
            );
            let bx: f32 = (w - bw) * 0.5;
            let bot_pad: f32 = snap.get_safe_bottom();
            ctx.fill_rect(
                Rect::new(bx, h - 42.0 - bot_pad, bw, 28.0),
                Color::rgba(12, 16, 28, 216),
            );
            let hint_x: f32 = Self::centered_text_x(bx, bw, HUD_CLICK_TO_LOCK, hint_sz);
            ctx.draw_text(
                Point::new(hint_x, h - 35.0 - bot_pad),
                HUD_CLICK_TO_LOCK.to_string(),
                hint_sz,
                Color::rgba(236, 240, 250, 242),
            );
        }
        if snap.get_show_debug() {
            Self::draw_debug_telemetry(ctx, snap);
        }
        if snap.get_console_open() {
            Self::draw_console(ctx, snap);
        }
        if snap.get_trainer_open() {
            Self::draw_cheat_trainer(ctx, snap, w, h);
        }
        if snap.get_phase() == GamePhase::Paused && snap.get_active_modal() == MenuModal::None {
            Self::draw_pause_menu(ctx, snap, w, h);
        }
        Self::draw_active_modal(ctx, combat, snap, w, h);
        if snap.get_touch_active()
            && snap.get_phase() == GamePhase::Playing
            && !snap.get_console_open()
            && !snap.get_trainer_open()
            && snap.get_active_modal() == MenuModal::None
        {
            Self::draw_touch_controls(ctx, snap, hud_layout);
        }
    }

    /// Dispatches the currently active Steam modal overlay or radial weapon wheel.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CombatSystem` - Combat inventory for the Weapon Wheel.
    /// - `&HudSnapshot` - Current frame HUD state.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_active_modal(
        ctx: &mut GameRenderContext<'_>,
        combat: &CombatSystem,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        match snap.get_active_modal() {
            MenuModal::None => {}
            MenuModal::Settings => Self::draw_settings_modal(ctx, snap, vp_w, vp_h),
            MenuModal::SaveSlots => Self::draw_save_slots_modal(ctx, snap, vp_w, vp_h),
            MenuModal::Achievements => Self::draw_achievements_modal(ctx, snap, vp_w, vp_h),
            MenuModal::Controls => Self::draw_help_modal(ctx, vp_w, vp_h),
            MenuModal::WeaponWheel => Self::draw_weapon_wheel(ctx, combat, vp_w, vp_h),
        }
    }

    /// Draws a crisp unobtrusive top-left FPS and quality preset badge without overlapping the status panel.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state.
    /// - `GameplayHudLayout` - Precomputed non-overlapping HUD layout rectangles.
    fn draw_compact_fps_badge(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        layout: GameplayHudLayout,
    ) {
        let rect: Rect = layout.get_fps_rect();
        let label: String = if layout.get_compact_fps() {
            format!(
                "{:.0} FPS | {}",
                snap.get_fps(),
                snap.get_settings().get_quality().name()
            )
        } else {
            let cheat_tag: String = if snap.get_active_cheats_count() > 0 {
                format!("  |  CHEATS: {}", snap.get_active_cheats_count())
            } else {
                String::new()
            };
            format!(
                "{:.0} FPS  |  {}  |  {}{}",
                snap.get_fps(),
                snap.get_settings().get_quality().name(),
                snap.get_camera_mode().name(),
                cheat_tag
            )
        };
        let font_sz: f32 = Self::fit_text_size(
            &label,
            (rect.get_width() - 14.0).max(40.0),
            if layout.get_compact_fps() { 10.5 } else { 11.5 },
            8.5,
        );
        ctx.fill_rect(rect, Color::rgba(10, 14, 28, 206));
        ctx.draw_text(
            Point::new(
                rect.get_x() + 8.0,
                rect.get_y() + (rect.get_height() - font_sz) * 0.5 - 1.0,
            ),
            label,
            font_sz,
            Color::rgba(116, 245, 178, 248),
        );
    }

    /// Draws the always-visible virtual movement joystick, pause button, and mobile action buttons.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state snapshot.
    /// - `GameplayHudLayout` - Precomputed non-overlapping HUD layout rectangles.
    fn draw_touch_controls(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        layout: GameplayHudLayout,
    ) {
        let pause_r: Rect = layout.get_pause_rect();
        ctx.fill_rect(pause_r, Color::rgba(14, 18, 34, 214));
        let pause_tx: f32 = Self::centered_text_x(
            pause_r.get_x(),
            pause_r.get_width(),
            TOUCH_LABEL_PAUSE,
            14.0,
        );
        ctx.draw_text(
            Point::new(pause_tx, pause_r.get_y() + 10.0),
            TOUCH_LABEL_PAUSE.to_string(),
            14.0,
            Color::rgba(240, 245, 255, 245),
        );
        let btns: [(Rect, &str, Color); 3] = [
            (
                layout.get_btn_fire_rect(),
                if snap.get_active_vehicle().is_some() {
                    TOUCH_LABEL_BRAKE
                } else {
                    TOUCH_LABEL_FIRE
                },
                Color::rgba(235, 62, 118, 214),
            ),
            (
                layout.get_btn_car_rect(),
                TOUCH_LABEL_CAR,
                Color::rgba(46, 178, 128, 214),
            ),
            (
                layout.get_btn_jump_rect(),
                if snap.get_active_vehicle().is_some() {
                    TOUCH_LABEL_FIRE
                } else {
                    TOUCH_LABEL_JUMP
                },
                Color::rgba(52, 134, 212, 214),
            ),
        ];
        for (rect, label, bg) in btns {
            ctx.fill_rect(rect, bg);
            let lbl_x: f32 = Self::centered_text_x(rect.get_x(), rect.get_width(), label, 11.5);
            ctx.draw_text(
                Point::new(lbl_x, rect.get_y() + (rect.get_height() - 12.0) * 0.5),
                label.to_string(),
                11.5,
                Color::rgba(255, 255, 255, 250),
            );
        }
        let rad: f32 = layout.get_joystick_radius();
        let [rest_x, rest_y]: [f32; 2] = layout.get_joystick_center();
        if rad > 4.0 {
            let (ox, oy, vx, vy, active): (f32, f32, f32, f32, bool) =
                if snap.get_touch_move_active() {
                    let [ax, ay]: [f32; 2] = snap.get_touch_move_origin();
                    let [mvx, mvy]: [f32; 2] = snap.get_touch_move_vec();
                    (ax, ay, mvx, mvy, true)
                } else {
                    (rest_x, rest_y, 0.0, 0.0, false)
                };
            let outer_col: Color = if active {
                Color::rgba(72, 238, 255, 86)
            } else {
                Color::rgba(240, 246, 255, 42)
            };
            let inner_col: Color = if active {
                Color::rgba(255, 255, 255, 168)
            } else {
                Color::rgba(240, 246, 255, 118)
            };
            ctx.fill_circle(Point::new(ox, oy), rad, Color::rgba(12, 18, 34, 136));
            ctx.fill_circle(Point::new(ox, oy), rad - 3.0, outer_col);
            ctx.fill_rect(
                Rect::new(ox - 1.0, oy - rad + 8.0, 2.0, 6.0),
                Color::rgba(240, 248, 255, 148),
            );
            ctx.fill_rect(
                Rect::new(ox - 1.0, oy + rad - 14.0, 2.0, 6.0),
                Color::rgba(240, 248, 255, 148),
            );
            ctx.fill_rect(
                Rect::new(ox - rad + 8.0, oy - 1.0, 6.0, 2.0),
                Color::rgba(240, 248, 255, 148),
            );
            ctx.fill_rect(
                Rect::new(ox + rad - 14.0, oy - 1.0, 6.0, 2.0),
                Color::rgba(240, 248, 255, 148),
            );
            ctx.fill_circle(
                Point::new(ox + vx * rad * 0.68, oy + vy * rad * 0.68),
                rad * 0.42,
                inner_col,
            );
            if !active {
                let move_x: f32 = Self::centered_text_x(ox - rad, rad * 2.0, TOUCH_LABEL_MOVE, 9.0);
                ctx.draw_text(
                    Point::new(move_x, oy - 5.0),
                    TOUCH_LABEL_MOVE.to_string(),
                    9.0,
                    Color::rgba(14, 18, 34, 224),
                );
            }
        }
    }

    /// Draws the Steam-ready Vice Coast Main Title & Lobby screen over the live 3D city flyover.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current lobby selections and save metadata.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_lobby(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot, vp_w: f32, vp_h: f32) {
        let touch: bool = snap.get_touch_active();
        let layout: LobbyLayout = Self::lobby_layout(
            vp_w,
            vp_h,
            snap.get_safe_top(),
            snap.get_safe_bottom(),
            snap.get_has_continue_save(),
            touch,
        );
        let card: Rect = layout.get_card_rect();
        let px: f32 = card.get_x();
        let py: f32 = card.get_y();
        let pw: f32 = card.get_width();
        let ph: f32 = card.get_height();
        let prot: Protagonist = snap.get_profile().get_protagonist();
        let accent: Color = prot.accent_color();
        ctx.fill_rect(
            Rect::new(px - 2.0, py - 2.0, pw + 4.0, ph + 4.0),
            Color::rgba(255, 62, 184, 215),
        );
        ctx.fill_rect(card, Color::rgba(10, 14, 28, 232));
        let [title_x, title_y]: [f32; 2] = layout.get_title_pos();
        let title_max_w: f32 = (pw - (title_x - px) * 2.0).max(120.0);
        let title_sz: f32 =
            Self::fit_text_size(LOBBY_TITLE, title_max_w, layout.get_title_size(), 15.0);
        ctx.draw_text(
            Point::new(title_x, title_y),
            LOBBY_TITLE.to_string(),
            title_sz,
            Color::rgba(255, 255, 255, 255),
        );
        let [sub_x, sub_y]: [f32; 2] = layout.get_subtitle_pos();
        let sub_sz: f32 =
            Self::fit_text_size(LOBBY_SUBTITLE, title_max_w, layout.get_subtitle_size(), 7.5);
        ctx.draw_text(
            Point::new(sub_x, sub_y),
            LOBBY_SUBTITLE.to_string(),
            sub_sz,
            Color::rgba(72, 238, 255, 240),
        );
        if let Some(cont_r) = layout.get_continue_rect() {
            let cont_lbl: &str = if touch {
                LOBBY_BTN_CONTINUE_MOBILE
            } else {
                LOBBY_BTN_CONTINUE
            };
            ctx.fill_rect(cont_r, Color::rgba(255, 206, 62, 245));
            let cont_sz: f32 = Self::fit_text_size(
                cont_lbl,
                (cont_r.get_width() - 16.0).max(60.0),
                if layout.get_compact_height() {
                    12.5
                } else {
                    15.0
                },
                9.0,
            );
            let cont_x: f32 =
                Self::centered_text_x(cont_r.get_x(), cont_r.get_width(), cont_lbl, cont_sz);
            ctx.draw_text(
                Point::new(
                    cont_x,
                    cont_r.get_y() + (cont_r.get_height() - cont_sz) * 0.5 - 1.0,
                ),
                cont_lbl.to_string(),
                cont_sz,
                Color::rgba(12, 14, 22, 255),
            );
        }
        let play_r: Rect = layout.get_play_rect();
        let play_lbl: &str = if touch {
            LOBBY_BTN_PLAY_MOBILE
        } else {
            LOBBY_BTN_PLAY
        };
        ctx.fill_rect(play_r, accent);
        let play_sz: f32 = Self::fit_text_size(
            play_lbl,
            (play_r.get_width() - 16.0).max(60.0),
            if layout.get_compact_height() {
                13.0
            } else {
                15.0
            },
            9.5,
        );
        let play_x: f32 =
            Self::centered_text_x(play_r.get_x(), play_r.get_width(), play_lbl, play_sz);
        ctx.draw_text(
            Point::new(
                play_x,
                play_r.get_y() + (play_r.get_height() - play_sz) * 0.5 - 1.0,
            ),
            play_lbl.to_string(),
            play_sz,
            Color::rgba(10, 14, 24, 255),
        );
        let prot_r: Rect = layout.get_protagonist_rect();
        let char_hint: &str = if touch {
            LOBBY_HINT_CHAR_MOBILE
        } else {
            LOBBY_HINT_CHAR
        };
        ctx.fill_rect(prot_r, Color::rgba(20, 28, 48, 228));
        let prot_h: f32 = prot_r.get_height();
        let hint_sz: f32 =
            Self::fit_text_size(char_hint, (prot_r.get_width() - 20.0).max(60.0), 9.5, 7.5);
        ctx.draw_text(
            Point::new(prot_r.get_x() + 10.0, prot_r.get_y() + prot_h * 0.09),
            char_hint.to_string(),
            hint_sz,
            Color::rgba(182, 198, 226, 230),
        );
        ctx.draw_text(
            Point::new(prot_r.get_x() + 10.0, prot_r.get_y() + prot_h * 0.30),
            prot.name().to_string(),
            if layout.get_compact_height() {
                14.0
            } else {
                17.0
            },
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
        let ab_sz: f32 =
            Self::fit_text_size(&ab_line, (prot_r.get_width() - 20.0).max(60.0), 10.0, 8.0);
        ctx.draw_text(
            Point::new(prot_r.get_x() + 10.0, prot_r.get_y() + prot_h * 0.66),
            ab_line,
            ab_sz,
            Color::rgba(232, 238, 250, 235),
        );
        let dist_r: Rect = layout.get_district_rect();
        let dist_hint: &str = if touch {
            LOBBY_HINT_DISTRICT_MOBILE
        } else {
            LOBBY_HINT_DISTRICT
        };
        ctx.fill_rect(dist_r, Color::rgba(20, 28, 48, 228));
        let dh_sz: f32 =
            Self::fit_text_size(dist_hint, (dist_r.get_width() - 16.0).max(50.0), 9.5, 7.5);
        ctx.draw_text(
            Point::new(dist_r.get_x() + 10.0, dist_r.get_y() + 6.0),
            dist_hint.to_string(),
            dh_sz,
            Color::rgba(182, 198, 226, 230),
        );
        let dist_name: &str = snap.get_start_district().name();
        let dn_sz: f32 = Self::fit_text_size(
            dist_name,
            (dist_r.get_width() - 16.0).max(50.0),
            if layout.get_side_by_side_selectors() {
                13.5
            } else {
                16.0
            },
            10.0,
        );
        ctx.draw_text(
            Point::new(
                dist_r.get_x() + 10.0,
                dist_r.get_y() + dist_r.get_height() * 0.44,
            ),
            dist_name.to_string(),
            dn_sz,
            Color::rgba(255, 214, 82, 255),
        );
        let wx_r: Rect = layout.get_weather_rect();
        let wx_hint: &str = if touch {
            LOBBY_HINT_WEATHER_MOBILE
        } else {
            LOBBY_HINT_WEATHER
        };
        ctx.fill_rect(wx_r, Color::rgba(20, 28, 48, 228));
        let wh_sz: f32 =
            Self::fit_text_size(wx_hint, (wx_r.get_width() - 16.0).max(50.0), 9.5, 7.5);
        ctx.draw_text(
            Point::new(wx_r.get_x() + 10.0, wx_r.get_y() + 6.0),
            wx_hint.to_string(),
            wh_sz,
            Color::rgba(182, 198, 226, 230),
        );
        let wx_name: &str = snap.get_weather().name();
        let wn_sz: f32 = Self::fit_text_size(
            wx_name,
            (wx_r.get_width() - 16.0).max(50.0),
            if layout.get_side_by_side_selectors() {
                13.5
            } else {
                16.0
            },
            10.0,
        );
        ctx.draw_text(
            Point::new(wx_r.get_x() + 10.0, wx_r.get_y() + wx_r.get_height() * 0.44),
            wx_name.to_string(),
            wn_sz,
            Color::rgba(82, 236, 255, 255),
        );
        let sub_btns: [&str; 3] = if touch {
            [
                LOBBY_BTN_SLOTS_MOBILE,
                LOBBY_BTN_SETTINGS_MOBILE,
                LOBBY_BTN_CONTROLS_MOBILE,
            ]
        } else {
            [LOBBY_BTN_SLOTS, LOBBY_BTN_SETTINGS, LOBBY_BTN_CONTROLS]
        };
        let sub_rects: [Rect; 3] = layout.get_sub_rects();
        for (i, label) in sub_btns.iter().enumerate() {
            let sr: Rect = sub_rects[i];
            ctx.fill_rect(sr, Color::rgba(32, 44, 74, 235));
            let s_sz: f32 =
                Self::fit_text_size(label, (sr.get_width() - 10.0).max(40.0), 10.5, 8.0);
            let lbl_x: f32 = Self::centered_text_x(sr.get_x(), sr.get_width(), label, s_sz);
            ctx.draw_text(
                Point::new(lbl_x, sr.get_y() + (sr.get_height() - s_sz) * 0.5 - 1.0),
                (*label).to_string(),
                s_sz,
                Color::rgba(238, 244, 255, 248),
            );
        }
        let foot_text: &str = if touch {
            LOBBY_FOOTER_MOBILE
        } else {
            LOBBY_FOOTER
        };
        let foot_r: Rect = layout.get_footer_rect();
        ctx.fill_rect(foot_r, Color::rgba(10, 14, 28, 224));
        let foot_sz: f32 =
            Self::fit_text_size(foot_text, (foot_r.get_width() - 16.0).max(60.0), 11.5, 8.0);
        let foot_tx: f32 =
            Self::centered_text_x(foot_r.get_x(), foot_r.get_width(), foot_text, foot_sz);
        ctx.draw_text(
            Point::new(
                foot_tx,
                foot_r.get_y() + (foot_r.get_height() - foot_sz) * 0.5 - 1.0,
            ),
            foot_text.to_string(),
            foot_sz,
            Color::rgba(232, 240, 252, 244),
        );
    }

    /// Draws the interactive Steam Pause Menu overlay (`Esc`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current state.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_pause_menu(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot, vp_w: f32, vp_h: f32) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 156));
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::pause_modal_metrics(vp_w, vp_h);
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(62, 235, 255, 230),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 18, 34, 244));
        let title_sz: f32 = Self::fit_text_size(PAUSE_TITLE, (mw - 40.0).max(80.0), 18.0, 12.0);
        ctx.draw_text(
            Point::new(mx + 20.0, my + 14.0),
            PAUSE_TITLE.to_string(),
            title_sz,
            Color::rgba(255, 255, 255, 255),
        );
        let rows: [(&str, Color); 7] = [
            (PAUSE_BTN_RESUME, Color::rgba(64, 224, 132, 245)),
            (PAUSE_BTN_SAVES, Color::rgba(34, 52, 86, 238)),
            (PAUSE_BTN_TRAINER, Color::rgba(116, 36, 118, 238)),
            (PAUSE_BTN_PHOTO, Color::rgba(34, 52, 86, 238)),
            (PAUSE_BTN_SETTINGS, Color::rgba(34, 52, 86, 238)),
            (PAUSE_BTN_ACHIEVEMENTS, Color::rgba(34, 52, 86, 238)),
            (PAUSE_BTN_LOBBY, Color::rgba(165, 38, 62, 238)),
        ];
        let btn_h: f32 = (row_pitch - 6.0).clamp(20.0, 38.0);
        for (i, (label, bg)) in rows.iter().enumerate() {
            let ry: f32 = rows_y + i as f32 * row_pitch;
            ctx.fill_rect(Rect::new(mx + 20.0, ry, mw - 40.0, btn_h), *bg);
            let txt_col: Color = if i == 0 {
                Color::rgba(10, 16, 22, 255)
            } else {
                Color::rgba(242, 248, 255, 255)
            };
            let r_sz: f32 = Self::fit_text_size(label, (mw - 60.0).max(80.0), 13.0, 9.5);
            ctx.draw_text(
                Point::new(mx + 32.0, ry + (btn_h - r_sz) * 0.5 - 1.0),
                (*label).to_string(),
                r_sz,
                txt_col,
            );
        }
        let info: String = format!(
            "{}  |  {}  |  {}  |  Ach {}/12",
            snap.get_profile().get_protagonist().name(),
            snap.get_district_name(),
            snap.get_weather().name(),
            AchievementId::count_unlocked(snap.get_achievements_mask())
        );
        let info_sz: f32 = Self::fit_text_size(&info, (mw - 40.0).max(80.0), 11.0, 8.0);
        ctx.draw_text(
            Point::new(mx + 20.0, my + mh - 20.0),
            info,
            info_sz,
            Color::rgba(196, 212, 236, 230),
        );
    }

    /// Draws the interactive 7-tab Built-In Cheat Trainer overlay (`HOME` / `~`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current Cheat Trainer tab, cursor, and item list.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_cheat_trainer(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        let items: &[CheatTrainerItem] = snap.get_trainer_items().as_slice();
        let (tx, ty, tw, th, max_vis): (f32, f32, f32, f32, usize) =
            Self::trainer_panel_metrics(vp_w, vp_h, snap.get_safe_top(), items.len());
        ctx.fill_rect(
            Rect::new(tx - 2.0, ty - 2.0, tw + 4.0, th + 4.0),
            Color::rgba(255, 62, 184, 236),
        );
        ctx.fill_rect(Rect::new(tx, ty, tw, th), Color::rgba(11, 14, 28, 242));
        ctx.draw_text(
            Point::new(tx + 16.0, ty + 14.0),
            TRAINER_TITLE.to_string(),
            17.0,
            Color::rgba(255, 92, 204, 255),
        );
        let badge: String = format!("ACTIVE: {}", snap.get_active_cheats_count());
        let badge_w: f32 = Self::measure_text_width(&badge, 12.0);
        ctx.draw_text(
            Point::new(tx + tw - 18.0 - badge_w, ty + 16.0),
            badge,
            12.0,
            Color::rgba(72, 248, 212, 255),
        );
        let tab_y: f32 = ty + 44.0;
        let tab_w: f32 = (tw - 32.0) / ALL_CHEAT_TABS.len() as f32;
        for (i, tab) in ALL_CHEAT_TABS.iter().enumerate() {
            let rx: f32 = tx + 16.0 + i as f32 * tab_w;
            let active: bool = *tab == snap.get_trainer_tab();
            let bg: Color = if active {
                Color::rgba(182, 26, 128, 244)
            } else {
                Color::rgba(24, 32, 56, 224)
            };
            ctx.fill_rect(Rect::new(rx, tab_y, tab_w - 3.0, 26.0), bg);
            let t_lbl: &str = tab.name();
            let t_x: f32 = Self::centered_text_x(rx, tab_w - 3.0, t_lbl, 9.5);
            ctx.draw_text(
                Point::new(t_x, tab_y + 7.0),
                t_lbl.to_string(),
                9.5,
                Color::rgba(250, 252, 255, 255),
            );
        }
        let list_y: f32 = tab_y + 36.0;
        let cursor: usize = snap.get_trainer_cursor();
        let scroll: usize = if cursor >= max_vis {
            cursor + 1 - max_vis
        } else {
            0
        };
        for (vis_i, item) in items.iter().skip(scroll).take(max_vis).enumerate() {
            let abs_i: usize = scroll + vis_i;
            let ry: f32 = list_y + vis_i as f32 * 30.0;
            let selected: bool = abs_i == cursor;
            let row_bg: Color = if selected {
                Color::rgba(46, 78, 128, 242)
            } else {
                Color::rgba(18, 24, 42, 220)
            };
            ctx.fill_rect(Rect::new(tx + 16.0, ry, tw - 32.0, 26.0), row_bg);
            ctx.draw_text(
                Point::new(tx + 24.0, ry + 6.0),
                item.get_label().to_string(),
                12.5,
                Color::rgba(244, 248, 255, 255),
            );
            let is_toggle: bool = item.get_action().is_toggle();
            let (status_txt, status_col): (&str, Color) = if is_toggle {
                if item.get_active() {
                    (TRAINER_BADGE_ON, Color::rgba(62, 245, 152, 255))
                } else if selected {
                    (TRAINER_BADGE_OFF, Color::rgba(228, 238, 252, 248))
                } else {
                    (TRAINER_BADGE_OFF, Color::rgba(164, 178, 202, 215))
                }
            } else {
                (TRAINER_BADGE_RUN, Color::rgba(72, 232, 255, 238))
            };
            let st_w: f32 = Self::measure_text_width(status_txt, 11.5);
            ctx.draw_text(
                Point::new(tx + tw - 24.0 - st_w, ry + 6.0),
                status_txt.to_string(),
                11.5,
                status_col,
            );
        }
        ctx.draw_text(
            Point::new(tx + 16.0, ty + th - 42.0),
            TRAINER_CODE_HINT.to_string(),
            9.5,
            Color::rgba(255, 216, 86, 238),
        );
        ctx.draw_text(
            Point::new(tx + 16.0, ty + th - 22.0),
            TRAINER_FOOTER.to_string(),
            10.0,
            Color::rgba(196, 212, 238, 236),
        );
    }

    /// Draws the full Graphics, Audio, Camera, and HUD Settings overlay.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current settings and row cursor.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_settings_modal(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 172));
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::settings_modal_metrics(vp_w, vp_h);
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(72, 238, 255, 235),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 16, 32, 246));
        let title_sz: f32 = Self::fit_text_size(SETTINGS_TITLE, (mw - 40.0).max(80.0), 17.0, 11.0);
        ctx.draw_text(
            Point::new(mx + 20.0, my + 14.0),
            SETTINGS_TITLE.to_string(),
            title_sz,
            Color::rgba(72, 238, 255, 255),
        );
        let st: GameSettings = snap.get_settings();
        let rows: [(&str, String); SETTINGS_ROW_COUNT] = [
            (SETTING_ROW_QUALITY, st.get_quality().name().to_string()),
            (SETTING_ROW_TONEMAP, st.get_tonemap().name().to_string()),
            (SETTING_ROW_FOV, format!("{:.0} deg", st.get_fov_deg())),
            (
                SETTING_ROW_SENS,
                format!("{:.2}x", st.get_mouse_sensitivity()),
            ),
            (
                SETTING_ROW_INVERT,
                if st.get_invert_y() {
                    VALUE_ON.to_string()
                } else {
                    VALUE_OFF.to_string()
                },
            ),
            (
                SETTING_ROW_MASTER,
                format!("{:.0}%", st.get_master_volume() * 100.0),
            ),
            (
                SETTING_ROW_SFX,
                format!("{:.0}%", st.get_sfx_volume() * 100.0),
            ),
            (
                SETTING_ROW_RADIO,
                format!("{:.0}%", st.get_radio_volume() * 100.0),
            ),
            (
                SETTING_ROW_MUTE,
                if st.get_muted() {
                    VALUE_ON.to_string()
                } else {
                    VALUE_OFF.to_string()
                },
            ),
            (
                SETTING_ROW_FPS,
                if st.get_show_fps() {
                    VALUE_ON.to_string()
                } else {
                    VALUE_OFF.to_string()
                },
            ),
        ];
        let row_h: f32 = (row_pitch - 4.0).clamp(16.0, 28.0);
        let row_font: f32 = if row_h < 22.0 { 10.5 } else { 12.5 };
        for (i, (name, val)) in rows.iter().enumerate() {
            let ry: f32 = rows_y + i as f32 * row_pitch;
            let sel: bool = i == snap.get_settings_cursor();
            let bg: Color = if sel {
                Color::rgba(40, 74, 122, 240)
            } else {
                Color::rgba(20, 26, 44, 220)
            };
            ctx.fill_rect(Rect::new(mx + 20.0, ry, mw - 40.0, row_h), bg);
            ctx.draw_text(
                Point::new(mx + 30.0, ry + (row_h - row_font) * 0.5 - 1.0),
                (*name).to_string(),
                row_font,
                Color::rgba(240, 246, 255, 255),
            );
            let val_txt: String = format!("< {} >", val);
            let val_w: f32 = Self::measure_text_width(&val_txt, row_font);
            ctx.draw_text(
                Point::new(mx + mw - 30.0 - val_w, ry + (row_h - row_font) * 0.5 - 1.0),
                val_txt,
                row_font,
                Color::rgba(255, 214, 82, 255),
            );
        }
        let foot_sz: f32 = Self::fit_text_size(SETTINGS_FOOTER, (mw - 28.0).max(80.0), 11.0, 8.0);
        let foot_x: f32 = Self::centered_text_x(mx, mw, SETTINGS_FOOTER, foot_sz);
        ctx.draw_text(
            Point::new(foot_x, my + mh - 22.0),
            SETTINGS_FOOTER.to_string(),
            foot_sz,
            Color::rgba(198, 214, 238, 232),
        );
    }

    /// Draws the 4-slot Save / Load Game management screen.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current save slot summaries and selection cursor.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_save_slots_modal(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 172));
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::save_slots_modal_metrics(vp_w, vp_h);
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(255, 206, 62, 235),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 16, 32, 246));
        let title_sz: f32 = Self::fit_text_size(SAVES_TITLE, (mw - 40.0).max(80.0), 17.5, 11.5);
        ctx.draw_text(
            Point::new(mx + 20.0, my + 14.0),
            SAVES_TITLE.to_string(),
            title_sz,
            Color::rgba(255, 214, 82, 255),
        );
        let summaries: [SaveSlotSummary; SAVE_SLOT_COUNT] = snap.get_save_summaries();
        let row_h: f32 = (row_pitch - 8.0).clamp(34.0, 58.0);
        for (i, summary) in summaries.iter().enumerate() {
            let ry: f32 = rows_y + i as f32 * row_pitch;
            let sel: bool = i == snap.get_save_cursor();
            let bg: Color = if sel {
                Color::rgba(46, 76, 124, 242)
            } else {
                Color::rgba(20, 26, 46, 224)
            };
            ctx.fill_rect(Rect::new(mx + 20.0, ry, mw - 40.0, row_h), bg);
            let header: String = if i == 0 {
                SAVES_SLOT_AUTO.to_string()
            } else {
                format!("SLOT {}", i)
            };
            ctx.draw_text(
                Point::new(mx + 30.0, ry + 6.0),
                header,
                12.0,
                Color::rgba(72, 238, 255, 255),
            );
            let detail: String = if summary.get_occupied() {
                let mins: u32 = (summary.get_play_time_secs() / 60.0) as u32;
                format!(
                    "{} | {} | ${} | {}m | Missions: {} | Ach: {}/12",
                    summary.get_protagonist().name(),
                    summary.get_district().name(),
                    summary.get_cash(),
                    mins,
                    summary.get_missions_completed(),
                    summary.get_achievements_count()
                )
            } else {
                SAVES_SLOT_EMPTY.to_string()
            };
            let det_sz: f32 = Self::fit_text_size(&detail, (mw - 60.0).max(80.0), 11.0, 8.5);
            ctx.draw_text(
                Point::new(mx + 30.0, ry + row_h * 0.50),
                detail,
                det_sz,
                Color::rgba(236, 242, 255, 240),
            );
        }
        let foot_sz: f32 = Self::fit_text_size(SAVES_FOOTER, (mw - 36.0).max(80.0), 10.5, 8.0);
        ctx.draw_text(
            Point::new(mx + 20.0, my + mh - 22.0),
            SAVES_FOOTER.to_string(),
            foot_sz,
            Color::rgba(198, 214, 238, 235),
        );
    }

    /// Draws the 12-achievement Steam progress showcase modal.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current unlocked achievement bitmask.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_achievements_modal(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 172));
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 240.0, 680.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 240.0, 448.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(255, 206, 62, 235),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 16, 32, 246));
        let mask: u32 = snap.get_achievements_mask();
        let header: String = format!(
            "{}  ({}/12)",
            ACH_MODAL_TITLE,
            AchievementId::count_unlocked(mask)
        );
        let hdr_sz: f32 = Self::fit_text_size(&header, (mw - 40.0).max(80.0), 17.0, 11.0);
        ctx.draw_text(
            Point::new(mx + 20.0, my + 14.0),
            header,
            hdr_sz,
            Color::rgba(255, 214, 82, 255),
        );
        let col_w: f32 = (mw - 52.0) * 0.5;
        let row_pitch: f32 = ((mh - 74.0) / 6.0).clamp(28.0, 58.0);
        let card_h: f32 = (row_pitch - 6.0).clamp(22.0, 50.0);
        for (i, ach) in ALL_ACHIEVEMENTS.iter().enumerate() {
            let col: usize = i % 2;
            let row: usize = i / 2;
            let cx: f32 = mx + 20.0 + col as f32 * (col_w + 12.0);
            let cy: f32 = my + 46.0 + row as f32 * row_pitch;
            let unlocked: bool = AchievementId::is_unlocked(mask, *ach);
            let bg: Color = if unlocked {
                Color::rgba(36, 56, 46, 232)
            } else {
                Color::rgba(20, 24, 40, 224)
            };
            ctx.fill_rect(Rect::new(cx, cy, col_w, card_h), bg);
            let ach_title_sz: f32 =
                Self::fit_text_size(ach.title(), (col_w - 66.0).max(40.0), 11.5, 8.5);
            ctx.draw_text(
                Point::new(cx + 8.0, cy + 4.0),
                ach.title().to_string(),
                ach_title_sz,
                if unlocked {
                    Color::rgba(255, 224, 86, 255)
                } else {
                    Color::rgba(176, 188, 210, 220)
                },
            );
            ctx.draw_text(
                Point::new(cx + col_w - 60.0, cy + 5.0),
                if unlocked {
                    ACH_STATUS_UNLOCKED.to_string()
                } else {
                    ACH_STATUS_LOCKED.to_string()
                },
                8.5,
                if unlocked {
                    Color::rgba(72, 245, 148, 255)
                } else {
                    Color::rgba(128, 138, 158, 200)
                },
            );
            if card_h >= 34.0 {
                let desc_sz: f32 =
                    Self::fit_text_size(ach.description(), (col_w - 16.0).max(40.0), 9.0, 7.5);
                ctx.draw_text(
                    Point::new(cx + 8.0, cy + card_h * 0.52),
                    ach.description().to_string(),
                    desc_sz,
                    Color::rgba(214, 224, 242, 220),
                );
            }
        }
        ctx.draw_text(
            Point::new(mx + 20.0, my + mh - 20.0),
            ACH_MODAL_FOOTER.to_string(),
            10.5,
            Color::rgba(196, 212, 238, 232),
        );
    }

    /// Draws the GTA V-style 12-slot radial Weapon Wheel overlay (`Q`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CombatSystem` - 12-slot combat inventory.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_weapon_wheel(
        ctx: &mut GameRenderContext<'_>,
        combat: &CombatSystem,
        vp_w: f32,
        vp_h: f32,
    ) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 128));
        let cx: f32 = vp_w * 0.5;
        let cy: f32 = vp_h * 0.5;
        let ring_r: f32 = Self::safe_clamp_f32(vp_w.min(vp_h) * 0.29, 78.0, 196.0);
        ctx.fill_circle(
            Point::new(cx, cy),
            ring_r + 48.0,
            Color::rgba(10, 14, 28, 198),
        );
        ctx.fill_circle(Point::new(cx, cy), 82.0, Color::rgba(18, 24, 44, 238));
        let active_idx: usize = combat.get_active_slot();
        for i in 0..WEAPON_SLOT_COUNT {
            let ang: f32 = (i as f32 / WEAPON_SLOT_COUNT as f32) * TAU - FRAC_PI_2;
            let sx: f32 = cx + ang.cos() * ring_r;
            let sy: f32 = cy + ang.sin() * ring_r;
            let selected: bool = i == active_idx;
            let bw: f32 = 108.0;
            let bh: f32 = 34.0;
            let bg: Color = if selected {
                Color::rgba(255, 62, 184, 240)
            } else {
                Color::rgba(22, 32, 56, 224)
            };
            ctx.fill_rect(Rect::new(sx - bw * 0.5, sy - bh * 0.5, bw, bh), bg);
            let slot: WeaponSlot = combat.get_slots()[i];
            let lbl: String = format!("[{}] {}", i + 1, slot.get_kind().name());
            ctx.draw_text(
                Point::new(sx - bw * 0.5 + 6.0, sy - 6.0),
                lbl,
                10.0,
                Color::rgba(248, 250, 255, 255),
            );
        }
        let active_wep: WeaponSlot = combat.active_weapon();
        ctx.draw_text(
            Point::new(cx - 64.0, cy - 36.0),
            active_wep.get_kind().name().to_string(),
            13.5,
            Color::rgba(72, 242, 255, 255),
        );
        let dmg_frac: f32 = (active_wep.get_kind().damage() / 160.0).clamp(0.1, 1.0);
        let rpm_frac: f32 =
            (0.12 / active_wep.get_kind().fire_interval().max(0.04)).clamp(0.1, 1.0);
        ctx.fill_rect(
            Rect::new(cx - 62.0, cy - 6.0, 124.0, 8.0),
            Color::rgba(36, 44, 68, 230),
        );
        ctx.fill_rect(
            Rect::new(cx - 62.0, cy - 6.0, 124.0 * dmg_frac, 8.0),
            Color::rgba(255, 108, 72, 255),
        );
        ctx.fill_rect(
            Rect::new(cx - 62.0, cy + 12.0, 124.0, 8.0),
            Color::rgba(36, 44, 68, 230),
        );
        ctx.fill_rect(
            Rect::new(cx - 62.0, cy + 12.0, 124.0 * rpm_frac, 8.0),
            Color::rgba(72, 235, 168, 255),
        );
        ctx.draw_text(
            Point::new(cx - 126.0, cy - ring_r - 78.0),
            WHEEL_TITLE.to_string(),
            14.0,
            Color::rgba(255, 255, 255, 255),
        );
        ctx.draw_text(
            Point::new(cx - 142.0, cy + ring_r + 58.0),
            WHEEL_SUBTITLE.to_string(),
            11.0,
            Color::rgba(255, 214, 82, 240),
        );
    }

    /// Draws the minimal cinematic Photo Mode studio framing guides and bottom control strip.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current Photo Mode camera and filter state.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_photo_mode_hud(
        ctx: &mut GameRenderContext<'_>,
        snap: &HudSnapshot,
        vp_w: f32,
        vp_h: f32,
    ) {
        let corner: Color = Color::rgba(255, 255, 255, 168);
        let pad: f32 = 24.0;
        let len: f32 = 24.0;
        ctx.fill_rect(Rect::new(pad, pad, len, 2.0), corner);
        ctx.fill_rect(Rect::new(pad, pad, 2.0, len), corner);
        ctx.fill_rect(Rect::new(vp_w - pad - len, pad, len, 2.0), corner);
        ctx.fill_rect(Rect::new(vp_w - pad - 2.0, pad, 2.0, len), corner);
        let photo: PhotoModeState = snap.get_photo();
        let bw: f32 = Self::fit_panel_width(vp_w, 24.0, 200.0, 920.0);
        let bx: f32 = (vp_w - bw) * 0.5;
        let by: f32 = vp_h - 76.0 - snap.get_safe_bottom();
        ctx.fill_rect(Rect::new(bx, by, bw, 58.0), Color::rgba(10, 14, 26, 218));
        let total_mins: u32 = ((snap.get_time_of_day() * 1440.0) as u32) % 1440;
        let header: String = format!(
            "{}  |  Filter: {}  |  FOV: {:.0}  |  Roll: {:.0} deg  |  Time: {:02}:{:02}",
            PHOTO_TITLE,
            photo.get_filter().name(),
            photo.get_fov_deg(),
            photo.get_cam_roll().to_degrees(),
            total_mins / 60,
            total_mins % 60
        );
        ctx.draw_text(
            Point::new(bx + 14.0, by + 8.0),
            header,
            13.0,
            Color::rgba(72, 238, 255, 255),
        );
        ctx.draw_text(
            Point::new(bx + 14.0, by + 32.0),
            PHOTO_CONTROLS.to_string(),
            10.5,
            Color::rgba(232, 238, 250, 236),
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

    /// Draws the bottom-left Vice Coast GPS radar minimap, street route polyline, heading arrow, and vitals bars.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CityWorld` - City roads and service locations.
    /// - `&VehicleSystem` - Vehicles for radar blips.
    /// - `&NpcSystem` - Living bounty and raider targets.
    /// - `&HudSnapshot` - Current HUD state.
    /// - `GameplayHudLayout` - Precomputed non-overlapping HUD layout rectangles.
    fn draw_minimap(
        ctx: &mut GameRenderContext<'_>,
        city: &CityWorld,
        vehicles: &VehicleSystem,
        npcs: &NpcSystem,
        snap: &HudSnapshot,
        layout: GameplayHudLayout,
    ) {
        let map_r: Rect = layout.get_minimap_rect();
        let map_x: f32 = map_r.get_x();
        let map_y: f32 = map_r.get_y();
        let sz: f32 = map_r.get_width();
        ctx.fill_rect(
            Rect::new(map_x - 3.0, map_y - 3.0, sz + 6.0, sz + 6.0),
            Color::rgba(242, 56, 174, 218),
        );
        ctx.fill_rect(
            Rect::new(map_x, map_y, sz, sz),
            Color::rgba(16, 24, 38, 238),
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
        let route: &[[f32; 2]] = snap.get_gps_route().as_slice();
        if route.len() >= 2 {
            let route_col: Color = if snap.get_active_mission().is_some() {
                Color::rgba(255, 76, 198, 238)
            } else {
                Color::rgba(62, 240, 255, 238)
            };
            for seg in route.windows(2) {
                let x0: f32 =
                    (cx + (seg[0][0] - ppos[0]) * scale).clamp(map_x + 3.0, map_x + sz - 3.0);
                let y0: f32 =
                    (cy - (seg[0][1] - ppos[2]) * scale).clamp(map_y + 3.0, map_y + sz - 3.0);
                let x1: f32 =
                    (cx + (seg[1][0] - ppos[0]) * scale).clamp(map_x + 3.0, map_x + sz - 3.0);
                let y1: f32 =
                    (cy - (seg[1][1] - ppos[2]) * scale).clamp(map_y + 3.0, map_y + sz - 3.0);
                let steps: usize =
                    (((x1 - x0).abs() + (y1 - y0).abs()) / 4.0).clamp(1.0, 28.0) as usize;
                for st in 0..=steps {
                    let t: f32 = st as f32 / steps as f32;
                    let dx: f32 = x0 + (x1 - x0) * t;
                    let dy: f32 = y0 + (y1 - y0) * t;
                    ctx.fill_rect(Rect::new(dx - 1.5, dy - 1.5, 3.0, 3.0), route_col);
                }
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
        for pickup in snap.get_pickups() {
            if !pickup.get_active() {
                continue;
            }
            let pp: [f32; 3] = pickup.get_pos();
            let sx: f32 = cx + (pp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (pp[2] - ppos[2]) * scale;
            if sx >= map_x + 2.0
                && sx <= map_x + sz - 2.0
                && sy >= map_y + 2.0
                && sy <= map_y + sz - 2.0
            {
                ctx.fill_rect(
                    Rect::new(sx - 1.5, sy - 1.5, 3.0, 3.0),
                    Color::rgba(72, 245, 178, 220),
                );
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
            let hostile_blip: bool =
                p.get_role() == PedRole::BountyTarget || p.get_role() == PedRole::Raider;
            if !p.get_alive() || !hostile_blip {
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
        if let Some(wp) = snap.get_custom_waypoint() {
            let sx: f32 = (cx + (wp[0] - ppos[0]) * scale).clamp(map_x + 4.0, map_x + sz - 4.0);
            let sy: f32 = (cy - (wp[1] - ppos[2]) * scale).clamp(map_y + 4.0, map_y + sz - 4.0);
            ctx.fill_rect(
                Rect::new(sx - 4.0, sy - 4.0, 8.0, 8.0),
                Color::rgba(62, 242, 255, 255),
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
        let dir_x: f32 = snap.get_player_yaw().sin();
        let dir_y: f32 = -snap.get_player_yaw().cos();
        ctx.fill_rect(
            Rect::new(cx + dir_x * 9.0 - 2.0, cy + dir_y * 9.0 - 2.0, 4.0, 4.0),
            Color::rgba(72, 240, 255, 255),
        );
        ctx.fill_rect(
            Rect::new(cx + dir_x * 5.0 - 3.0, cy + dir_y * 5.0 - 3.0, 6.0, 6.0),
            Color::rgba(148, 248, 255, 242),
        );
        ctx.fill_rect(
            Rect::new(cx - 4.0, cy - 4.0, 8.0, 8.0),
            Color::rgba(255, 255, 255, 255),
        );
        ctx.fill_rect(
            Rect::new(cx - 9.0, map_y - 9.0, 18.0, 15.0),
            Color::rgba(12, 16, 30, 244),
        );
        ctx.draw_text(
            Point::new(cx - 3.5, map_y - 7.0),
            MINIMAP_COMPASS_N.to_string(),
            10.0,
            Color::rgba(255, 214, 82, 255),
        );
        let vitals_r: Rect = layout.get_vitals_rect();
        let bar_h: f32 = ((vitals_r.get_height() - 4.0) * 0.5).clamp(11.0, 15.0);
        let bar_y1: f32 = vitals_r.get_y();
        let bar_y2: f32 = bar_y1 + bar_h + 4.0;
        let half_w: f32 = (sz - 6.0) * 0.5;
        let bar_font: f32 = if sz < 130.0 { 8.5 } else { 10.0 };
        let hp_frac: f32 = (snap.get_health() / 100.0).clamp(0.0, 1.0);
        let ar_frac: f32 = (snap.get_armor() / 100.0).clamp(0.0, 1.0);
        let stm_frac: f32 = (snap.get_profile().get_stamina() / MAX_STAMINA).clamp(0.0, 1.0);
        let sp_frac: f32 =
            (snap.get_profile().get_special_meter() / MAX_SPECIAL_METER).clamp(0.0, 1.0);
        let dark_ink: Color = Color::rgba(8, 12, 20, 255);
        let light_ink: Color = Color::rgba(244, 248, 255, 255);
        ctx.fill_rect(
            Rect::new(map_x, bar_y1, half_w, bar_h),
            Color::rgba(20, 30, 24, 236),
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y1, half_w * hp_frac, bar_h),
            Color::rgba(46, 220, 112, 248),
        );
        ctx.draw_text(
            Point::new(map_x + 4.0, bar_y1 + 2.0),
            HUD_LABEL_HP.to_string(),
            bar_font,
            if hp_frac >= 0.45 { dark_ink } else { light_ink },
        );
        let ar_x: f32 = map_x + half_w + 6.0;
        ctx.fill_rect(
            Rect::new(ar_x, bar_y1, half_w, bar_h),
            Color::rgba(16, 30, 48, 236),
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y1, half_w * ar_frac, bar_h),
            Color::rgba(56, 174, 255, 248),
        );
        ctx.draw_text(
            Point::new(ar_x + 4.0, bar_y1 + 2.0),
            HUD_LABEL_ARMOR.to_string(),
            bar_font,
            if ar_frac >= 0.45 { dark_ink } else { light_ink },
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y2, half_w, bar_h),
            Color::rgba(36, 32, 16, 236),
        );
        ctx.fill_rect(
            Rect::new(map_x, bar_y2, half_w * stm_frac, bar_h),
            Color::rgba(245, 210, 56, 248),
        );
        ctx.draw_text(
            Point::new(map_x + 4.0, bar_y2 + 2.0),
            HUD_LABEL_STAMINA.to_string(),
            bar_font,
            if stm_frac >= 0.45 {
                dark_ink
            } else {
                light_ink
            },
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y2, half_w, bar_h),
            Color::rgba(24, 18, 42, 236),
        );
        ctx.fill_rect(
            Rect::new(ar_x, bar_y2, half_w * sp_frac, bar_h),
            snap.get_profile().get_protagonist().accent_color(),
        );
        let spec_lbl: &str = if snap.get_touch_active() {
            HUD_LABEL_SPECIAL_MOBILE
        } else {
            HUD_LABEL_SPECIAL
        };
        ctx.draw_text(
            Point::new(ar_x + 4.0, bar_y2 + 1.0),
            spec_lbl.to_string(),
            bar_font,
            if sp_frac >= 0.45 { dark_ink } else { light_ink },
        );
    }

    /// Draws the top-right Wanted stars, protagonist badge, cash wallet, weapon/ammo, radio, and district clock.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&CombatSystem` - Active weapon slot.
    /// - `&HudSnapshot` - Current HUD state.
    /// - `GameplayHudLayout` - Precomputed non-overlapping HUD layout rectangles.
    fn draw_top_right_panel(
        ctx: &mut GameRenderContext<'_>,
        combat: &CombatSystem,
        snap: &HudSnapshot,
        layout: GameplayHudLayout,
    ) {
        let rect: Rect = layout.get_status_rect();
        let px: f32 = rect.get_x();
        let py: f32 = rect.get_y();
        let pw: f32 = rect.get_width();
        let compact: bool = layout.get_compact_status();
        ctx.fill_rect(rect, Color::rgba(14, 18, 34, 224));
        let w_state: WantedState = snap.get_wanted();
        let stars: u8 = w_state.get_stars();
        let flash: bool = (snap.get_anim_time() * 6.0).sin() >= 0.0;
        let star_step: f32 = if compact { 21.0 } else { 24.0 };
        let star_y: f32 = py + if compact { 15.0 } else { 19.0 };
        for i in 0..5_u8 {
            let cx: f32 = px + 18.0 + i as f32 * star_step;
            let cy: f32 = star_y;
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
            Self::draw_star_icon(ctx, cx, cy, col);
        }
        let pad_x: f32 = if compact { 10.0 } else { 14.0 };
        let max_txt_w: f32 = (pw - pad_x * 2.0).max(80.0);
        let prot: Protagonist = snap.get_profile().get_protagonist();
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 28.0 } else { 34.0 }),
            prot.name().to_string(),
            if compact { 11.0 } else { 12.0 },
            prot.accent_color(),
        );
        let cash_str: String = format!("${:06}", snap.get_cash());
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 42.0 } else { 50.0 }),
            cash_str,
            if compact { 17.5 } else { 20.0 },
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
        let wep_sz: f32 =
            Self::fit_text_size(&wep_str, max_txt_w, if compact { 11.5 } else { 13.0 }, 9.0);
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 66.0 } else { 78.0 }),
            wep_str,
            wep_sz,
            Color::rgba(242, 246, 255, 245),
        );
        let total_mins: u32 = ((snap.get_time_of_day() * 1440.0) as u32) % 1440;
        let hh: u32 = total_mins / 60;
        let mm: u32 = total_mins % 60;
        let loc_str: String = format!("{:02}:{:02} | {}", hh, mm, snap.get_district_name());
        let loc_sz: f32 =
            Self::fit_text_size(&loc_str, max_txt_w, if compact { 10.5 } else { 12.0 }, 8.5);
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 84.0 } else { 100.0 }),
            loc_str,
            loc_sz,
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
        let rep_sz: f32 =
            Self::fit_text_size(&rep_str, max_txt_w, if compact { 10.0 } else { 11.0 }, 8.5);
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 101.0 } else { 120.0 }),
            rep_str,
            rep_sz,
            rep_col,
        );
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
        let wx_sz: f32 =
            Self::fit_text_size(&wx_str, max_txt_w, if compact { 9.5 } else { 11.0 }, 8.0);
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 117.0 } else { 140.0 }),
            wx_str,
            wx_sz,
            wx_col,
        );
        let radio_str: String = format!("{} {}", RADIO_LABEL_PREFIX, snap.get_radio_station_name());
        let rad_sz: f32 =
            Self::fit_text_size(&radio_str, max_txt_w, if compact { 9.5 } else { 10.5 }, 8.0);
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 133.0 } else { 160.0 }),
            radio_str,
            rad_sz,
            Color::rgba(255, 116, 206, 235),
        );
    }

    /// Draws the bottom-right digital speedometer, gear indicator, drift/fire badges, nitrous bar, and vehicle HP.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&Vehicle` - Currently occupied vehicle.
    /// - `GameplayHudLayout` - Precomputed non-overlapping HUD layout rectangles.
    fn draw_speedometer(ctx: &mut GameRenderContext<'_>, v: &Vehicle, layout: GameplayHudLayout) {
        let rect: Rect = layout.get_speedo_rect();
        let px: f32 = rect.get_x();
        let py: f32 = rect.get_y();
        let pw: f32 = rect.get_width();
        let ph: f32 = rect.get_height();
        let compact: bool = pw < 200.0;
        ctx.fill_rect(rect, Color::rgba(14, 18, 34, 226));
        let pad_x: f32 = if compact { 8.0 } else { 12.0 };
        let name_sz: f32 =
            Self::fit_text_size(v.get_kind().name(), (pw - 56.0).max(50.0), 12.0, 9.0);
        ctx.draw_text(
            Point::new(px + pad_x, py + 6.0),
            v.get_kind().name().to_string(),
            name_sz,
            Color::rgba(255, 92, 198, 255),
        );
        let spd_str: String = format!(
            "{:3.0} {}  [{}]",
            v.speed_kmh(),
            HUD_UNIT_KMH,
            v.gear_label()
        );
        let spd_sz: f32 = Self::fit_text_size(
            &spd_str,
            (pw - pad_x * 2.0).max(60.0),
            if compact { 16.5 } else { 22.0 },
            11.0,
        );
        ctx.draw_text(
            Point::new(px + pad_x, py + if compact { 22.0 } else { 28.0 }),
            spd_str,
            spd_sz,
            Color::rgba(250, 250, 255, 255),
        );
        if v.get_on_fire() {
            let badge_w: f32 = Self::measure_text_width(HUD_BADGE_FIRE, 10.0);
            ctx.draw_text(
                Point::new(px + pw - pad_x - badge_w, py + 6.0),
                HUD_BADGE_FIRE.to_string(),
                10.0,
                Color::rgba(255, 76, 42, 255),
            );
        } else if v.get_drifting() {
            let badge_w: f32 = Self::measure_text_width(HUD_BADGE_DRIFT, 10.0);
            ctx.draw_text(
                Point::new(px + pw - pad_x - badge_w, py + 6.0),
                HUD_BADGE_DRIFT.to_string(),
                10.0,
                Color::rgba(255, 214, 62, 255),
            );
        }
        let nitro_y: f32 = py + ph - 32.0;
        let hp_y: f32 = py + ph - 16.0;
        let bar_w: f32 = (pw - pad_x * 2.0).max(40.0);
        let nitro_frac: f32 = (v.get_nitro() / MAX_NITRO).clamp(0.0, 1.0);
        ctx.fill_rect(
            Rect::new(px + pad_x, nitro_y, bar_w, 10.0),
            Color::rgba(26, 40, 62, 230),
        );
        ctx.fill_rect(
            Rect::new(px + pad_x, nitro_y, bar_w * nitro_frac, 10.0),
            Color::rgba(42, 224, 255, 255),
        );
        ctx.draw_text(
            Point::new(px + pad_x + 4.0, nitro_y - 1.0),
            HUD_LABEL_NITRO.to_string(),
            8.5,
            Color::rgba(255, 255, 255, 255),
        );
        let hp_frac: f32 = (v.get_health() / v.get_max_health().max(1.0)).clamp(0.0, 1.0);
        ctx.fill_rect(
            Rect::new(px + pad_x, hp_y, bar_w, 8.0),
            Color::rgba(40, 30, 30, 230),
        );
        ctx.fill_rect(
            Rect::new(px + pad_x, hp_y, bar_w * hp_frac, 8.0),
            Color::rgba(245, 158, 46, 255),
        );
    }

    /// Draws the top-center active mission title, objective, and countdown timer inside `bounds`.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `ActiveMission` - Active mission data.
    /// - `Rect` - Non-overlapping mission banner bounding rectangle.
    fn draw_mission_banner(ctx: &mut GameRenderContext<'_>, m: ActiveMission, bounds: Rect) {
        let bx: f32 = bounds.get_x();
        let by: f32 = bounds.get_y();
        let bw: f32 = bounds.get_width();
        ctx.fill_rect(Rect::new(bx, by, bw, 56.0), Color::rgba(20, 12, 38, 224));
        let title_line: String = format!(
            "{}  ({}/{})  {:.0}s",
            m.get_title(),
            m.get_checkpoints_done(),
            m.get_checkpoints_total(),
            m.get_time_left()
        );
        let t_sz: f32 = Self::fit_text_size(&title_line, (bw - 24.0).max(80.0), 14.0, 10.0);
        ctx.draw_text(
            Point::new(bx + 12.0, by + 6.0),
            title_line,
            t_sz,
            Color::rgba(255, 86, 198, 255),
        );
        let obj_sz: f32 = Self::fit_text_size(m.get_objective(), (bw - 24.0).max(80.0), 12.0, 9.0);
        ctx.draw_text(
            Point::new(bx + 12.0, by + 28.0),
            m.get_objective().to_string(),
            obj_sz,
            Color::rgba(240, 245, 255, 240),
        );
    }

    /// Draws detailed performance and spatial telemetry in the top-left corner (`TAB`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `&HudSnapshot` - Current HUD state.
    fn draw_debug_telemetry(ctx: &mut GameRenderContext<'_>, snap: &HudSnapshot) {
        let st: RenderStats = snap.get_stats();
        let p: [f32; 3] = snap.get_player_pos();
        let ry: f32 = snap.get_safe_top() + 16.0;
        let dw: f32 = Self::fit_panel_width(snap.get_vp_w(), 24.0, 180.0, 360.0);
        ctx.fill_rect(Rect::new(12.0, ry, dw, 92.0), Color::rgba(10, 16, 26, 218));
        let l1: String = format!(
            "FPS: {:.0}  |  Tris: {}  |  Batches: {}",
            snap.get_fps(),
            st.get_triangles(),
            st.get_draw_batches()
        );
        let l2: String = format!(
            "Instances: {}  |  Lights: {}/{}  |  {}",
            st.get_instances(),
            st.get_local_lights(),
            snap.get_settings().get_quality().max_local_lights(),
            snap.get_settings().get_tonemap().name()
        );
        let l3: String = format!(
            "XYZ: {:.1}, {:.1}, {:.1}  |  Districts: {}/10",
            p[0],
            p[1],
            p[2],
            snap.get_discovered_districts_mask().count_ones()
        );
        ctx.draw_text(
            Point::new(24.0, ry + 8.0),
            l1,
            12.0,
            Color::rgba(72, 245, 142, 255),
        );
        ctx.draw_text(
            Point::new(24.0, ry + 30.0),
            l2,
            11.5,
            Color::rgba(72, 230, 255, 255),
        );
        ctx.draw_text(
            Point::new(24.0, ry + 54.0),
            l3,
            11.5,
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
        let cw: f32 = Self::fit_panel_width(snap.get_vp_w(), 24.0, 180.0, 560.0);
        let cx: f32 = (snap.get_vp_w() - cw) * 0.5;
        let cy: f32 = (snap.get_vp_h() - 140.0 - snap.get_safe_bottom()).max(24.0);
        ctx.fill_rect(Rect::new(cx, cy, cw, 54.0), Color::rgba(10, 16, 30, 240));
        let line: String = format!("/{}", snap.get_console_text());
        ctx.draw_text(
            Point::new(cx + 14.0, cy + 8.0),
            line,
            16.0,
            Color::rgba(72, 250, 224, 255),
        );
        let hint_sz: f32 = Self::fit_text_size(HUD_CONSOLE_HINT, (cw - 28.0).max(80.0), 11.0, 8.5);
        ctx.draw_text(
            Point::new(cx + 14.0, cy + 32.0),
            HUD_CONSOLE_HINT.to_string(),
            hint_sz,
            Color::rgba(192, 198, 220, 230),
        );
    }

    /// Draws the centered controls & classic cheat reference modal (`H`).
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active render context.
    /// - `f32` - Viewport width.
    /// - `f32` - Viewport height.
    fn draw_help_modal(ctx: &mut GameRenderContext<'_>, vp_w: f32, vp_h: f32) {
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), Color::rgba(6, 10, 20, 168));
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 220.0, 740.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 200.0, 256.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        let white: Color = Color::rgba(255, 255, 255, 255);
        ctx.fill_rect(
            Rect::new(mx - 2.0, my - 2.0, mw + 4.0, mh + 4.0),
            Color::rgba(245, 62, 184, 230),
        );
        ctx.fill_rect(Rect::new(mx, my, mw, mh), Color::rgba(12, 18, 36, 246));
        let max_line_w: f32 = (mw - 36.0).max(80.0);
        let title_sz: f32 = Self::fit_text_size(HUD_TITLE_HELP, max_line_w, 17.5, 11.0);
        ctx.draw_text(
            Point::new(mx + 18.0, my + 14.0),
            HUD_TITLE_HELP.to_string(),
            title_sz,
            Color::rgba(62, 240, 255, 255),
        );
        let row_step: f32 = ((mh - 56.0) / 6.0).clamp(22.0, 30.0);
        let lines: [(&str, Color, f32); 6] = [
            (HELP_LINE_MOVE, white, 12.0),
            (HELP_LINE_ACTION, white, 12.0),
            (HELP_LINE_COMBAT, white, 12.0),
            (HELP_LINE_WORLD, white, 12.0),
            (HELP_LINE_CMDS, Color::rgba(255, 214, 86, 255), 11.0),
            (HELP_LINE_SLASH, Color::rgba(116, 245, 212, 245), 11.0),
        ];
        for (i, (text, col, pref_sz)) in lines.iter().enumerate() {
            let sz: f32 = Self::fit_text_size(text, max_line_w, *pref_sz, 7.5);
            ctx.draw_text(
                Point::new(mx + 18.0, my + 46.0 + i as f32 * row_step),
                (*text).to_string(),
                sz,
                *col,
            );
        }
    }
}
