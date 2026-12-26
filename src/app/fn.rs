use super::*;

/// Maps a browser DOM `KeyboardEvent.key` and physical `code` string into an `euv::KeyCode`.
///
/// # Arguments
///
/// - `&str` - Browser `KeyboardEvent.key` value.
/// - `&str` - Browser physical `KeyboardEvent.code` value.
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
fn web_map_dom_key(key: &str, code_str: &str) -> KeyCode {
    match code_str {
        DOM_KEY_F1 | DOM_KEY_BACKQUOTE | DOM_KEY_HOME => return KeyCode::Home,
        DOM_KEY_END => return KeyCode::End,
        DOM_KEY_PAGE_UP => return KeyCode::PageUp,
        DOM_KEY_PAGE_DOWN => return KeyCode::PageDown,
        "KeyW" => return KeyCode::Character('w'),
        "KeyA" => return KeyCode::Character('a'),
        "KeyS" => return KeyCode::Character('s'),
        "KeyD" => return KeyCode::Character('d'),
        "KeyE" => return KeyCode::Character('e'),
        "KeyF" => return KeyCode::Character('f'),
        "KeyG" => return KeyCode::Character('g'),
        "KeyH" => return KeyCode::Character('h'),
        "KeyI" => return KeyCode::Character('i'),
        "KeyJ" => return KeyCode::Character('j'),
        "KeyK" => return KeyCode::Character('k'),
        "KeyL" => return KeyCode::Character('l'),
        "KeyM" => return KeyCode::Character('m'),
        "KeyN" => return KeyCode::Character('n'),
        "KeyO" => return KeyCode::Character('o'),
        "KeyP" => return KeyCode::Character('p'),
        "KeyQ" => return KeyCode::Character('q'),
        "KeyR" => return KeyCode::Character('r'),
        "KeyT" => return KeyCode::Character('t'),
        "KeyU" => return KeyCode::Character('u'),
        "KeyV" => return KeyCode::Character('v'),
        "KeyX" => return KeyCode::Character('x'),
        "KeyY" => return KeyCode::Character('y'),
        "KeyZ" => return KeyCode::Character('z'),
        "KeyC" => return KeyCode::Character('c'),
        "KeyB" => return KeyCode::Character('b'),
        "Slash" => return KeyCode::Character('/'),
        "BracketLeft" => return KeyCode::Character('['),
        "BracketRight" => return KeyCode::Character(']'),
        "Minus" => return KeyCode::Character('-'),
        "Equal" => return KeyCode::Character('='),
        "Space" => return KeyCode::Space,
        _ => {}
    }
    match key {
        DOM_KEY_F1 | DOM_KEY_HOME => KeyCode::Home,
        DOM_KEY_END => KeyCode::End,
        DOM_KEY_PAGE_UP => KeyCode::PageUp,
        DOM_KEY_PAGE_DOWN => KeyCode::PageDown,
        "Enter" => KeyCode::Enter,
        "Backspace" => KeyCode::Backspace,
        "Delete" => KeyCode::Delete,
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        " " => KeyCode::Space,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        other if other.chars().count() == 1 => other
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
        _ => KeyCode::Unknown,
    }
}

/// Converts a browser DOM `PointerEvent.pointerId` into a stable non-zero `u64` identifier.
///
/// # Arguments
///
/// - `&PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `u64` - Stable non-zero pointer identifier.
fn web_dom_pointer_id(ev: &PointerEvent) -> u64 {
    i64::from(ev.pointer_id()).unsigned_abs().saturating_add(1)
}

