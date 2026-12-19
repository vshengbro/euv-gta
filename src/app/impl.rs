use super::*;

impl EuvGtaApp {
    /// Builds the native window and Metal rendering configuration for desktop or headless execution.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to configure software rendering for headless verification.
    ///
    /// # Returns
    ///
    /// - `AppConfig` - Configured `euv` application settings.
    pub fn build_config(headless: bool) -> AppConfig {
        let mut config: AppConfig = AppConfig::default();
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
            RenderConfig::hardware_direct().with_present_mode(PresentMode::Immediate)
        };
        config.get_mut_window().set_render(render_cfg);
        config
    }

    /// Launches the EuvGTA: Vice Coast application loop in native Metal or headless mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to run a 3-frame headless smoke verification.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Ok on clean shutdown.
    pub fn run(headless: bool) -> Result<(), PlatformError> {
        let config: AppConfig = Self::build_config(headless);
        let mut app: App = if headless {
            App::headless(config)?
        } else {
            App::new(config)?
        };
        app.set_fps_limit(None);
        let mut scene: ViceScene = ViceScene::create(headless);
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
        if headless {
            let _: FrameStats = app.run_frames(Some(3))?;
        } else {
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
            config
                .get_mut_window()
                .set_render(RenderConfig::hardware_direct().with_present_mode(PresentMode::VSync));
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

    /// CLI entrypoint invoked by `main.rs`, parsing `--headless` and reporting errors.
    pub fn run_cli() {
        let headless: bool = args().any(|arg: String| arg == HEADLESS_FLAG);
        if let Err(err) = Self::run(headless) {
            eprintln!("EuvGTA launch failed: {err:?}");
            exit(1);
        }
    }
}
