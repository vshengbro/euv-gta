use super::*;

/// Inherent implementation of [`EuvGtaApp`].
impl EuvGtaApp {
    /// Builds the native window and direct-GPU rendering configuration for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering and `AppMode::Headless` for verification.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings.
    pub fn build_config(headless: bool) -> AppConfig {
        let mut config: AppConfig = AppConfig::default();
        if headless {
            config.set_mode(AppMode::Headless);
        }
        config
            .get_mut_window()
            .set_title(APP_WINDOW_TITLE.to_string());
        config
            .get_mut_window()
            .set_size(APP_WINDOW_WIDTH, APP_WINDOW_HEIGHT);
        config
            .get_mut_window()
            .set_min_window_size(APP_MIN_WIDTH, APP_MIN_HEIGHT);
        let render_cfg: RenderConfig = if headless {
            RenderConfig::software()
        } else {
            let mut direct: RenderConfig = RenderConfig::hardware_direct();
            direct.set_present_mode(PresentMode::Immediate);
            direct
        };
        config.get_mut_window().set_render(render_cfg);
        config
    }

    /// Launches the EuvGTA: Vice Coast application loop in native GPU or headless mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a 3-frame headless smoke verification.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok on clean shutdown.
    pub fn run(headless: bool) -> Result<(), PlatformError> {
        Self::run_with_options(headless, false, false, false, None)
    }

    /// Launches EuvGTA: Vice Coast with optional automated gameplay startup, overlay preview, and PNG capture.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run in headless software mode.
    /// - `bool` - When `true`, immediately starts active Free Roam gameplay instead of the Title Lobby.
    /// - `bool` - When `true`, opens the built-in Cheat Trainer overlay on startup.
    /// - `bool` - When `true`, opens the Settings overlay on startup.
    /// - `Option<String>` - Optional output path to write a software-rendered PNG screenshot in headless mode.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok on clean shutdown.
    pub fn run_with_options(
        headless: bool,
        autoplay: bool,
        show_trainer: bool,
        show_settings: bool,
        screenshot_path: Option<String>,
    ) -> Result<(), PlatformError> {
        let config: AppConfig = Self::build_config(headless);
        let mut app: App = App::new(config)?;
        app.set_fps_limit(None);
        let mut scene: ViceScene = ViceScene::create(headless);
        scene.bind_safe_area_signal(app.safe_area_signal());
        if autoplay {
            scene.start_from_lobby();
        }
        if show_trainer {
            scene.set_phase(GamePhase::Playing);
            scene.get_mut_cheats().set_trainer_open(true);
        } else if show_settings {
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
        if headless {
            let _: FrameStats = app.run_frames(Some(4))?;
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(path) = screenshot_path
                && let Some(fb) = app.get_renderer().framebuffer()
            {
                let fb_ref: &Framebuffer = fb;
                if let Ok(png) = DecodedRgbaImage::encode_png_rgba(
                    fb_ref.get_width(),
                    fb_ref.get_height(),
                    fb_ref.get_pixels(),
                ) {
                    drop(write(&path, png));
                }
            }
            #[cfg(target_arch = "wasm32")]
            let _: Option<String> = screenshot_path;
        } else {
            let _: Option<String> = screenshot_path;
            let _: FrameStats = app.run_frames(None)?;
        }
        Ok(())
    }

    /// Creates an embedded mobile `App` backed by a simulated host `PlatformKind` for Android/iOS bridges.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target mobile host platform kind.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<App, PlatformError>` - Configured application runtime ready for surface attachment.
    pub fn create_mobile_app(
        platform: PlatformKind,
        mode: RenderMode,
    ) -> Result<App, PlatformError> {
        let mut config: AppConfig = Self::build_config(false);
        if mode == RenderMode::Software {
            config.get_mut_window().set_render(RenderConfig::software());
        } else {
            let mut direct: RenderConfig = RenderConfig::hardware_direct();
            direct.set_present_mode(PresentMode::VSync);
            config.get_mut_window().set_render(direct);
        }
        let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
            platform,
            1.0,
            SafeAreaInsets::default(),
        ));
        let mut app: App = App::with_platform(config, backend)?;
        app.set_fps_limit(None);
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
        Ok(app)
    }

    /// Consumes and returns whether the WebGL2 context was restored since the last frame.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` once after a `webglcontextrestored` DOM event fires.
    #[cfg(target_arch = "wasm32")]
    pub fn take_gl_context_restored() -> bool {
        WEB_GL_CONTEXT_RESTORED.with(|flag: &Cell<bool>| flag.replace(false))
    }

    /// CLI entrypoint invoked by `main.rs`, parsing `--headless`, `--autoplay`, `--show-trainer`, `--show-settings`, and `--screenshot <path>`.
    pub fn run_cli() {
        let cli_args: Vec<String> = args().collect();
        let headless: bool = cli_args.iter().any(|arg: &String| arg == HEADLESS_FLAG);
        let autoplay: bool = cli_args.iter().any(|arg: &String| arg == AUTOPLAY_FLAG);
        let show_trainer: bool = cli_args.iter().any(|arg: &String| arg == SHOW_TRAINER_FLAG);
        let show_settings: bool = cli_args
            .iter()
            .any(|arg: &String| arg == SHOW_SETTINGS_FLAG);
        let screenshot_path: Option<String> = cli_args
            .windows(2)
            .find(|pair: &&[String]| pair[0] == SCREENSHOT_FLAG)
            .map(|pair: &[String]| pair[1].clone());
        if let Err(err) = Self::run_with_options(
            headless,
            autoplay,
            show_trainer,
            show_settings,
            screenshot_path,
        ) {
            eprintln!("EuvGTA launch failed: {err:?}");
            exit(1);
        }
    }
}