/// Converts a browser DOM `PointerEvent` into a `WindowEvent` using cached canvas coordinates.
///
/// # Arguments
///
/// - `WindowId` - Target `euv` window identifier.
/// - `&PointerEvent` - Browser DOM pointer event.
/// - `u8` - Event kind (`0` move, `1` down, `2` up).
///
/// # Returns
///
/// - `WindowEvent` - Normalized cross-platform pointer window event.
fn web_pointer_window_event(wid: WindowId, ev: &PointerEvent, kind: u8) -> WindowEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_VIEWPORT_RECT.with(Cell::get);
    let pos_x: f32 = (f64::from(ev.client_x()) - left) as f32;
    let pos_y: f32 = (f64::from(ev.client_y()) - top) as f32;
    let pid: u64 = web_dom_pointer_id(ev);
    let ptype: String = ev.pointer_type();
    let device: PointerDevice = if ptype == WEB_PTR_TYPE_TOUCH {
        PointerDevice::Touch
    } else if ptype == WEB_PTR_TYPE_PEN {
        PointerDevice::Stylus
    } else {
        PointerDevice::Mouse
    };
    let pressed: bool = match kind {
        1 => true,
        2 => false,
        _ => ev.buttons() != 0 || device == PointerDevice::Touch,
    };
    let pressure: f32 = if pressed { 1.0 } else { 0.0 };
    let mods: Modifiers =
        Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
    let btn: PointerButton = match ev.button() {
        2 => PointerButton::Secondary,
        1 => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    };
    let point: Point = Point::new(pos_x, pos_y);
    match kind {
        1 => WindowEvent::PointerDown(
            wid,
            euv::PointerEvent::new(pid, device, point, btn, pressure, mods),
        ),
        2 => WindowEvent::PointerUp(
            wid,
            euv::PointerEvent::new(pid, device, point, btn, pressure, mods),
        ),
        _ => WindowEvent::PointerMove(
            wid,
            euv::PointerEvent::new(pid, device, point, btn, pressure, mods),
        ),
    }
}

/// Reads the live browser CSS viewport preferring `visualViewport` (when not pinch-zoomed) and `documentElement.clientWidth/Height`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
///
/// # Returns
///
/// - `(f64, f64)` - Measured logical CSS `(width, height)`.
fn web_read_window_css_viewport(win: &Window) -> (f64, f64) {
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|sc: &f64| sc.is_finite() && *sc > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|w: &f64| w.is_finite() && *w >= 64.0);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|h: &f64| h.is_finite() && *h >= 64.0);
            if let (Some(w), Some(h)) = (vw, vh) {
                return (w, h);
            }
        }
    }
    if let Some(root) = win
        .document()
        .and_then(|doc: Document| doc.document_element())
    {
        let cw: f64 = f64::from(root.client_width());
        let ch: f64 = f64::from(root.client_height());
        if cw >= 64.0 && ch >= 64.0 {
            return (cw, ch);
        }
    }
    let iw: f64 = win
        .inner_width()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|w: &f64| w.is_finite() && *w >= 64.0)
        .unwrap_or(f64::from(APP_WINDOW_WIDTH));
    let ih: f64 = win
        .inner_height()
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|h: &f64| h.is_finite() && *h >= 64.0)
        .unwrap_or(f64::from(APP_WINDOW_HEIGHT));
    (iw, ih)
}

