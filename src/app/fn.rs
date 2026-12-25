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

/// Extracts the numeric DOM `pointerId` field from a browser pointer/mouse event.
///
/// # Arguments
///
/// - `&MouseEvent` - Browser DOM mouse or pointer event.
///
/// # Returns
///
/// - `i32` - Browser pointer identifier, defaulting to `1`.
fn web_dom_pointer_id(ev: &MouseEvent) -> i32 {
    Reflect::get(ev.as_ref(), &JsValue::from_str("pointerId"))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .map(|num: f64| num as i32)
        .unwrap_or(1)
}

/// Converts a browser DOM pointer event into a `WindowEvent` using cached canvas metrics.
///
/// # Arguments
///
/// - `WindowId` - Target `euv` window identifier.
/// - `&MouseEvent` - Browser DOM mouse or pointer event.
/// - `u8` - Event kind (`0` move, `1` down, `2` up).
///
/// # Returns
///
/// - `WindowEvent` - Normalized cross-platform pointer window event.
fn web_pointer_window_event(wid: WindowId, ev: &MouseEvent, kind: u8) -> WindowEvent {
    let (left, top, _, _, _): (f64, f64, f64, f64, f32) = WEB_VIEWPORT_RECT.with(Cell::get);
    let pos_x: f32 = (f64::from(ev.client_x()) - left) as f32;
    let pos_y: f32 = (f64::from(ev.client_y()) - top) as f32;
    let pid: u64 = i64::from(web_dom_pointer_id(ev))
        .unsigned_abs()
        .saturating_add(1);
    let ptype: String = Reflect::get(ev.as_ref(), &JsValue::from_str("pointerType"))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .unwrap_or_default();
    let device: PointerDevice = if ptype == "touch" {
        PointerDevice::Touch
    } else if ptype == "pen" {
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
    let ptr: PointerEvent =
        PointerEvent::new(pid, device, Point::new(pos_x, pos_y), btn, pressure, mods);
    match kind {
        1 => WindowEvent::PointerDown(wid, ptr),
        2 => WindowEvent::PointerUp(wid, ptr),
        _ => WindowEvent::PointerMove(wid, ptr),
    }
}

/// Refreshes the cached browser canvas rect and updates the physical backing store and `App` viewport.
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
    let rect: DomRect = canvas.get_bounding_client_rect();
    let css_w: f64 = if rect.width().is_finite() && rect.width() >= 64.0 {
        rect.width()
    } else {
        win.inner_width()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|w: &f64| w.is_finite() && *w >= 64.0)
            .unwrap_or(f64::from(APP_WINDOW_WIDTH))
    };
    let css_h: f64 = if rect.height().is_finite() && rect.height() >= 64.0 {
        rect.height()
    } else {
        win.inner_height()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|h: &f64| h.is_finite() && *h >= 64.0)
            .unwrap_or(f64::from(APP_WINDOW_HEIGHT))
    };
    WEB_VIEWPORT_RECT.with(|cell: &Cell<(f64, f64, f64, f64, f32)>| {
        cell.set((rect.left(), rect.top(), css_w, css_h, dpr));
    });
    let metrics: ViewportMetrics = ViewportMetrics::from_logical(css_w, css_h, dpr);
    let phys_w: u32 = metrics.get_physical_width();
    let phys_h: u32 = metrics.get_physical_height();
    if canvas.width() != phys_w {
        canvas.set_width(phys_w);
    }
    if canvas.height() != phys_h {
        canvas.set_height(phys_h);
    }
    WEB_GTA_APP.with(|slot: &RefCell<Option<App>>| {
        if let Ok(mut guard) = slot.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            let measured: SafeAreaInsets = WebPlatform::query_safe_area_insets();
            app.get_context().get_safe_area().set(measured);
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

/// Automatically boots EuvGTA: Vice Coast on WebAssembly and wires browser canvas, input, resize, and rAF events.
#[wasm_bindgen(start)]
pub fn euv_gta_web_boot() {
    let Some(win): Option<Window> = window() else {
        return;
    };
    let Some(doc): Option<Document> = win.document() else {
        return;
    };
    let config: AppConfig = EuvGtaApp::build_config(false);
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
    let Ok(Some(el)) = doc.query_selector("canvas") else {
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
    let on_move: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 0));
    })
        as Box<dyn FnMut(MouseEvent)>);
    drop(canvas.add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref()));
    on_move.forget();
    let canvas_down: HtmlCanvasElement = canvas.clone();
    let on_down: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        drop(canvas_down.set_pointer_capture(web_dom_pointer_id(&ev)));
        drop(canvas_down.focus());
        web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 1));
    })
        as Box<dyn FnMut(MouseEvent)>);
    drop(canvas.add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref()));
    on_down.forget();
    let canvas_up: HtmlCanvasElement = canvas.clone();
    let on_up: Closure<dyn FnMut(MouseEvent)> = Closure::wrap(Box::new(move |ev: MouseEvent| {
        web_dispatch_window_event(|wid: WindowId| web_pointer_window_event(wid, &ev, 2));
        drop(canvas_up.release_pointer_capture(web_dom_pointer_id(&ev)));
    }) as Box<dyn FnMut(MouseEvent)>);
    drop(canvas.add_event_listener_with_callback("pointerup", on_up.as_ref().unchecked_ref()));
    on_up.forget();
    let on_wheel: Closure<dyn FnMut(WheelEvent)> = Closure::wrap(Box::new(move |ev: WheelEvent| {
        ev.prevent_default();
        let dx: f32 = ev.delta_x() as f32;
        let dy: f32 = ev.delta_y() as f32;
        web_dispatch_window_event(|wid: WindowId| WindowEvent::Scroll(wid, Point::new(dx, dy)));
    })
        as Box<dyn FnMut(WheelEvent)>);
    drop(canvas.add_event_listener_with_callback("wheel", on_wheel.as_ref().unchecked_ref()));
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
    drop(win.add_event_listener_with_callback("keydown", on_key_down.as_ref().unchecked_ref()));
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
    drop(win.add_event_listener_with_callback("keyup", on_key_up.as_ref().unchecked_ref()));
    on_key_up.forget();
    let win_resize: Window = win.clone();
    let canvas_resize: HtmlCanvasElement = canvas.clone();
    let on_resize: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        web_sync_canvas_viewport(&win_resize, &canvas_resize);
    }) as Box<dyn FnMut(JsValue)>);
    drop(win.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref()));
    on_resize.forget();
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
