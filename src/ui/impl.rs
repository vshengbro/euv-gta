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

    /// Draws crisp floating editorial typography with a 1px dark shadow for legibility over sunlit or night scenes.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active 2D render context.
    /// - `Point` - Top-left foreground text origin.
    /// - `&str` - Borrowed UTF-8 text string to render.
    /// - `f32` - Font size in logical points.
    /// - `Color` - Foreground ink color.
    fn draw_shadow_text(
        ctx: &mut GameRenderContext<'_>,
        pos: Point,
        text: &str,
        size: f32,
        color: Color,
    ) {
        ctx.draw_text_str(
            Point::new(pos.get_x() + 1.0, pos.get_y() + 1.0),
            text,
            size,
            UI_SHADOW_TEXT,
        );
        ctx.draw_text_str(pos, text, size, color);
    }

    /// Draws a rounded editorial surface with a 1px hairline border.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active 2D render context.
    /// - `Rect` - Surface bounding rectangle.
    /// - `f32` - Uniform corner radius in logical points.
    /// - `Color` - Surface background fill color.
    /// - `Color` - Hairline border stroke color.
    fn draw_editorial_pill(
        ctx: &mut GameRenderContext<'_>,
        rect: Rect,
        radius: f32,
        bg: Color,
        border: Color,
    ) {
        ctx.fill_rounded_rect(rect, bg, radius);
        ctx.stroke_rounded_rect(rect, 1.0, border, radius);
    }

    /// Returns whether point `(x, y)` lies inside the circular radar disc centered at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Disc center X coordinate.
    /// - `f32` - Disc center Y coordinate.
    /// - `f32` - Maximum allowed radial distance.
    /// - `f32` - Candidate point X coordinate.
    /// - `f32` - Candidate point Y coordinate.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `(x, y)` lies strictly inside `radius`.
    fn is_inside_disc(cx: f32, cy: f32, radius: f32, x: f32, y: f32) -> bool {
        let dx: f32 = x - cx;
        let dy: f32 = y - cy;
        dx * dx + dy * dy <= radius * radius
    }

    /// Clamps point `(x, y)` radially onto or inside the circular radar disc centered at `(cx, cy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Disc center X coordinate.
    /// - `f32` - Disc center Y coordinate.
    /// - `f32` - Maximum radial clamp distance.
    /// - `f32` - Unclamped point X coordinate.
    /// - `f32` - Unclamped point Y coordinate.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Point clamped radially to `radius`.
    fn clamp_to_disc(cx: f32, cy: f32, radius: f32, x: f32, y: f32) -> (f32, f32) {
        let dx: f32 = x - cx;
        let dy: f32 = y - cy;
        let dist_sq: f32 = dx * dx + dy * dy;
        if dist_sq <= radius * radius || dist_sq <= 1e-6 {
            return (x, y);
        }
        let inv: f32 = radius / dist_sq.sqrt();
        (cx + dx * inv, cy + dy * inv)
    }

    /// Draws a sunlit Manhattan afternoon software preview vista when hardware direct GPU 3D is inactive.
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
        let horizon_y: f32 = (h * 0.56 + fwd[1] * h * 0.20).clamp(h * 0.38, h * 0.66);
        let daylight: f32 = ((atmo.get_ambient_strength() - 0.14) / 0.52).clamp(0.0, 1.0);
        let raw_zen: [f32; 3] = atmo.get_sky_zenith();
        let raw_hor: [f32; 3] = atmo.get_sky_horizon();
        let zenith: [f32; 3] = [
            raw_zen[0] * (1.0 - daylight * 0.5) + FALLBACK_SKY_ZENITH_RGB[0] * (daylight * 0.5),
            raw_zen[1] * (1.0 - daylight * 0.5) + FALLBACK_SKY_ZENITH_RGB[1] * (daylight * 0.5),
            raw_zen[2] * (1.0 - daylight * 0.5) + FALLBACK_SKY_ZENITH_RGB[2] * (daylight * 0.5),
        ];
        let mid_sky: [f32; 3] = [
            (zenith[0] + raw_hor[0]) * 0.5 * (1.0 - daylight * 0.5)
                + FALLBACK_SKY_MID_RGB[0] * (daylight * 0.5),
            (zenith[1] + raw_hor[1]) * 0.5 * (1.0 - daylight * 0.5)
                + FALLBACK_SKY_MID_RGB[1] * (daylight * 0.5),
            (zenith[2] + raw_hor[2]) * 0.5 * (1.0 - daylight * 0.5)
                + FALLBACK_SKY_MID_RGB[2] * (daylight * 0.5),
        ];
        let horizon: [f32; 3] = [
            raw_hor[0] * (1.0 - daylight * 0.5) + FALLBACK_SKY_HORIZON_RGB[0] * (daylight * 0.5),
            raw_hor[1] * (1.0 - daylight * 0.5) + FALLBACK_SKY_HORIZON_RGB[1] * (daylight * 0.5),
            raw_hor[2] * (1.0 - daylight * 0.5) + FALLBACK_SKY_HORIZON_RGB[2] * (daylight * 0.5),
        ];
        let bands: usize = 36;
        let band_h: f32 = (horizon_y / bands as f32) + 1.0;
        for i in 0..bands {
            let t: f32 = i as f32 / (bands - 1) as f32;
            let rgb: [f32; 3] = if t < 0.55 {
                let u: f32 = t / 0.55;
                [
                    zenith[0] + (mid_sky[0] - zenith[0]) * u,
                    zenith[1] + (mid_sky[1] - zenith[1]) * u,
                    zenith[2] + (mid_sky[2] - zenith[2]) * u,
                ]
            } else {
                let u: f32 = (t - 0.55) / 0.45;
                [
                    mid_sky[0] + (horizon[0] - mid_sky[0]) * u,
                    mid_sky[1] + (horizon[1] - mid_sky[1]) * u,
                    mid_sky[2] + (horizon[2] - mid_sky[2]) * u,
                ]
            };
            ctx.fill_rect(
                Rect::new(0.0, i as f32 * (horizon_y / bands as f32), w, band_h),
                Self::rgb_to_color(rgb, filter, 255),
            );
        }
        let sun_x: f32 = (w * 0.72 + (cam_yaw * 0.30).sin() * w * 0.12).clamp(w * 0.30, w * 0.86);
        let sun_y: f32 = Self::safe_clamp_f32(horizon_y - h * 0.24, 48.0, horizon_y - 42.0);
        if daylight > 0.25 {
            ctx.fill_circle(
                Point::new(sun_x, sun_y),
                54.0,
                Color::rgba(255, 245, 224, (28.0 * daylight) as u8),
            );
            ctx.fill_circle(
                Point::new(sun_x, sun_y),
                26.0,
                Color::rgba(255, 246, 228, (64.0 * daylight) as u8),
            );
            ctx.fill_circle(
                Point::new(sun_x, sun_y),
                12.0,
                Color::rgba(255, 250, 238, (220.0 * daylight) as u8),
            );
            let cloud_col: Color = Color::rgba(236, 240, 244, (132.0 * daylight) as u8);
            ctx.fill_rounded_rect(
                Rect::new(w * 0.16, horizon_y * 0.34, w * 0.13, 14.0),
                cloud_col,
                7.0,
            );
            ctx.fill_rounded_rect(
                Rect::new(w * 0.52, horizon_y * 0.26, w * 0.15, 16.0),
                cloud_col,
                8.0,
            );
        }
        let river_bottom: f32 = h * 0.74;
        let river_bands: usize = 16;
        let river_h: f32 = river_bottom - horizon_y;
        let light_mul: f32 = 0.28 + daylight * 0.72;
        for i in 0..river_bands {
            let t: f32 = i as f32 / (river_bands - 1) as f32;
            let rgb: [f32; 3] = [
                (FALLBACK_RIVER_FAR_RGB[0]
                    + (FALLBACK_RIVER_NEAR_RGB[0] - FALLBACK_RIVER_FAR_RGB[0]) * t)
                    * light_mul,
                (FALLBACK_RIVER_FAR_RGB[1]
                    + (FALLBACK_RIVER_NEAR_RGB[1] - FALLBACK_RIVER_FAR_RGB[1]) * t)
                    * light_mul,
                (FALLBACK_RIVER_FAR_RGB[2]
                    + (FALLBACK_RIVER_NEAR_RGB[2] - FALLBACK_RIVER_FAR_RGB[2]) * t)
                    * light_mul,
            ];
            ctx.fill_rect(
                Rect::new(
                    0.0,
                    horizon_y + t * river_h,
                    w,
                    (river_h / river_bands as f32) + 1.5,
                ),
                Self::rgb_to_color(rgb, filter, 255),
            );
        }
        for s in 0..10_usize {
            let t: f32 = s as f32 / 10.0;
            let ry: f32 = horizon_y + 6.0 + t * (river_h - 14.0);
            let rw: f32 = (96.0 * (1.0 - t * 0.45)).max(18.0);
            let drift: f32 = (params.get_anim_time() * 0.9 + s as f32 * 1.1).sin() * 10.0;
            ctx.fill_rect(
                Rect::new(sun_x - rw * 0.5 + drift, ry, rw, 1.5),
                Color::rgba(232, 238, 244, ((68.0 * light_mul) * (1.0 - t * 0.4)) as u8),
            );
        }
        let bldgs: &[BuildingInstance] = city.get_buildings().as_slice();
        let bg_count: usize = 22;
        for bi in 0..bg_count {
            let bx: f32 = (bi as f32 / bg_count as f32) * w - 4.0;
            let bw: f32 = (w / bg_count as f32) * 0.88;
            let bh: f32 = 36.0 + ((bi * 17) % 6) as f32 * 16.0;
            ctx.fill_rect(
                Rect::new(bx, horizon_y - bh + 4.0, bw, bh),
                FALLBACK_DISTANT_TOWER,
            );
        }
        let tower_count: usize = 24;
        let night_lit: bool = daylight < 0.36;
        for i in 0..tower_count {
            let b_idx: usize = (i * 7) % bldgs.len().max(1);
            let scale_h: f32 = bldgs
                .get(b_idx)
                .map(|b: &BuildingInstance| b.get_scale()[1])
                .unwrap_or(28.0);
            let tx: f32 = (i as f32 / tower_count as f32) * w - 6.0;
            let tw: f32 = (w / tower_count as f32) * (0.78 + ((i * 5) % 4) as f32 * 0.06);
            let th: f32 = (46.0 + scale_h * 2.1 + ((i * 11) % 5) as f32 * 16.0).clamp(48.0, 210.0);
            let top_y: f32 = horizon_y - th + 6.0;
            let (lit_col, shade_col): (Color, Color) = match i % 4 {
                0 => (FALLBACK_LIMESTONE_LIT, FALLBACK_LIMESTONE_SHADE),
                1 => (FALLBACK_GLASS_LIT, FALLBACK_GLASS_SHADE),
                2 => (FALLBACK_BROWNSTONE, FALLBACK_LIMESTONE_SHADE),
                _ => (FALLBACK_CAST_IRON, FALLBACK_GLASS_SHADE),
            };
            ctx.fill_rect(Rect::new(tx, top_y, tw, th), lit_col);
            ctx.fill_rect(Rect::new(tx + tw * 0.68, top_y, tw * 0.32, th), shade_col);
            if i % 4 == 1 {
                let mullions: usize = 3;
                for m in 1..=mullions {
                    let mx: f32 = tx + (tw * 0.68) * (m as f32 / (mullions + 1) as f32);
                    ctx.fill_rect(Rect::new(mx, top_y + 2.0, 1.0, th - 4.0), FALLBACK_MULLION);
                }
            }
            let win_rows: usize = ((th - 16.0) / 13.0).clamp(2.0, 12.0) as usize;
            let win_cols: usize = ((tw * 0.64 - 6.0) / 9.0).clamp(2.0, 4.0) as usize;
            for r in 0..win_rows {
                for c in 0..win_cols {
                    let wx: f32 = tx + 4.0 + c as f32 * 8.5;
                    let wy: f32 = top_y + 8.0 + r as f32 * 12.0;
                    let wcol: Color = if night_lit && (i + r * 3 + c * 5).is_multiple_of(3) {
                        FALLBACK_WINDOW_TUNGSTEN
                    } else {
                        FALLBACK_WINDOW_DAY
                    };
                    ctx.fill_rect(Rect::new(wx, wy, 4.5, 5.5), wcol);
                }
            }
        }
        let esb_x: f32 = w * 0.56;
        let esb_base_w: f32 = (w * 0.068).clamp(44.0, 82.0);
        let esb_h: f32 = (h * 0.38).clamp(130.0, 260.0);
        let esb_top: f32 = horizon_y - esb_h + 6.0;
        ctx.fill_rect(
            Rect::new(
                esb_x - esb_base_w * 0.5,
                esb_top + esb_h * 0.24,
                esb_base_w,
                esb_h * 0.76,
            ),
            FALLBACK_LIMESTONE_LIT,
        );
        ctx.fill_rect(
            Rect::new(
                esb_x + esb_base_w * 0.16,
                esb_top + esb_h * 0.24,
                esb_base_w * 0.34,
                esb_h * 0.76,
            ),
            FALLBACK_LIMESTONE_SHADE,
        );
        let tier2_w: f32 = esb_base_w * 0.64;
        ctx.fill_rect(
            Rect::new(
                esb_x - tier2_w * 0.5,
                esb_top + esb_h * 0.08,
                tier2_w,
                esb_h * 0.18,
            ),
            FALLBACK_LIMESTONE_LIT,
        );
        let tier3_w: f32 = esb_base_w * 0.34;
        ctx.fill_rect(
            Rect::new(esb_x - tier3_w * 0.5, esb_top, tier3_w, esb_h * 0.10),
            FALLBACK_LIMESTONE_LIT,
        );
        ctx.fill_rect(
            Rect::new(esb_x - 1.5, esb_top - 34.0, 3.0, 36.0),
            FALLBACK_CAST_IRON,
        );
        let sidewalk_h: f32 = (h - river_bottom) * 0.26;
        ctx.fill_rect(
            Rect::new(0.0, river_bottom, w, sidewalk_h),
            FALLBACK_SIDEWALK,
        );
        ctx.fill_rect(
            Rect::new(0.0, river_bottom + sidewalk_h - 4.0, w, 6.0),
            FALLBACK_CURB_SHADOW,
        );
        let road_y: f32 = river_bottom + sidewalk_h;
        let road_h: f32 = (h - road_y).max(1.0);
        ctx.fill_rect(Rect::new(0.0, road_y, w, road_h), FALLBACK_ASPHALT);
        let cw_x: f32 = w * 0.18;
        for stripe in 0..5_usize {
            let sy: f32 = road_y + 8.0 + stripe as f32 * (road_h * 0.18);
            ctx.fill_rect(Rect::new(cw_x, sy, 34.0, 6.0), FALLBACK_CROSSWALK);
        }
        let road_mid_y: f32 = road_y + road_h * 0.48;
        ctx.fill_rect(
            Rect::new(w * 0.28, road_mid_y - 3.0, w * 0.72, 2.0),
            FALLBACK_LANE_YELLOW,
        );
        ctx.fill_rect(
            Rect::new(w * 0.28, road_mid_y + 1.0, w * 0.72, 2.0),
            FALLBACK_LANE_YELLOW,
        );
        for t_idx in 0..6_usize {
            let tx: f32 = w * (0.48 + t_idx as f32 * 0.088);
            let trunk_h: f32 = 34.0 + (t_idx % 3) as f32 * 8.0;
            let base_y: f32 = river_bottom + sidewalk_h * 0.52;
            let crown_y: f32 = base_y - trunk_h;
            ctx.fill_rect(
                Rect::new(tx - 2.5, crown_y, 5.0, trunk_h),
                FALLBACK_TREE_BARK,
            );
            ctx.fill_circle(
                Point::new(tx - 10.0, crown_y - 4.0),
                15.0,
                FALLBACK_TREE_CROWN_DARK,
            );
            ctx.fill_circle(
                Point::new(tx + 9.0, crown_y - 6.0),
                14.0,
                FALLBACK_TREE_CROWN_LIT,
            );
            ctx.fill_circle(
                Point::new(tx, crown_y - 14.0),
                16.0,
                FALLBACK_TREE_CROWN_LIT,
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
        let r_out: f32 = 7.6;
        let r_in: f32 = 3.1;
        let center: Point = Point::new(cx, cy);
        for k in 0..5_usize {
            let a_tip: f32 = -FRAC_PI_2 + (k as f32) * (TAU / 5.0);
            let a_l: f32 = a_tip - TAU / 10.0;
            let a_r: f32 = a_tip + TAU / 10.0;
            let tip: Point = Point::new(cx + a_tip.cos() * r_out, cy + a_tip.sin() * r_out);
            let left: Point = Point::new(cx + a_l.cos() * r_in, cy + a_l.sin() * r_in);
            let right: Point = Point::new(cx + a_r.cos() * r_in, cy + a_r.sin() * r_in);
            ctx.fill_triangle(center, left, tip, col);
            ctx.fill_triangle(center, tip, right, col);
        }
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
                    UI_ALERT_CRIMSON,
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
                    UI_VITAL_ARMOR,
                );
                return;
            }
            _ => {}
        }
        if snap.get_damage_flash() > 0.02 {
            let a: u8 = (snap.get_damage_flash() * 84.0).clamp(0.0, 100.0) as u8;
            ctx.fill_rect(Rect::new(0.0, 0.0, w, h), Color::rgba(217, 72, 59, a));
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
            Self::draw_editorial_pill(
                ctx,
                Rect::new(bx, by, bw, 34.0),
                10.0,
                UI_SURFACE_MENU,
                UI_ALERT_CRIMSON,
            );
            let bar_w: f32 = (bw - 16.0) * snap.get_profile().get_busted_progress().clamp(0.0, 1.0);
            ctx.fill_rounded_rect(
                Rect::new(bx + 8.0, by + 24.0, (bw - 16.0).max(4.0), 4.0),
                UI_VITAL_TRACK,
                2.0,
            );
            if bar_w > 1.0 {
                ctx.fill_rounded_rect(
                    Rect::new(bx + 8.0, by + 24.0, bar_w.max(4.0), 4.0),
                    UI_ALERT_CRIMSON,
                    2.0,
                );
            }
            let warn_sz: f32 =
                Self::fit_text_size(HUD_ARREST_WARNING, (bw - 20.0).max(60.0), 12.0, 8.5);
            let warn_x: f32 = Self::centered_text_x(bx, bw, HUD_ARREST_WARNING, warn_sz);
            Self::draw_shadow_text(
                ctx,
                Point::new(warn_x, by + 5.0),
                HUD_ARREST_WARNING,
                warn_sz,
                UI_ACCENT_AMBER,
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
            ctx.fill_rect(
                Rect::new(cx - spread - 5.0, cy - 0.75, 5.0, 1.5),
                UI_INK_WHITE,
            );
            ctx.fill_rect(Rect::new(cx + spread, cy - 0.75, 5.0, 1.5), UI_INK_WHITE);
            ctx.fill_rect(
                Rect::new(cx - 0.75, cy - spread - 5.0, 1.5, 5.0),
                UI_INK_WHITE,
            );
            ctx.fill_rect(Rect::new(cx - 0.75, cy + spread, 1.5, 5.0), UI_INK_WHITE);
            if snap.get_profile().get_hitmarker_timer() > 0.01 {
                let crit: bool = snap.get_profile().get_hitmarker_crit();
                let hm: Color = if crit {
                    UI_ACCENT_AMBER
                } else {
                    UI_ALERT_CRIMSON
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
            && !snap.get_trainer_open()
        {
            let pw: f32 = Self::fit_panel_width(w, 24.0, 180.0, 380.0);
            let px: f32 = (w - pw) * 0.5;
            let py: f32 = h - 94.0 - snap.get_safe_bottom();
            Self::draw_editorial_pill(
                ctx,
                Rect::new(px, py, pw, 30.0),
                15.0,
                UI_SURFACE_PILL,
                UI_HAIRLINE,
            );
            let prompt_sz: f32 = Self::fit_text_size(snap.get_prompt_text(), pw - 24.0, 13.0, 9.5);
            let prompt_x: f32 = Self::centered_text_x(px, pw, snap.get_prompt_text(), prompt_sz);
            Self::draw_shadow_text(
                ctx,
                Point::new(prompt_x, py + 7.5),
                snap.get_prompt_text(),
                prompt_sz,
                UI_INK_IVORY,
            );
        }
        if !snap.get_achievement_banner().is_empty() {
            let aw: f32 = Self::fit_panel_width(w, 24.0, 200.0, 440.0);
            let ax: f32 = (w - aw) * 0.5;
            let ay: f32 = snap.get_safe_top() + 18.0;
            Self::draw_editorial_pill(
                ctx,
                Rect::new(ax, ay, aw, 42.0),
                12.0,
                UI_SURFACE_MENU,
                UI_ACCENT_AMBER_DIM,
            );
            let ach_sz: f32 = Self::fit_text_size(
                snap.get_achievement_banner(),
                (aw - 28.0).max(80.0),
                13.5,
                9.0,
            );
            let ach_x: f32 = Self::centered_text_x(ax, aw, snap.get_achievement_banner(), ach_sz);
            Self::draw_shadow_text(
                ctx,
                Point::new(ach_x, ay + (42.0 - ach_sz) * 0.5 - 1.0),
                snap.get_achievement_banner(),
                ach_sz,
                UI_ACCENT_AMBER,
            );
        }
        if !snap.get_toast_text().is_empty() {
            let tb: Rect = hud_layout.get_toast_bounds();
            let max_tw: f32 = tb.get_width().max(120.0);
            let pref_sz: f32 = if w < 480.0 { 11.5 } else { 12.5 };
            let font_sz: f32 =
                Self::fit_text_size(snap.get_toast_text(), max_tw - 24.0, pref_sz, 8.5);
            let text_w: f32 = Self::measure_text_width(snap.get_toast_text(), font_sz) + 28.0;
            let tw: f32 = Self::safe_clamp_f32(text_w, 160.0, max_tw);
            let tx: f32 = tb.get_x() + (tb.get_width() - tw) * 0.5;
            let ty: f32 = if snap.get_active_mission().is_some() && snap.get_touch_active() {
                hud_layout.get_mission_bounds().get_y() + 62.0
            } else {
                tb.get_y()
            };
            Self::draw_editorial_pill(
                ctx,
                Rect::new(tx, ty, tw, 32.0),
                16.0,
                UI_SURFACE_PILL,
                UI_HAIRLINE,
            );
            let text_x: f32 = Self::centered_text_x(tx, tw, snap.get_toast_text(), font_sz);
            Self::draw_shadow_text(
                ctx,
                Point::new(text_x, ty + (32.0 - font_sz) * 0.5 - 1.0),
                snap.get_toast_text(),
                font_sz,
                UI_ACCENT_AMBER,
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
            let pref_hint: f32 = if w < 520.0 { 10.5 } else { 11.5 };
            let hint_sz: f32 =
                Self::fit_text_size(HUD_CLICK_TO_LOCK, max_bw - 24.0, pref_hint, 8.0);
            let bw: f32 = Self::safe_clamp_f32(
                Self::measure_text_width(HUD_CLICK_TO_LOCK, hint_sz) + 32.0,
                160.0,
                max_bw,
            );
            let bx: f32 = (w - bw) * 0.5;
            let bot_pad: f32 = snap.get_safe_bottom();
            Self::draw_editorial_pill(
                ctx,
                Rect::new(bx, h - 42.0 - bot_pad, bw, 28.0),
                14.0,
                UI_SURFACE_HUD,
                UI_HAIRLINE,
            );
            let hint_x: f32 = Self::centered_text_x(bx, bw, HUD_CLICK_TO_LOCK, hint_sz);
            Self::draw_shadow_text(
                ctx,
                Point::new(hint_x, h - 35.0 - bot_pad),
                HUD_CLICK_TO_LOCK,
                hint_sz,
                UI_INK_MUTED,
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
            (rect.get_width() - 16.0).max(40.0),
            if layout.get_compact_fps() { 10.5 } else { 11.0 },
            8.5,
        );
        let pill_r: f32 = rect.get_height() * 0.5;
        Self::draw_editorial_pill(ctx, rect, pill_r, UI_SURFACE_HUD, UI_HAIRLINE);
        let ink: Color = if snap.get_active_cheats_count() > 0 {
            UI_ACCENT_AMBER
        } else {
            UI_INK_MUTED
        };
        Self::draw_shadow_text(
            ctx,
            Point::new(
                rect.get_x() + 10.0,
                rect.get_y() + (rect.get_height() - font_sz) * 0.5 - 1.0,
            ),
            &label,
            font_sz,
            ink,
        );
    }

    /// Draws the minimal translucent circular virtual joystick, pause button, and mobile action rings.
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
        let pause_rad: f32 = pause_r.get_width() * 0.5;
        ctx.fill_rounded_rect(pause_r, UI_SURFACE_TOUCH, pause_rad);
        ctx.stroke_rounded_rect(pause_r, 1.5, UI_HAIRLINE_STRONG, pause_rad);
        let pause_tx: f32 = Self::centered_text_x(
            pause_r.get_x(),
            pause_r.get_width(),
            TOUCH_LABEL_PAUSE,
            13.5,
        );
        Self::draw_shadow_text(
            ctx,
            Point::new(pause_tx, pause_r.get_y() + 11.0),
            TOUCH_LABEL_PAUSE,
            13.5,
            UI_INK_WHITE,
        );
        let in_veh: bool = snap.get_active_vehicle().is_some();
        let btns: [(Rect, &str, Color); 3] = [
            (
                layout.get_btn_fire_rect(),
                if in_veh {
                    TOUCH_LABEL_BRAKE
                } else {
                    TOUCH_LABEL_FIRE
                },
                if in_veh {
                    UI_ACCENT_AMBER_DIM
                } else {
                    UI_HAIRLINE_STRONG
                },
            ),
            (
                layout.get_btn_car_rect(),
                TOUCH_LABEL_CAR,
                UI_HAIRLINE_STRONG,
            ),
            (
                layout.get_btn_jump_rect(),
                if in_veh {
                    TOUCH_LABEL_FIRE
                } else {
                    TOUCH_LABEL_JUMP
                },
                UI_HAIRLINE_STRONG,
            ),
        ];
        for (rect, label, ring_col) in btns {
            let btn_rad: f32 = rect.get_width() * 0.5;
            ctx.fill_rounded_rect(rect, UI_SURFACE_TOUCH, btn_rad);
            ctx.stroke_rounded_rect(rect, 1.5, ring_col, btn_rad);
            let lbl_x: f32 = Self::centered_text_x(rect.get_x(), rect.get_width(), label, 11.0);
            Self::draw_shadow_text(
                ctx,
                Point::new(lbl_x, rect.get_y() + (rect.get_height() - 12.0) * 0.5),
                label,
                11.0,
                UI_INK_WHITE,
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
            let ring_col: Color = if active {
                UI_ACCENT_AMBER
            } else {
                UI_HAIRLINE_STRONG
            };
            let knob_col: Color = if active {
                UI_ACCENT_AMBER
            } else {
                UI_TOUCH_KNOB_IDLE
            };
            let outer_rect: Rect = Rect::new(ox - rad, oy - rad, rad * 2.0, rad * 2.0);
            ctx.fill_circle(Point::new(ox, oy), rad, UI_SURFACE_TOUCH);
            ctx.stroke_rounded_rect(outer_rect, 1.5, ring_col, rad);
            ctx.fill_rect(
                Rect::new(ox - 0.75, oy - rad + 7.0, 1.5, 5.0),
                UI_INK_SUBTLE,
            );
            ctx.fill_rect(
                Rect::new(ox - 0.75, oy + rad - 12.0, 1.5, 5.0),
                UI_INK_SUBTLE,
            );
            ctx.fill_rect(
                Rect::new(ox - rad + 7.0, oy - 0.75, 5.0, 1.5),
                UI_INK_SUBTLE,
            );
            ctx.fill_rect(
                Rect::new(ox + rad - 12.0, oy - 0.75, 5.0, 1.5),
                UI_INK_SUBTLE,
            );
            let kx: f32 = ox + vx * rad * 0.65;
            let ky: f32 = oy + vy * rad * 0.65;
            let kr: f32 = rad * 0.38;
            ctx.fill_circle(Point::new(kx, ky), kr, knob_col);
            ctx.stroke_rounded_rect(
                Rect::new(kx - kr, ky - kr, kr * 2.0, kr * 2.0),
                1.0,
                ring_col,
                kr,
            );
            if !active {
                let move_x: f32 = Self::centered_text_x(ox - rad, rad * 2.0, TOUCH_LABEL_MOVE, 9.0);
                Self::draw_shadow_text(
                    ctx,
                    Point::new(move_x, oy - 5.0),
                    TOUCH_LABEL_MOVE,
                    9.0,
                    UI_INK_WHITE,
                );
            }
        }
    }

    /// Draws the Minimal Editorial NYC Main Title & Lobby screen over the live 3D Manhattan overlook.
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
        let pw: f32 = card.get_width();
        ctx.fill_rounded_rect(
            Rect::new(
                px - 2.0,
                card.get_y() + 4.0,
                pw + 4.0,
                card.get_height() + 4.0,
            ),
            Color::rgba(8, 10, 12, 76),
            16.0,
        );
        Self::draw_editorial_pill(ctx, card, 14.0, UI_SURFACE_MENU, UI_HAIRLINE);
        let prot: Protagonist = snap.get_profile().get_protagonist();
        let [title_x, title_y]: [f32; 2] = layout.get_title_pos();
        let title_max_w: f32 = (pw - (title_x - px) * 2.0).max(120.0);
        let title_sz: f32 =
            Self::fit_text_size(LOBBY_TITLE, title_max_w, layout.get_title_size(), 15.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(title_x, title_y),
            LOBBY_TITLE,
            title_sz,
            UI_INK_IVORY,
        );
        let [sub_x, sub_y]: [f32; 2] = layout.get_subtitle_pos();
        let sub_sz: f32 =
            Self::fit_text_size(LOBBY_SUBTITLE, title_max_w, layout.get_subtitle_size(), 7.5);
        ctx.draw_text_str(
            Point::new(sub_x, sub_y),
            LOBBY_SUBTITLE,
            sub_sz,
            UI_INK_MUTED,
        );
        let has_continue: bool = layout.get_continue_rect().is_some();
        if let Some(cont_r) = layout.get_continue_rect() {
            let cont_lbl: &str = if touch {
                LOBBY_BTN_CONTINUE_MOBILE
            } else {
                LOBBY_BTN_CONTINUE
            };
            ctx.fill_rounded_rect(cont_r, UI_INK_IVORY, 10.0);
            let cont_sz: f32 = Self::fit_text_size(
                cont_lbl,
                (cont_r.get_width() - 16.0).max(60.0),
                if layout.get_compact_height() {
                    12.5
                } else {
                    14.5
                },
                9.0,
            );
            let cont_x: f32 =
                Self::centered_text_x(cont_r.get_x(), cont_r.get_width(), cont_lbl, cont_sz);
            ctx.draw_text_str(
                Point::new(
                    cont_x,
                    cont_r.get_y() + (cont_r.get_height() - cont_sz) * 0.5 - 1.0,
                ),
                cont_lbl,
                cont_sz,
                UI_INK_DARK,
            );
        }
        let play_r: Rect = layout.get_play_rect();
        let play_lbl: &str = if touch {
            LOBBY_BTN_PLAY_MOBILE
        } else {
            LOBBY_BTN_PLAY
        };
        if has_continue {
            Self::draw_editorial_pill(ctx, play_r, 10.0, UI_SURFACE_PILL, UI_ACCENT_AMBER_DIM);
        } else {
            ctx.fill_rounded_rect(play_r, UI_INK_IVORY, 10.0);
        }
        let play_sz: f32 = Self::fit_text_size(
            play_lbl,
            (play_r.get_width() - 16.0).max(60.0),
            if layout.get_compact_height() {
                13.0
            } else {
                14.5
            },
            9.5,
        );
        let play_x: f32 =
            Self::centered_text_x(play_r.get_x(), play_r.get_width(), play_lbl, play_sz);
        let play_ink: Color = if has_continue {
            UI_INK_IVORY
        } else {
            UI_INK_DARK
        };
        ctx.draw_text_str(
            Point::new(
                play_x,
                play_r.get_y() + (play_r.get_height() - play_sz) * 0.5 - 1.0,
            ),
            play_lbl,
            play_sz,
            play_ink,
        );
        let prot_r: Rect = layout.get_protagonist_rect();
        let char_hint: &str = if touch {
            LOBBY_HINT_CHAR_MOBILE
        } else {
            LOBBY_HINT_CHAR
        };
        Self::draw_editorial_pill(ctx, prot_r, 10.0, UI_SURFACE_PILL, UI_HAIRLINE);
        let prot_h: f32 = prot_r.get_height();
        let hint_sz: f32 =
            Self::fit_text_size(char_hint, (prot_r.get_width() - 20.0).max(60.0), 9.0, 7.5);
        ctx.draw_text_str(
            Point::new(prot_r.get_x() + 12.0, prot_r.get_y() + prot_h * 0.10),
            char_hint,
            hint_sz,
            UI_INK_SUBTLE,
        );
        let dot_y: f32 = prot_r.get_y() + prot_h * 0.42;
        ctx.fill_circle(
            Point::new(prot_r.get_x() + 16.0, dot_y),
            3.0,
            UI_ACCENT_AMBER,
        );
        ctx.draw_text_str(
            Point::new(prot_r.get_x() + 25.0, prot_r.get_y() + prot_h * 0.30),
            prot.name(),
            if layout.get_compact_height() {
                14.0
            } else {
                16.5
            },
            UI_INK_IVORY,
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
            Self::fit_text_size(&ab_line, (prot_r.get_width() - 24.0).max(60.0), 10.0, 8.0);
        ctx.draw_text_str(
            Point::new(prot_r.get_x() + 12.0, prot_r.get_y() + prot_h * 0.67),
            &ab_line,
            ab_sz,
            UI_INK_MUTED,
        );
        let dist_r: Rect = layout.get_district_rect();
        let dist_hint: &str = if touch {
            LOBBY_HINT_DISTRICT_MOBILE
        } else {
            LOBBY_HINT_DISTRICT
        };
        Self::draw_editorial_pill(ctx, dist_r, 10.0, UI_SURFACE_PILL, UI_HAIRLINE);
        let dh_sz: f32 =
            Self::fit_text_size(dist_hint, (dist_r.get_width() - 20.0).max(50.0), 9.0, 7.5);
        ctx.draw_text_str(
            Point::new(dist_r.get_x() + 12.0, dist_r.get_y() + 6.0),
            dist_hint,
            dh_sz,
            UI_INK_SUBTLE,
        );
        let dist_name: &str = snap.get_start_district().name();
        let dn_sz: f32 = Self::fit_text_size(
            dist_name,
            (dist_r.get_width() - 20.0).max(50.0),
            if layout.get_side_by_side_selectors() {
                13.5
            } else {
                15.5
            },
            10.0,
        );
        ctx.draw_text_str(
            Point::new(
                dist_r.get_x() + 12.0,
                dist_r.get_y() + dist_r.get_height() * 0.45,
            ),
            dist_name,
            dn_sz,
            UI_ACCENT_AMBER,
        );
        let wx_r: Rect = layout.get_weather_rect();
        let wx_hint: &str = if touch {
            LOBBY_HINT_WEATHER_MOBILE
        } else {
            LOBBY_HINT_WEATHER
        };
        Self::draw_editorial_pill(ctx, wx_r, 10.0, UI_SURFACE_PILL, UI_HAIRLINE);
        let wh_sz: f32 =
            Self::fit_text_size(wx_hint, (wx_r.get_width() - 20.0).max(50.0), 9.0, 7.5);
        ctx.draw_text_str(
            Point::new(wx_r.get_x() + 12.0, wx_r.get_y() + 6.0),
            wx_hint,
            wh_sz,
            UI_INK_SUBTLE,
        );
        let wx_name: &str = snap.get_weather().name();
        let wn_sz: f32 = Self::fit_text_size(
            wx_name,
            (wx_r.get_width() - 20.0).max(50.0),
            if layout.get_side_by_side_selectors() {
                13.5
            } else {
                15.5
            },
            10.0,
        );
        ctx.draw_text_str(
            Point::new(wx_r.get_x() + 12.0, wx_r.get_y() + wx_r.get_height() * 0.45),
            wx_name,
            wn_sz,
            UI_ACCENT_AMBER,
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
            Self::draw_editorial_pill(ctx, sr, 9.0, UI_SURFACE_BTN_SUBTLE, UI_HAIRLINE);
            let s_sz: f32 =
                Self::fit_text_size(label, (sr.get_width() - 12.0).max(40.0), 10.5, 8.0);
            let lbl_x: f32 = Self::centered_text_x(sr.get_x(), sr.get_width(), label, s_sz);
            ctx.draw_text_str(
                Point::new(lbl_x, sr.get_y() + (sr.get_height() - s_sz) * 0.5 - 1.0),
                label,
                s_sz,
                UI_INK_IVORY,
            );
        }
        let foot_text: &str = if touch {
            LOBBY_FOOTER_MOBILE
        } else {
            LOBBY_FOOTER
        };
        let foot_r: Rect = layout.get_footer_rect();
        Self::draw_editorial_pill(ctx, foot_r, 13.0, UI_SURFACE_PILL, UI_HAIRLINE);
        let foot_sz: f32 =
            Self::fit_text_size(foot_text, (foot_r.get_width() - 16.0).max(60.0), 11.0, 8.0);
        let foot_tx: f32 =
            Self::centered_text_x(foot_r.get_x(), foot_r.get_width(), foot_text, foot_sz);
        ctx.draw_text_str(
            Point::new(
                foot_tx,
                foot_r.get_y() + (foot_r.get_height() - foot_sz) * 0.5 - 1.0,
            ),
            foot_text,
            foot_sz,
            UI_INK_MUTED,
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::pause_modal_metrics(vp_w, vp_h);
        Self::draw_editorial_pill(
            ctx,
            Rect::new(mx, my, mw, mh),
            16.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        let title_sz: f32 = Self::fit_text_size(PAUSE_TITLE, (mw - 40.0).max(80.0), 17.5, 12.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(mx + 20.0, my + 16.0),
            PAUSE_TITLE,
            title_sz,
            UI_INK_IVORY,
        );
        let rows: [&str; 7] = [
            PAUSE_BTN_RESUME,
            PAUSE_BTN_SAVES,
            PAUSE_BTN_TRAINER,
            PAUSE_BTN_PHOTO,
            PAUSE_BTN_SETTINGS,
            PAUSE_BTN_ACHIEVEMENTS,
            PAUSE_BTN_LOBBY,
        ];
        let btn_h: f32 = (row_pitch - 6.0).clamp(20.0, 38.0);
        for (i, label) in rows.iter().enumerate() {
            let ry: f32 = rows_y + i as f32 * row_pitch;
            let row_rect: Rect = Rect::new(mx + 20.0, ry, mw - 40.0, btn_h);
            let txt_col: Color = if i == 0 {
                ctx.fill_rounded_rect(row_rect, UI_INK_IVORY, 9.0);
                UI_INK_DARK
            } else if i == 2 {
                Self::draw_editorial_pill(
                    ctx,
                    row_rect,
                    9.0,
                    UI_SURFACE_ROW_ACTIVE,
                    UI_ACCENT_AMBER_DIM,
                );
                UI_ACCENT_AMBER
            } else if i == 6 {
                Self::draw_editorial_pill(ctx, row_rect, 9.0, UI_ALERT_CRIMSON_BG, UI_HAIRLINE);
                UI_INK_WHITE
            } else {
                Self::draw_editorial_pill(ctx, row_rect, 9.0, UI_SURFACE_ROW, UI_HAIRLINE);
                UI_INK_IVORY
            };
            let r_sz: f32 = Self::fit_text_size(label, (mw - 60.0).max(80.0), 13.0, 9.5);
            ctx.draw_text_str(
                Point::new(mx + 32.0, ry + (btn_h - r_sz) * 0.5 - 1.0),
                label,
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
        let info_sz: f32 = Self::fit_text_size(&info, (mw - 40.0).max(80.0), 10.5, 8.0);
        ctx.draw_text_str(
            Point::new(mx + 20.0, my + mh - 20.0),
            &info,
            info_sz,
            UI_INK_SUBTLE,
        );
    }

    /// Draws the interactive 7-tab Built-In Manhattan Trainer overlay (`HOME` / `~`).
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
        Self::draw_editorial_pill(
            ctx,
            Rect::new(tx, ty, tw, th),
            14.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        Self::draw_shadow_text(
            ctx,
            Point::new(tx + 16.0, ty + 14.0),
            TRAINER_TITLE,
            16.5,
            UI_INK_IVORY,
        );
        let badge: String = format!("ACTIVE: {}", snap.get_active_cheats_count());
        let badge_w: f32 = Self::measure_text_width(&badge, 11.5);
        ctx.draw_text_str(
            Point::new(tx + tw - 18.0 - badge_w, ty + 16.0),
            &badge,
            11.5,
            UI_ACCENT_AMBER,
        );
        let tab_y: f32 = ty + 44.0;
        let tab_w: f32 = (tw - 32.0) / ALL_CHEAT_TABS.len() as f32;
        for (i, tab) in ALL_CHEAT_TABS.iter().enumerate() {
            let rx: f32 = tx + 16.0 + i as f32 * tab_w;
            let active: bool = *tab == snap.get_trainer_tab();
            let tab_r: Rect = Rect::new(rx, tab_y, tab_w - 3.0, 26.0);
            if active {
                ctx.fill_rounded_rect(tab_r, UI_INK_IVORY, 7.0);
            } else {
                Self::draw_editorial_pill(ctx, tab_r, 7.0, UI_SURFACE_ROW, UI_HAIRLINE);
            }
            let t_lbl: &str = tab.name();
            let t_x: f32 = Self::centered_text_x(rx, tab_w - 3.0, t_lbl, 9.5);
            ctx.draw_text_str(
                Point::new(t_x, tab_y + 7.0),
                t_lbl,
                9.5,
                if active { UI_INK_DARK } else { UI_INK_MUTED },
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
            let row_r: Rect = Rect::new(tx + 16.0, ry, tw - 32.0, 26.0);
            if selected {
                Self::draw_editorial_pill(
                    ctx,
                    row_r,
                    7.0,
                    UI_SURFACE_ROW_ACTIVE,
                    UI_ACCENT_AMBER_DIM,
                );
            } else {
                ctx.fill_rounded_rect(row_r, UI_SURFACE_ROW, 7.0);
            }
            ctx.draw_text_str(
                Point::new(tx + 24.0, ry + 6.0),
                item.get_label(),
                12.5,
                if selected { UI_INK_WHITE } else { UI_INK_IVORY },
            );
            let is_toggle: bool = item.get_action().is_toggle();
            let (status_txt, status_col): (&str, Color) = if is_toggle {
                if item.get_active() {
                    (TRAINER_BADGE_ON, UI_VITAL_HEALTH)
                } else if selected {
                    (TRAINER_BADGE_OFF, UI_INK_IVORY)
                } else {
                    (TRAINER_BADGE_OFF, UI_INK_SUBTLE)
                }
            } else {
                (TRAINER_BADGE_RUN, UI_ACCENT_AMBER)
            };
            let st_w: f32 = Self::measure_text_width(status_txt, 11.5);
            ctx.draw_text_str(
                Point::new(tx + tw - 24.0 - st_w, ry + 6.0),
                status_txt,
                11.5,
                status_col,
            );
        }
        let code_sz: f32 = Self::fit_text_size(TRAINER_CODE_HINT, (tw - 32.0).max(80.0), 9.5, 7.5);
        ctx.draw_text_str(
            Point::new(tx + 16.0, ty + th - 42.0),
            TRAINER_CODE_HINT,
            code_sz,
            UI_ACCENT_AMBER_DIM,
        );
        let foot_sz: f32 = Self::fit_text_size(TRAINER_FOOTER, (tw - 32.0).max(80.0), 10.0, 7.5);
        ctx.draw_text_str(
            Point::new(tx + 16.0, ty + th - 22.0),
            TRAINER_FOOTER,
            foot_sz,
            UI_INK_SUBTLE,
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::settings_modal_metrics(vp_w, vp_h);
        Self::draw_editorial_pill(
            ctx,
            Rect::new(mx, my, mw, mh),
            16.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        let title_sz: f32 = Self::fit_text_size(SETTINGS_TITLE, (mw - 40.0).max(80.0), 16.5, 11.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(mx + 20.0, my + 16.0),
            SETTINGS_TITLE,
            title_sz,
            UI_INK_IVORY,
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
            let row_r: Rect = Rect::new(mx + 20.0, ry, mw - 40.0, row_h);
            if sel {
                Self::draw_editorial_pill(
                    ctx,
                    row_r,
                    7.0,
                    UI_SURFACE_ROW_ACTIVE,
                    UI_ACCENT_AMBER_DIM,
                );
            } else {
                ctx.fill_rounded_rect(row_r, UI_SURFACE_ROW, 7.0);
            }
            ctx.draw_text_str(
                Point::new(mx + 30.0, ry + (row_h - row_font) * 0.5 - 1.0),
                name,
                row_font,
                if sel { UI_INK_WHITE } else { UI_INK_IVORY },
            );
            let val_txt: String = format!("< {} >", val);
            let val_w: f32 = Self::measure_text_width(&val_txt, row_font);
            ctx.draw_text_str(
                Point::new(mx + mw - 30.0 - val_w, ry + (row_h - row_font) * 0.5 - 1.0),
                &val_txt,
                row_font,
                UI_ACCENT_AMBER,
            );
        }
        let foot_sz: f32 = Self::fit_text_size(SETTINGS_FOOTER, (mw - 28.0).max(80.0), 10.5, 8.0);
        let foot_x: f32 = Self::centered_text_x(mx, mw, SETTINGS_FOOTER, foot_sz);
        ctx.draw_text_str(
            Point::new(foot_x, my + mh - 22.0),
            SETTINGS_FOOTER,
            foot_sz,
            UI_INK_SUBTLE,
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let (mx, my, mw, mh, rows_y, row_pitch): (f32, f32, f32, f32, f32, f32) =
            Self::save_slots_modal_metrics(vp_w, vp_h);
        Self::draw_editorial_pill(
            ctx,
            Rect::new(mx, my, mw, mh),
            16.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        let title_sz: f32 = Self::fit_text_size(SAVES_TITLE, (mw - 40.0).max(80.0), 17.0, 11.5);
        Self::draw_shadow_text(
            ctx,
            Point::new(mx + 20.0, my + 16.0),
            SAVES_TITLE,
            title_sz,
            UI_INK_IVORY,
        );
        let summaries: [SaveSlotSummary; SAVE_SLOT_COUNT] = snap.get_save_summaries();
        let row_h: f32 = (row_pitch - 8.0).clamp(34.0, 58.0);
        for (i, summary) in summaries.iter().enumerate() {
            let ry: f32 = rows_y + i as f32 * row_pitch;
            let sel: bool = i == snap.get_save_cursor();
            let row_r: Rect = Rect::new(mx + 20.0, ry, mw - 40.0, row_h);
            if sel {
                Self::draw_editorial_pill(
                    ctx,
                    row_r,
                    9.0,
                    UI_SURFACE_ROW_ACTIVE,
                    UI_ACCENT_AMBER_DIM,
                );
            } else {
                Self::draw_editorial_pill(ctx, row_r, 9.0, UI_SURFACE_ROW, UI_HAIRLINE);
            }
            let header: String = if i == 0 {
                SAVES_SLOT_AUTO.to_string()
            } else {
                format!("SLOT {}", i)
            };
            ctx.draw_text_str(
                Point::new(mx + 30.0, ry + 7.0),
                &header,
                11.5,
                UI_ACCENT_AMBER,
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
            ctx.draw_text_str(
                Point::new(mx + 30.0, ry + row_h * 0.52),
                &detail,
                det_sz,
                if summary.get_occupied() {
                    UI_INK_IVORY
                } else {
                    UI_INK_SUBTLE
                },
            );
        }
        let foot_sz: f32 = Self::fit_text_size(SAVES_FOOTER, (mw - 36.0).max(80.0), 10.5, 8.0);
        ctx.draw_text_str(
            Point::new(mx + 20.0, my + mh - 22.0),
            SAVES_FOOTER,
            foot_sz,
            UI_INK_SUBTLE,
        );
    }

    /// Draws the 12-achievement progress showcase modal.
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 240.0, 680.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 240.0, 448.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        Self::draw_editorial_pill(
            ctx,
            Rect::new(mx, my, mw, mh),
            16.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        let mask: u32 = snap.get_achievements_mask();
        let header: String = format!(
            "{}  ({}/12)",
            ACH_MODAL_TITLE,
            AchievementId::count_unlocked(mask)
        );
        let hdr_sz: f32 = Self::fit_text_size(&header, (mw - 40.0).max(80.0), 16.5, 11.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(mx + 20.0, my + 16.0),
            &header,
            hdr_sz,
            UI_INK_IVORY,
        );
        let col_w: f32 = (mw - 52.0) * 0.5;
        let row_pitch: f32 = ((mh - 74.0) / 6.0).clamp(28.0, 58.0);
        let card_h: f32 = (row_pitch - 6.0).clamp(22.0, 50.0);
        for (i, ach) in ALL_ACHIEVEMENTS.iter().enumerate() {
            let col: usize = i % 2;
            let row: usize = i / 2;
            let cx: f32 = mx + 20.0 + col as f32 * (col_w + 12.0);
            let cy: f32 = my + 48.0 + row as f32 * row_pitch;
            let unlocked: bool = AchievementId::is_unlocked(mask, *ach);
            let card_r: Rect = Rect::new(cx, cy, col_w, card_h);
            if unlocked {
                Self::draw_editorial_pill(
                    ctx,
                    card_r,
                    8.0,
                    UI_SURFACE_ROW_ACTIVE,
                    UI_ACCENT_AMBER_DIM,
                );
            } else {
                Self::draw_editorial_pill(ctx, card_r, 8.0, UI_SURFACE_ROW, UI_HAIRLINE);
            }
            let ach_title_sz: f32 =
                Self::fit_text_size(ach.title(), (col_w - 66.0).max(40.0), 11.5, 8.5);
            ctx.draw_text_str(
                Point::new(cx + 8.0, cy + 5.0),
                ach.title(),
                ach_title_sz,
                if unlocked {
                    UI_ACCENT_AMBER
                } else {
                    UI_INK_MUTED
                },
            );
            ctx.draw_text_str(
                Point::new(cx + col_w - 60.0, cy + 5.5),
                if unlocked {
                    ACH_STATUS_UNLOCKED
                } else {
                    ACH_STATUS_LOCKED
                },
                8.5,
                if unlocked {
                    UI_VITAL_HEALTH
                } else {
                    UI_INK_SUBTLE
                },
            );
            if card_h >= 34.0 {
                let desc_sz: f32 =
                    Self::fit_text_size(ach.description(), (col_w - 16.0).max(40.0), 9.0, 7.5);
                ctx.draw_text_str(
                    Point::new(cx + 8.0, cy + card_h * 0.54),
                    ach.description(),
                    desc_sz,
                    UI_INK_MUTED,
                );
            }
        }
        ctx.draw_text_str(
            Point::new(mx + 20.0, my + mh - 20.0),
            ACH_MODAL_FOOTER,
            10.5,
            UI_INK_SUBTLE,
        );
    }

    /// Draws the 12-slot radial Weapon Wheel overlay (`Q`).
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let cx: f32 = vp_w * 0.5;
        let cy: f32 = vp_h * 0.5;
        let ring_r: f32 = Self::safe_clamp_f32(vp_w.min(vp_h) * 0.29, 78.0, 196.0);
        let outer_r: f32 = ring_r + 48.0;
        ctx.fill_circle(Point::new(cx, cy), outer_r, UI_SURFACE_MENU);
        ctx.stroke_rounded_rect(
            Rect::new(cx - outer_r, cy - outer_r, outer_r * 2.0, outer_r * 2.0),
            1.5,
            UI_HAIRLINE,
            outer_r,
        );
        ctx.fill_circle(Point::new(cx, cy), 82.0, UI_SURFACE_PILL);
        ctx.stroke_rounded_rect(
            Rect::new(cx - 82.0, cy - 82.0, 164.0, 164.0),
            1.0,
            UI_HAIRLINE,
            82.0,
        );
        let active_idx: usize = combat.get_active_slot();
        for i in 0..WEAPON_SLOT_COUNT {
            let ang: f32 = (i as f32 / WEAPON_SLOT_COUNT as f32) * TAU - FRAC_PI_2;
            let sx: f32 = cx + ang.cos() * ring_r;
            let sy: f32 = cy + ang.sin() * ring_r;
            let selected: bool = i == active_idx;
            let bw: f32 = 108.0;
            let bh: f32 = 34.0;
            let slot_r: Rect = Rect::new(sx - bw * 0.5, sy - bh * 0.5, bw, bh);
            if selected {
                ctx.fill_rounded_rect(slot_r, UI_INK_IVORY, 9.0);
            } else {
                Self::draw_editorial_pill(ctx, slot_r, 9.0, UI_SURFACE_PILL, UI_HAIRLINE);
            }
            let slot: WeaponSlot = combat.get_slots()[i];
            let lbl: String = format!("[{}] {}", i + 1, slot.get_kind().name());
            ctx.draw_text_str(
                Point::new(sx - bw * 0.5 + 8.0, sy - 6.0),
                &lbl,
                10.0,
                if selected { UI_INK_DARK } else { UI_INK_IVORY },
            );
        }
        let active_wep: WeaponSlot = combat.active_weapon();
        let wep_name: &str = active_wep.get_kind().name();
        let wn_x: f32 = Self::centered_text_x(cx - 74.0, 148.0, wep_name, 13.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(wn_x, cy - 34.0),
            wep_name,
            13.0,
            UI_ACCENT_AMBER,
        );
        let dmg_frac: f32 = (active_wep.get_kind().damage() / 160.0).clamp(0.1, 1.0);
        let rpm_frac: f32 =
            (0.12 / active_wep.get_kind().fire_interval().max(0.04)).clamp(0.1, 1.0);
        ctx.fill_rounded_rect(
            Rect::new(cx - 60.0, cy - 4.0, 120.0, 5.0),
            UI_VITAL_TRACK,
            2.5,
        );
        ctx.fill_rounded_rect(
            Rect::new(cx - 60.0, cy - 4.0, (120.0 * dmg_frac).max(5.0), 5.0),
            UI_ACCENT_AMBER,
            2.5,
        );
        ctx.fill_rounded_rect(
            Rect::new(cx - 60.0, cy + 12.0, 120.0, 5.0),
            UI_VITAL_TRACK,
            2.5,
        );
        ctx.fill_rounded_rect(
            Rect::new(cx - 60.0, cy + 12.0, (120.0 * rpm_frac).max(5.0), 5.0),
            UI_VITAL_HEALTH,
            2.5,
        );
        let title_x: f32 = Self::centered_text_x(0.0, vp_w, WHEEL_TITLE, 14.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(title_x, (cy - outer_r - 28.0).max(16.0)),
            WHEEL_TITLE,
            14.0,
            UI_INK_IVORY,
        );
        let sub_x: f32 = Self::centered_text_x(0.0, vp_w, WHEEL_SUBTITLE, 11.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(sub_x, (cy + outer_r + 12.0).min(vp_h - 24.0)),
            WHEEL_SUBTITLE,
            11.0,
            UI_INK_MUTED,
        );
    }

    /// Draws the minimal cinematic Photo Mode studio framing guides and bottom control pill.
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
        let pad: f32 = 24.0;
        let len: f32 = 22.0;
        ctx.fill_rect(Rect::new(pad, pad, len, 1.5), UI_INK_MUTED);
        ctx.fill_rect(Rect::new(pad, pad, 1.5, len), UI_INK_MUTED);
        ctx.fill_rect(Rect::new(vp_w - pad - len, pad, len, 1.5), UI_INK_MUTED);
        ctx.fill_rect(Rect::new(vp_w - pad - 1.5, pad, 1.5, len), UI_INK_MUTED);
        ctx.fill_rect(Rect::new(pad, vp_h - pad - 1.5, len, 1.5), UI_INK_MUTED);
        ctx.fill_rect(Rect::new(pad, vp_h - pad - len, 1.5, len), UI_INK_MUTED);
        ctx.fill_rect(
            Rect::new(vp_w - pad - len, vp_h - pad - 1.5, len, 1.5),
            UI_INK_MUTED,
        );
        ctx.fill_rect(
            Rect::new(vp_w - pad - 1.5, vp_h - pad - len, 1.5, len),
            UI_INK_MUTED,
        );
        let photo: PhotoModeState = snap.get_photo();
        let bw: f32 = Self::fit_panel_width(vp_w, 24.0, 200.0, 920.0);
        let bx: f32 = (vp_w - bw) * 0.5;
        let by: f32 = vp_h - 76.0 - snap.get_safe_bottom();
        Self::draw_editorial_pill(
            ctx,
            Rect::new(bx, by, bw, 58.0),
            14.0,
            UI_SURFACE_PILL,
            UI_HAIRLINE,
        );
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
        let hdr_sz: f32 = Self::fit_text_size(&header, (bw - 28.0).max(80.0), 12.5, 9.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(bx + 16.0, by + 10.0),
            &header,
            hdr_sz,
            UI_ACCENT_AMBER,
        );
        let ctl_sz: f32 = Self::fit_text_size(PHOTO_CONTROLS, (bw - 28.0).max(80.0), 10.5, 7.5);
        ctx.draw_text_str(
            Point::new(bx + 16.0, by + 33.0),
            PHOTO_CONTROLS,
            ctl_sz,
            UI_INK_MUTED,
        );
    }

    /// Draws the full-screen Wasted or Busted editorial banner.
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let bh: f32 = 136.0;
        let by: f32 = (vp_h - bh) * 0.5;
        ctx.fill_rect(Rect::new(0.0, by, vp_w, bh), UI_SURFACE_MENU);
        ctx.fill_rect(Rect::new(0.0, by, vp_w, 1.0), UI_HAIRLINE);
        ctx.fill_rect(Rect::new(0.0, by + bh - 1.0, vp_w, 1.0), UI_HAIRLINE);
        let title_sz: f32 = Self::fit_text_size(title, (vp_w - 32.0).max(100.0), 44.0, 24.0);
        let title_x: f32 = Self::centered_text_x(0.0, vp_w, title, title_sz);
        Self::draw_shadow_text(ctx, Point::new(title_x, by + 24.0), title, title_sz, accent);
        let sub_sz: f32 = Self::fit_text_size(sub, (vp_w - 32.0).max(100.0), 15.0, 10.0);
        let sub_x: f32 = Self::centered_text_x(0.0, vp_w, sub, sub_sz);
        Self::draw_shadow_text(ctx, Point::new(sub_x, by + 88.0), sub, sub_sz, UI_INK_IVORY);
    }

    /// Draws the circular dark-slate Manhattan GPS radar minimap, clipped map layers, directional triangle, and hairline vitals.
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
        let rad: f32 = sz * 0.5;
        let cx: f32 = map_x + rad;
        let cy: f32 = map_y + rad;
        let r_inner: f32 = (rad - 3.0).max(8.0);
        ctx.fill_circle(Point::new(cx, cy + 1.5), rad + 1.0, UI_RADAR_SHADOW);
        ctx.fill_circle(Point::new(cx, cy), rad, UI_SURFACE_RADAR);
        let ppos: [f32; 3] = snap.get_player_pos();
        let scale: f32 = r_inner / MINIMAP_WORLD_RADIUS;
        let ocean_sx: f32 = cx + (OCEAN_START_X - ppos[0]) * scale;
        let beach_sx: f32 = cx + (BEACH_START_X - ppos[0]) * scale;
        if beach_sx < cx + r_inner || ocean_sx < cx + r_inner {
            let strip_h: f32 = 2.0;
            let strip_count: usize = ((r_inner * 2.0) / strip_h).ceil() as usize;
            for si in 0..strip_count {
                let sy: f32 = (cy - r_inner) + si as f32 * strip_h;
                let sh: f32 = (cy + r_inner - sy).min(strip_h + 0.5).max(0.0);
                if sh <= 0.05 {
                    continue;
                }
                let mid_dy: f32 = (sy + sh * 0.5) - cy;
                let chord: f32 = (r_inner * r_inner - mid_dy * mid_dy).max(0.0).sqrt();
                let left_edge: f32 = cx - chord;
                let right_edge: f32 = cx + chord;
                let rx0: f32 = ocean_sx.clamp(left_edge, right_edge);
                if rx0 < right_edge {
                    ctx.fill_rect(Rect::new(rx0, sy, right_edge - rx0, sh), RADAR_RIVER);
                }
                let ex0: f32 = beach_sx.clamp(left_edge, right_edge);
                let ex1: f32 = ocean_sx.clamp(left_edge, right_edge);
                if ex0 < ex1 {
                    ctx.fill_rect(Rect::new(ex0, sy, ex1 - ex0, sh), RADAR_ESPLANADE);
                }
            }
        }
        for &rc in city.get_road_coords() {
            let rx: f32 = cx + (rc - ppos[0]) * scale;
            let dx_r: f32 = rx - cx;
            if dx_r.abs() < r_inner - 1.5 {
                let half_len: f32 = (r_inner * r_inner - dx_r * dx_r).max(0.0).sqrt();
                ctx.fill_rect(
                    Rect::new(rx - 1.25, cy - half_len, 2.5, half_len * 2.0),
                    RADAR_ROAD,
                );
            }
            let rz: f32 = cy - (rc - ppos[2]) * scale;
            let dy_r: f32 = rz - cy;
            if dy_r.abs() < r_inner - 1.5 {
                let half_len: f32 = (r_inner * r_inner - dy_r * dy_r).max(0.0).sqrt();
                ctx.fill_rect(
                    Rect::new(cx - half_len, rz - 1.25, half_len * 2.0, 2.5),
                    RADAR_ROAD,
                );
            }
        }
        let route: &[[f32; 2]] = snap.get_gps_route().as_slice();
        if route.len() >= 2 {
            let r_route: f32 = (r_inner - 2.0).max(4.0);
            for seg in route.windows(2) {
                let x0: f32 = cx + (seg[0][0] - ppos[0]) * scale;
                let y0: f32 = cy - (seg[0][1] - ppos[2]) * scale;
                let x1: f32 = cx + (seg[1][0] - ppos[0]) * scale;
                let y1: f32 = cy - (seg[1][1] - ppos[2]) * scale;
                let vx: f32 = x1 - x0;
                let vy: f32 = y1 - y0;
                let a: f32 = vx * vx + vy * vy;
                if a <= 1e-4 {
                    continue;
                }
                let ox: f32 = x0 - cx;
                let oy: f32 = y0 - cy;
                let b: f32 = 2.0 * (ox * vx + oy * vy);
                let c: f32 = ox * ox + oy * oy - r_route * r_route;
                let disc: f32 = b * b - 4.0 * a * c;
                if disc >= 0.0 {
                    let sq: f32 = disc.sqrt();
                    let t0: f32 = ((-b - sq) / (2.0 * a)).clamp(0.0, 1.0);
                    let t1: f32 = ((-b + sq) / (2.0 * a)).clamp(0.0, 1.0);
                    if t1 > t0 {
                        ctx.draw_line(
                            Point::new(x0 + vx * t0, y0 + vy * t0),
                            Point::new(x0 + vx * t1, y0 + vy * t1),
                            2.5,
                            UI_ACCENT_AMBER,
                        );
                    }
                }
            }
        }
        for svc in city.get_services() {
            let sp: [f32; 3] = svc.get_pos();
            let sx: f32 = cx + (sp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (sp[2] - ppos[2]) * scale;
            if Self::is_inside_disc(cx, cy, r_inner - 3.5, sx, sy) {
                let col: Color = match svc.get_kind() {
                    ServiceKind::PayNSpray => UI_VITAL_ARMOR,
                    ServiceKind::AmmuNation => UI_ACCENT_AMBER,
                    ServiceKind::Helipad => UI_INK_IVORY,
                    ServiceKind::Safehouse => UI_VITAL_HEALTH,
                    ServiceKind::MissionStart => UI_ACCENT_AMBER,
                };
                ctx.fill_circle(Point::new(sx, sy), 3.2, col);
            }
        }
        for pickup in snap.get_pickups() {
            if !pickup.get_active() {
                continue;
            }
            let pp: [f32; 3] = pickup.get_pos();
            let sx: f32 = cx + (pp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (pp[2] - ppos[2]) * scale;
            if Self::is_inside_disc(cx, cy, r_inner - 2.5, sx, sy) {
                ctx.fill_circle(Point::new(sx, sy), 1.6, UI_VITAL_HEALTH);
            }
        }
        for v in vehicles.get_vehicles() {
            if v.get_destroyed() {
                continue;
            }
            let vp: [f32; 3] = v.get_pos();
            let sx: f32 = cx + (vp[0] - ppos[0]) * scale;
            let sy: f32 = cy - (vp[2] - ppos[2]) * scale;
            if Self::is_inside_disc(cx, cy, r_inner - 2.5, sx, sy) {
                let col: Color = if v.get_role() == VehicleRole::PolicePursuit {
                    if snap.get_anim_time().sin() >= 0.0 {
                        UI_ALERT_CRIMSON
                    } else {
                        RADAR_POLICE_BLUE
                    }
                } else {
                    RADAR_VEHICLE
                };
                ctx.fill_circle(Point::new(sx, sy), 2.0, col);
            }
        }
        for p in npcs.get_peds() {
            let hostile_blip: bool =
                p.get_role() == PedRole::BountyTarget || p.get_role() == PedRole::Raider;
            if !p.get_alive() || !hostile_blip {
                continue;
            }
            let pp: [f32; 3] = p.get_pos();
            let (sx, sy): (f32, f32) = Self::clamp_to_disc(
                cx,
                cy,
                r_inner - 4.0,
                cx + (pp[0] - ppos[0]) * scale,
                cy - (pp[2] - ppos[2]) * scale,
            );
            ctx.fill_circle(Point::new(sx, sy), 3.6, UI_ALERT_CRIMSON);
        }
        if let Some(wp) = snap.get_custom_waypoint() {
            let (sx, sy): (f32, f32) = Self::clamp_to_disc(
                cx,
                cy,
                r_inner - 4.0,
                cx + (wp[0] - ppos[0]) * scale,
                cy - (wp[1] - ppos[2]) * scale,
            );
            ctx.fill_circle(Point::new(sx, sy), 4.2, UI_INK_WHITE);
            ctx.fill_circle(Point::new(sx, sy), 2.4, UI_ACCENT_AMBER);
        }
        if let Some(mission) = snap.get_active_mission() {
            let tp: [f32; 3] = mission.get_target_pos();
            let (sx, sy): (f32, f32) = Self::clamp_to_disc(
                cx,
                cy,
                r_inner - 4.5,
                cx + (tp[0] - ppos[0]) * scale,
                cy - (tp[2] - ppos[2]) * scale,
            );
            ctx.fill_circle(Point::new(sx, sy), 4.5, UI_ACCENT_AMBER);
        }
        let dir_x: f32 = snap.get_player_yaw().sin();
        let dir_y: f32 = -snap.get_player_yaw().cos();
        let perp_x: f32 = -dir_y;
        let perp_y: f32 = dir_x;
        let tip: Point = Point::new(cx + dir_x * 8.5, cy + dir_y * 8.5);
        let wing_l: Point = Point::new(
            cx - dir_x * 5.0 + perp_x * 5.0,
            cy - dir_y * 5.0 + perp_y * 5.0,
        );
        let wing_r: Point = Point::new(
            cx - dir_x * 5.0 - perp_x * 5.0,
            cy - dir_y * 5.0 - perp_y * 5.0,
        );
        ctx.fill_triangle(
            Point::new(tip.get_x(), tip.get_y() + 1.0),
            Point::new(wing_l.get_x(), wing_l.get_y() + 1.0),
            Point::new(wing_r.get_x(), wing_r.get_y() + 1.0),
            UI_SHADOW_TEXT,
        );
        ctx.fill_triangle(tip, wing_l, wing_r, UI_INK_WHITE);
        ctx.stroke_rounded_rect(map_r, 1.5, UI_HAIRLINE, rad);
        ctx.fill_circle(Point::new(cx, map_y), 8.5, UI_SURFACE_MENU);
        ctx.stroke_rounded_rect(
            Rect::new(cx - 8.5, map_y - 8.5, 17.0, 17.0),
            1.0,
            UI_HAIRLINE,
            8.5,
        );
        let n_x: f32 = Self::centered_text_x(cx - 8.5, 17.0, MINIMAP_COMPASS_N, 9.0);
        ctx.draw_text_str(
            Point::new(n_x, map_y - 5.5),
            MINIMAP_COMPASS_N,
            9.0,
            UI_INK_IVORY,
        );
        let vitals_r: Rect = layout.get_vitals_rect();
        let bar_h: f32 = ((vitals_r.get_height() - 4.0) * 0.5).clamp(9.0, 11.5);
        let bar_y1: f32 = vitals_r.get_y() + 2.0;
        let bar_y2: f32 = bar_y1 + bar_h + 4.0;
        let half_w: f32 = (sz - 6.0) * 0.5;
        let bar_font: f32 = if sz < 130.0 { 7.5 } else { 8.5 };
        let hp_frac: f32 = (snap.get_health() / 100.0).clamp(0.0, 1.0);
        let ar_frac: f32 = (snap.get_armor() / 100.0).clamp(0.0, 1.0);
        let stm_frac: f32 = (snap.get_profile().get_stamina() / MAX_STAMINA).clamp(0.0, 1.0);
        let sp_frac: f32 =
            (snap.get_profile().get_special_meter() / MAX_SPECIAL_METER).clamp(0.0, 1.0);
        let hp_fill: Color = if hp_frac < 0.25 {
            UI_ALERT_CRIMSON
        } else {
            UI_VITAL_HEALTH
        };
        let ar_x: f32 = map_x + half_w + 6.0;
        let spec_lbl: &str = if snap.get_touch_active() {
            HUD_LABEL_SPECIAL_MOBILE
        } else {
            HUD_LABEL_SPECIAL
        };
        let bars: [(f32, f32, f32, Color, &str); 4] = [
            (map_x, bar_y1, hp_frac, hp_fill, HUD_LABEL_HP),
            (ar_x, bar_y1, ar_frac, UI_VITAL_ARMOR, HUD_LABEL_ARMOR),
            (map_x, bar_y2, stm_frac, UI_INK_IVORY, HUD_LABEL_STAMINA),
            (ar_x, bar_y2, sp_frac, UI_ACCENT_AMBER, spec_lbl),
        ];
        for (bx, by, frac, fill_col, lbl) in bars {
            let track: Rect = Rect::new(bx, by, half_w, bar_h);
            ctx.fill_rounded_rect(track, UI_VITAL_TRACK, 4.0);
            if frac > 0.01 {
                let fw: f32 = (half_w * frac).clamp(4.0, half_w);
                ctx.fill_rounded_rect(Rect::new(bx, by, fw, bar_h), fill_col, 4.0);
            }
            ctx.stroke_rounded_rect(track, 1.0, UI_HAIRLINE, 4.0);
            ctx.draw_text_str(
                Point::new(bx + 5.0, by + (bar_h - bar_font) * 0.5 - 0.5),
                lbl,
                bar_font,
                if frac >= 0.48 {
                    UI_INK_DARK
                } else {
                    UI_INK_IVORY
                },
            );
        }
    }

    /// Draws the ultra-minimal translucent top-right Wanted stars, cash wallet, weapon/ammo, radio, and district clock.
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
        ctx.fill_rounded_rect(rect, Color::rgba(14, 18, 21, 118), 14.0);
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
                    if flash { UI_INK_IVORY } else { UI_INK_SUBTLE }
                } else if flash {
                    UI_ACCENT_AMBER
                } else {
                    UI_ALERT_CRIMSON
                }
            } else {
                UI_STAR_INACTIVE
            };
            Self::draw_star_icon(ctx, cx, cy, col);
        }
        let pad_x: f32 = if compact { 10.0 } else { 14.0 };
        let max_txt_w: f32 = (pw - pad_x * 2.0).max(80.0);
        let prot: Protagonist = snap.get_profile().get_protagonist();
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 28.0 } else { 34.0 }),
            prot.name(),
            if compact { 10.5 } else { 11.5 },
            UI_INK_MUTED,
        );
        let cash_str: String = format!("${:06}", snap.get_cash());
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 42.0 } else { 50.0 }),
            &cash_str,
            if compact { 17.5 } else { 20.0 },
            UI_INK_IVORY,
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
            Self::fit_text_size(&wep_str, max_txt_w, if compact { 11.0 } else { 12.5 }, 9.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 66.0 } else { 78.0 }),
            &wep_str,
            wep_sz,
            UI_INK_WHITE,
        );
        let total_mins: u32 = ((snap.get_time_of_day() * 1440.0) as u32) % 1440;
        let hh: u32 = total_mins / 60;
        let mm: u32 = total_mins % 60;
        let loc_str: String = format!("{:02}:{:02} | {}", hh, mm, snap.get_district_name());
        let loc_sz: f32 =
            Self::fit_text_size(&loc_str, max_txt_w, if compact { 10.5 } else { 11.5 }, 8.5);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 84.0 } else { 100.0 }),
            &loc_str,
            loc_sz,
            UI_ACCENT_AMBER,
        );
        let rep: i32 = snap.get_profile().get_reputation();
        let rep_col: Color = if rep >= 20 {
            UI_VITAL_HEALTH
        } else if rep <= -20 {
            UI_ALERT_CRIMSON
        } else {
            UI_INK_MUTED
        };
        let rep_str: String = format!("{} ({:+})", snap.get_profile().reputation_title(), rep);
        let rep_sz: f32 =
            Self::fit_text_size(&rep_str, max_txt_w, if compact { 9.5 } else { 10.5 }, 8.5);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 101.0 } else { 120.0 }),
            &rep_str,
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
            UI_ACCENT_AMBER
        } else {
            UI_INK_MUTED
        };
        let wx_sz: f32 =
            Self::fit_text_size(&wx_str, max_txt_w, if compact { 9.5 } else { 10.5 }, 8.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 117.0 } else { 140.0 }),
            &wx_str,
            wx_sz,
            wx_col,
        );
        let radio_str: String = format!("{} {}", RADIO_LABEL_PREFIX, snap.get_radio_station_name());
        let rad_sz: f32 =
            Self::fit_text_size(&radio_str, max_txt_w, if compact { 9.0 } else { 10.0 }, 8.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + if compact { 133.0 } else { 160.0 }),
            &radio_str,
            rad_sz,
            UI_INK_SUBTLE,
        );
    }

    /// Draws the clean floating editorial speedometer, gear pill, drift/fire status, and 4px hairline bars.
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
        Self::draw_editorial_pill(ctx, rect, 12.0, UI_SURFACE_SPEEDO, UI_HAIRLINE);
        let pad_x: f32 = if compact { 10.0 } else { 14.0 };
        let name_sz: f32 =
            Self::fit_text_size(v.get_kind().name(), (pw - 64.0).max(50.0), 11.0, 8.5);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, py + 7.0),
            v.get_kind().name(),
            name_sz,
            UI_INK_MUTED,
        );
        if v.get_on_fire() {
            let badge_w: f32 = Self::measure_text_width(HUD_BADGE_FIRE, 9.5);
            Self::draw_shadow_text(
                ctx,
                Point::new(px + pw - pad_x - badge_w, py + 7.0),
                HUD_BADGE_FIRE,
                9.5,
                UI_ALERT_CRIMSON,
            );
        } else if v.get_drifting() {
            let badge_w: f32 = Self::measure_text_width(HUD_BADGE_DRIFT, 9.5);
            Self::draw_shadow_text(
                ctx,
                Point::new(px + pw - pad_x - badge_w, py + 7.0),
                HUD_BADGE_DRIFT,
                9.5,
                UI_ACCENT_AMBER,
            );
        }
        let spd_num: String = format!("{:3.0}", v.speed_kmh());
        let spd_sz: f32 = if compact { 20.0 } else { 30.0 };
        let spd_y: f32 = py + if compact { 20.0 } else { 22.0 };
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, spd_y),
            &spd_num,
            spd_sz,
            UI_INK_WHITE,
        );
        let num_w: f32 = Self::measure_text_width(&spd_num, spd_sz);
        let unit_sz: f32 = if compact { 9.0 } else { 11.0 };
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x + num_w + 5.0, spd_y + (spd_sz - unit_sz) * 0.72),
            HUD_UNIT_KMH,
            unit_sz,
            UI_INK_MUTED,
        );
        let gear_str: &str = v.gear_label();
        let gear_w: f32 = if compact { 22.0 } else { 26.0 };
        let gear_h: f32 = if compact { 17.0 } else { 20.0 };
        let gear_r: Rect = Rect::new(px + pw - pad_x - gear_w, spd_y + 4.0, gear_w, gear_h);
        Self::draw_editorial_pill(ctx, gear_r, 5.0, UI_SURFACE_ROW, UI_HAIRLINE);
        let gear_tx: f32 = Self::centered_text_x(gear_r.get_x(), gear_w, gear_str, 10.5);
        ctx.draw_text_str(
            Point::new(gear_tx, gear_r.get_y() + (gear_h - 10.5) * 0.5 - 0.5),
            gear_str,
            10.5,
            if v.get_drifting() {
                UI_ACCENT_AMBER
            } else {
                UI_INK_IVORY
            },
        );
        let nitro_y: f32 = py + ph - 22.0;
        let hp_y: f32 = py + ph - 11.0;
        let bar_w: f32 = (pw - pad_x * 2.0).max(40.0);
        let nitro_frac: f32 = (v.get_nitro() / MAX_NITRO).clamp(0.0, 1.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(px + pad_x, nitro_y - 10.0),
            HUD_LABEL_NITRO,
            7.5,
            UI_INK_SUBTLE,
        );
        ctx.fill_rounded_rect(
            Rect::new(px + pad_x, nitro_y, bar_w, 4.0),
            UI_VITAL_TRACK,
            2.0,
        );
        if nitro_frac > 0.01 {
            ctx.fill_rounded_rect(
                Rect::new(
                    px + pad_x,
                    nitro_y,
                    (bar_w * nitro_frac).clamp(4.0, bar_w),
                    4.0,
                ),
                UI_ACCENT_AMBER,
                2.0,
            );
        }
        let hp_frac: f32 = (v.get_health() / v.get_max_health().max(1.0)).clamp(0.0, 1.0);
        let hp_col: Color = if hp_frac < 0.30 || v.get_on_fire() {
            UI_ALERT_CRIMSON
        } else {
            UI_VITAL_HEALTH
        };
        ctx.fill_rounded_rect(Rect::new(px + pad_x, hp_y, bar_w, 4.0), UI_VITAL_TRACK, 2.0);
        if hp_frac > 0.01 {
            ctx.fill_rounded_rect(
                Rect::new(px + pad_x, hp_y, (bar_w * hp_frac).clamp(4.0, bar_w), 4.0),
                hp_col,
                2.0,
            );
        }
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
        Self::draw_editorial_pill(
            ctx,
            Rect::new(bx, by, bw, 56.0),
            12.0,
            UI_SURFACE_PILL,
            UI_HAIRLINE,
        );
        ctx.fill_rounded_rect(
            Rect::new(bx + 8.0, by + 10.0, 3.0, 36.0),
            UI_ACCENT_AMBER,
            1.5,
        );
        let title_line: String = format!(
            "{}  ({}/{})  {:.0}s",
            m.get_title(),
            m.get_checkpoints_done(),
            m.get_checkpoints_total(),
            m.get_time_left()
        );
        let t_sz: f32 = Self::fit_text_size(&title_line, (bw - 32.0).max(80.0), 13.5, 10.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(bx + 18.0, by + 8.0),
            &title_line,
            t_sz,
            UI_ACCENT_AMBER,
        );
        let obj_sz: f32 = Self::fit_text_size(m.get_objective(), (bw - 32.0).max(80.0), 11.5, 9.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(bx + 18.0, by + 30.0),
            m.get_objective(),
            obj_sz,
            UI_INK_IVORY,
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
        Self::draw_editorial_pill(
            ctx,
            Rect::new(12.0, ry, dw, 92.0),
            12.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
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
        ctx.draw_text_str(Point::new(24.0, ry + 10.0), &l1, 11.5, UI_ACCENT_AMBER);
        ctx.draw_text_str(Point::new(24.0, ry + 34.0), &l2, 11.0, UI_INK_IVORY);
        ctx.draw_text_str(Point::new(24.0, ry + 58.0), &l3, 11.0, UI_INK_MUTED);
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
        Self::draw_editorial_pill(
            ctx,
            Rect::new(cx, cy, cw, 54.0),
            12.0,
            UI_SURFACE_MENU,
            UI_ACCENT_AMBER_DIM,
        );
        let line: String = format!("/{}", snap.get_console_text());
        Self::draw_shadow_text(
            ctx,
            Point::new(cx + 16.0, cy + 9.0),
            &line,
            15.5,
            UI_INK_IVORY,
        );
        let hint_sz: f32 = Self::fit_text_size(HUD_CONSOLE_HINT, (cw - 32.0).max(80.0), 10.5, 8.5);
        ctx.draw_text_str(
            Point::new(cx + 16.0, cy + 33.0),
            HUD_CONSOLE_HINT,
            hint_sz,
            UI_INK_SUBTLE,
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
        ctx.fill_rect(Rect::new(0.0, 0.0, vp_w, vp_h), UI_SURFACE_BACKDROP);
        let mw: f32 = Self::fit_panel_width(vp_w, 24.0, 220.0, 740.0);
        let mh: f32 = Self::safe_clamp_f32(vp_h - 24.0, 200.0, 256.0);
        let mx: f32 = (vp_w - mw) * 0.5;
        let my: f32 = (vp_h - mh) * 0.5;
        Self::draw_editorial_pill(
            ctx,
            Rect::new(mx, my, mw, mh),
            16.0,
            UI_SURFACE_MENU,
            UI_HAIRLINE,
        );
        let max_line_w: f32 = (mw - 36.0).max(80.0);
        let title_sz: f32 = Self::fit_text_size(HUD_TITLE_HELP, max_line_w, 16.5, 11.0);
        Self::draw_shadow_text(
            ctx,
            Point::new(mx + 20.0, my + 16.0),
            HUD_TITLE_HELP,
            title_sz,
            UI_INK_IVORY,
        );
        let row_step: f32 = ((mh - 58.0) / 6.0).clamp(22.0, 30.0);
        let lines: [(&str, Color, f32); 6] = [
            (HELP_LINE_MOVE, UI_INK_WHITE, 12.0),
            (HELP_LINE_ACTION, UI_INK_WHITE, 12.0),
            (HELP_LINE_COMBAT, UI_INK_WHITE, 12.0),
            (HELP_LINE_WORLD, UI_INK_WHITE, 12.0),
            (HELP_LINE_CMDS, UI_ACCENT_AMBER, 11.0),
            (HELP_LINE_SLASH, UI_INK_MUTED, 11.0),
        ];
        for (i, (text, col, pref_sz)) in lines.iter().enumerate() {
            let sz: f32 = Self::fit_text_size(text, max_line_w, *pref_sz, 7.5);
            ctx.draw_text_str(
                Point::new(mx + 20.0, my + 48.0 + i as f32 * row_step),
                text,
                sz,
                *col,
            );
        }
    }
}