/// Resynchronizes `<canvas>` inline CSS dimensions, physical backing store, `App` viewport, and safe-area events.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&HtmlCanvasElement` - Mounted `#euv-canvas` element.
fn web_sync_canvas_viewport(win: &Window, canvas: &HtmlCanvasElement) {
    let dpr_raw: f64 = win.device_pixel_ratio();
    let dpr: f32 = if dpr_raw.is_finite() && dpr_raw > 0.0 {
        ViewportMetrics::clamp_scale(dpr_raw as f32).clamp(0.5, 4.0)
    } else {
        1.0
    };
    let (css_w, css_h): (f64, f64) = web_read_window_css_viewport(win);
    let style_decl: CssStyleDeclaration = canvas.style();
    drop(style_decl.set_property(WEB_CSS_PROP_WIDTH, &format!("{css_w:.2}px")));
    drop(style_decl.set_property(WEB_CSS_PROP_HEIGHT, &format!("{css_h:.2}px")));
    drop(style_decl.set_property(WEB_CSS_PROP_DISPLAY, WEB_CSS_VAL_BLOCK));
    drop(style_decl.set_property(WEB_CSS_PROP_TOUCH_ACTION, WEB_CSS_VAL_NONE));
    let rect: DomRect = canvas.get_bounding_client_rect();
    let eff_w: f64 = if rect.width().is_finite() && rect.width() >= 64.0 {
        rect.width()
    } else {
        css_w
    };
    let eff_h: f64 = if rect.height().is_finite() && rect.height() >= 64.0 {
        rect.height()
    } else {
        css_h
    };
    WEB_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((rect.left(), rect.top(), eff_w, eff_h, dpr));
    });
    let metrics: ViewportMetrics = ViewportMetrics::from_logical(eff_w, eff_h, dpr);
    let phys_w: u32 = metrics.get_physical_width();
    let phys_h: u32 = metrics.get_physical_height();
    if canvas.width() != phys_w {
        canvas.set_width(phys_w);
    }
    if canvas.height() != phys_h {
        canvas.set_height(phys_h);
    }
    let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
    let next_tuple: (f32, f32, f32, f32) = (
        measured.get_top(),
        measured.get_right(),
        measured.get_bottom(),
        measured.get_left(),
    );
    let prev_tuple: (f32, f32, f32, f32) = WEB_LAST_SAFE_AREA.with(Cell::get);
    let safe_changed: bool = (prev_tuple.0 - next_tuple.0).abs() > 0.25
        || (prev_tuple.1 - next_tuple.1).abs() > 0.25
        || (prev_tuple.2 - next_tuple.2).abs() > 0.25
        || (prev_tuple.3 - next_tuple.3).abs() > 0.25;
    if safe_changed {
        WEB_LAST_SAFE_AREA.with(|cell: &Cell<(f32, f32, f32, f32)>| cell.set(next_tuple));
    }
    WEB_GTA_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            if safe_changed {
                let wid: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, measured));
            }
        }
    });
}

/// Schedules the retained `requestAnimationFrame` callback on `win`.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
fn web_request_next_frame(win: &Window) {
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallbackSlot| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(callback) = guard.as_ref()
        {
            let func: &Function = callback.as_ref().unchecked_ref();
            drop(win.request_animation_frame(func));
        }
    });
}

/// Dispatches a `WindowEvent` built from `wid` into the active WebAssembly `App`.
///
/// # Arguments
///
/// - `F` - Closure constructing the `WindowEvent` for the active window ID.
fn web_dispatch_window_event<F: FnOnce(WindowId) -> WindowEvent>(build: F) {
    WEB_GTA_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(build(wid));
        }
    });
}

/// Automatically boots EuvGTA: Vice Coast on WebAssembly at live browser viewport metrics with full pointer and orientation lifecycle handling.
#[wasm_bindgen(start)]
pub fn euv_gta_web_boot() {
    let Some(win): Option<Window> = window() else {
        return;
    };
    let Some(doc): Option<Document> = win.document() else {
        return;
    };
    let (init_w, init_h): (f64, f64) = web_read_window_css_viewport(&win);
    let mut config: AppConfig = EuvGtaApp::build_config(false);
    config.get_mut_window().set_size(
        (init_w.round() as u32).max(WEB_MIN_VIEWPORT_DIM),
        (init_h.round() as u32).max(WEB_MIN_VIEWPORT_DIM),
    );
    config
        .get_mut_window()
        .set_min_window_size(WEB_MIN_VIEWPORT_DIM, WEB_MIN_VIEWPORT_DIM);
    let Ok(mut app) = App::new(config) else {
        return;
    };
    let mut scene: ViceScene = ViceScene::create(false);
    scene.bind_safe_area_signal(app.safe_area_signal());
    let host: GameEngineHost = GameEngineHost::new(scene, FIXED_STEP_SECS);
    app.attach_game_host(host.clone());
    let viewport_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Paint::Background(Color::rgb(12, 10, 22))
    };
    app.mount(move || host.mount_viewport(viewport_style));
    let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS) else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    canvas.set_tab_index(0);
    WEB_GTA_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(app);
        }
    });
    web_sync_canvas_viewport(&win, &canvas);
    let on_move: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 0));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_MOVE,
        on_move.as_ref().unchecked_ref(),
    ));
    on_move.forget();
    let on_ctx_menu: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |ev: Event| {
        ev.prevent_default();
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_CONTEXT_MENU,
        on_ctx_menu.as_ref().unchecked_ref(),
    ));
    on_ctx_menu.forget();
    let canvas_down: HtmlCanvasElement = canvas.clone();
    let on_down: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            drop(canvas_down.set_pointer_capture(ev.pointer_id()));
            drop(canvas_down.focus());
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 1));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_DOWN,
        on_down.as_ref().unchecked_ref(),
    ));
    on_down.forget();
    let canvas_up: HtmlCanvasElement = canvas.clone();
    let on_up: Closure<dyn FnMut(PointerEvent)> = Closure::wrap(Box::new(move |ev: PointerEvent| {
        ev.stop_propagation();
        web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 2));
        drop(canvas_up.release_pointer_capture(ev.pointer_id()));
    })
        as Box<dyn FnMut(PointerEvent)>);
    drop(
        canvas
            .add_event_listener_with_callback(WEB_EVENT_POINTER_UP, on_up.as_ref().unchecked_ref()),
    );
    on_up.forget();
    let on_win_up: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 2));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_UP,
        on_win_up.as_ref().unchecked_ref(),
    ));
    on_win_up.forget();
    let on_cancel: Closure<dyn FnMut(PointerEvent)> =
        Closure::wrap(Box::new(move |ev: PointerEvent| {
            let pid: u64 = web_dom_pointer_id(&ev);
            web_dispatch_window_event(|wid: WindowId| WindowEvent::PointerCancel(wid, pid));
        }) as Box<dyn FnMut(PointerEvent)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_LOST_POINTER_CAPTURE,
        on_cancel.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POINTER_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_blur: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |_: Event| {
        web_dispatch_window_event(|wid: WindowId| WindowEvent::PointerCancel(wid, 0));
        web_dispatch_window_event(|wid: WindowId| WindowEvent::Focused(wid, false));
    }) as Box<dyn FnMut(Event)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_BLUR, on_blur.as_ref().unchecked_ref()));
    on_blur.forget();
    let on_wheel: Closure<dyn FnMut(WheelEvent)> = Closure::wrap(Box::new(move |ev: WheelEvent| {
        ev.prevent_default();
        let dx: f32 = ev.delta_x() as f32;
        let dy: f32 = ev.delta_y() as f32;
        web_dispatch_window_event(|wid: WindowId| WindowEvent::Scroll(wid, Point::new(dx, dy)));
    })
        as Box<dyn FnMut(WheelEvent)>);
    drop(
        canvas.add_event_listener_with_callback(WEB_EVENT_WHEEL, on_wheel.as_ref().unchecked_ref()),
    );
    on_wheel.forget();
    let on_key_down: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key: String = ev.key();
            let code_str: String = ev.code();
            let mapped: KeyCode = web_map_dom_key(&key, &code_str);
            if matches!(
                mapped,
                KeyCode::Space
                    | KeyCode::ArrowUp
                    | KeyCode::ArrowDown
                    | KeyCode::ArrowLeft
                    | KeyCode::ArrowRight
                    | KeyCode::Tab
            ) {
                ev.prevent_default();
            }
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            let repeat: bool = ev.repeat();
            web_dispatch_window_event(|wid: WindowId| {
                WindowEvent::KeyDown(wid, KeyEvent::new(mapped, mods, repeat))
            });
            if !mods.get_ctrl() && !mods.get_meta() && key.chars().count() == 1 {
                web_dispatch_window_event(|wid: WindowId| WindowEvent::TextInput(wid, key));
            }
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_KEY_DOWN,
        on_key_down.as_ref().unchecked_ref(),
    ));
    on_key_down.forget();
    let on_key_up: Closure<dyn FnMut(KeyboardEvent)> =
        Closure::wrap(Box::new(move |ev: KeyboardEvent| {
            let key: String = ev.key();
            let code_str: String = ev.code();
            let mapped: KeyCode = web_map_dom_key(&key, &code_str);
            let mods: Modifiers =
                Modifiers::new(ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key());
            web_dispatch_window_event(|wid: WindowId| {
                WindowEvent::KeyUp(wid, KeyEvent::new(mapped, mods, false))
            });
        }) as Box<dyn FnMut(KeyboardEvent)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_KEY_UP, on_key_up.as_ref().unchecked_ref()),
    );
    on_key_up.forget();
    let win_resize: Window = win.clone();
    let canvas_resize: HtmlCanvasElement = canvas.clone();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_sync_canvas_viewport(&win_resize, &canvas_resize);
    }) as Box<dyn FnMut(JsValue)>);
    drop(
        win.add_event_listener_with_callback(WEB_EVENT_RESIZE, on_resize.as_ref().unchecked_ref()),
    );
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_ORIENTATION_CHANGE,
        on_resize.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(WEB_EVENT_FOCUS, on_resize.as_ref().unchecked_ref()));
    drop(
        win.add_event_listener_with_callback(
            WEB_EVENT_PAGE_SHOW,
            on_resize.as_ref().unchecked_ref(),
        ),
    );
    if let Ok(screen_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        && !screen_val.is_null()
        && !screen_val.is_undefined()
        && let Ok(orient_val) = Reflect::get(&screen_val, &JsValue::from_str(WEB_PROP_ORIENTATION))
        && let Ok(orient_target) = orient_val.dyn_into::<EventTarget>()
    {
        drop(orient_target.add_event_listener_with_callback(
            WEB_EVENT_CHANGE,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    if let Ok(vv_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && let Ok(vv_target) = vv_val.dyn_into::<EventTarget>()
    {
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_RESIZE,
            on_resize.as_ref().unchecked_ref(),
        ));
        drop(vv_target.add_event_listener_with_callback(
            WEB_EVENT_SCROLL,
            on_resize.as_ref().unchecked_ref(),
        ));
    }
    on_resize.forget();
    let doc_vis: Document = doc.clone();
    let win_vis: Window = win.clone();
    let canvas_vis: HtmlCanvasElement = canvas.clone();
    let on_vis: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |_: Event| {
        if doc_vis.hidden() {
            web_dispatch_window_event(|wid: WindowId| WindowEvent::PointerCancel(wid, 0));
        } else {
            web_sync_canvas_viewport(&win_vis, &canvas_vis);
        }
    }) as Box<dyn FnMut(Event)>);
    drop(doc.add_event_listener_with_callback(
        WEB_EVENT_VISIBILITY_CHANGE,
        on_vis.as_ref().unchecked_ref(),
    ));
    on_vis.forget();
    let on_gl_lost: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |ev: Event| {
        ev.prevent_default();
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_LOST,
        on_gl_lost.as_ref().unchecked_ref(),
    ));
    on_gl_lost.forget();
    let on_gl_restored: Closure<dyn FnMut(Event)> = Closure::wrap(Box::new(move |_: Event| {
        WEB_GL_CONTEXT_RESTORED.with(|flag: &Cell<bool>| flag.set(true));
    }) as Box<dyn FnMut(Event)>);
    drop(canvas.add_event_listener_with_callback(
        WEB_EVENT_GL_CONTEXT_RESTORED,
        on_gl_restored.as_ref().unchecked_ref(),
    ));
    on_gl_restored.forget();
    let win_raf: Window = win.clone();
    WEB_RAF_CALLBACK.with(|slot: &WebRafCallbackSlot| {
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(Closure::wrap(Box::new(move |ts_ms: f64| {
                let prev_ms: f64 = WEB_RAF_LAST_TS.with(|cell: &Cell<f64>| cell.replace(ts_ms));
                let dt_secs: f32 = if prev_ms > 0.0 {
                    (((ts_ms - prev_ms) * 0.001) as f32).clamp(1.0 / 240.0, 0.05)
                } else {
                    FIXED_STEP_SECS
                };
                WEB_GTA_APP.with(|app_slot: &RefCell<Option<App>>| {
                    if let Ok(mut app_guard) = app_slot.try_borrow_mut()
                        && let Some(app_ref) = app_guard.as_mut()
                    {
                        let _: Result<FrameStats, PlatformError> = app_ref.step_game_frame(dt_secs);
                    }
                });
                web_request_next_frame(&win_raf);
            }) as Box<dyn FnMut(f64)>));
        }
    });
    web_request_next_frame(&win);
}
