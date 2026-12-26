use super::*;

/// Full 24-hour game day duration in real-time seconds.
pub const DAY_CYCLE_SECONDS: f32 = 420.0;

/// Ordered cycle of all dynamic weather presets.
pub const ALL_WEATHERS: [WeatherKind; 6] = [
    WeatherKind::Clear,
    WeatherKind::Cloudy,
    WeatherKind::SunsetHaze,
    WeatherKind::Rain,
    WeatherKind::Thunderstorm,
    WeatherKind::Fog,
];

/// Clear-weather exponential atmospheric fog density dissolving distant Manhattan towers softly.
pub(crate) const CLEAR_FOG_DENSITY: f32 = 0.00080;

/// Cloudy-weather exponential atmospheric fog density.
pub(crate) const CLOUDY_FOG_DENSITY: f32 = 0.00095;

/// Golden-hour haze exponential atmospheric fog density.
pub(crate) const HAZE_FOG_DENSITY: f32 = 0.00105;

/// Rain-weather exponential atmospheric fog density.
pub(crate) const RAIN_FOG_DENSITY: f32 = 0.0018;

/// Thunderstorm exponential atmospheric fog density.
pub(crate) const STORM_FOG_DENSITY: f32 = 0.0024;

/// Dense harbor fog exponential atmospheric fog density.
pub(crate) const DENSE_FOG_DENSITY: f32 = 0.0044;

/// Display name for clear weather.
pub(crate) const WEATHER_NAME_CLEAR: &str = "Clear";

/// Display name for cloudy weather.
pub(crate) const WEATHER_NAME_CLOUDY: &str = "Cloudy";

/// Display name for golden hour haze weather.
pub(crate) const WEATHER_NAME_HAZE: &str = "Golden Hour";

/// Display name for rain weather.
pub(crate) const WEATHER_NAME_RAIN: &str = "Rain";

/// Display name for thunderstorm weather.
pub(crate) const WEATHER_NAME_STORM: &str = "Thunderstorm";

/// Display name for dense harbor fog weather.
pub(crate) const WEATHER_NAME_FOG: &str = "Harbor Fog";

/// Clear sunlit Manhattan afternoon sky zenith linear HDR RGB (AgX-calibrated `#638EB8`).
pub(crate) const DAY_SKY_ZENITH: [f32; 3] = [0.24, 0.56, 1.06];

/// Clear sunlit Manhattan silvery-blue horizon haze linear HDR RGB (AgX-calibrated `#9BA5A9`).
pub(crate) const DAY_SKY_HORIZON: [f32; 3] = [0.66, 0.77, 0.86];

/// Crisp warm-neutral direct afternoon sun base linear RGB (`#FFEDD1`).
pub(crate) const SUN_DAY: [f32; 3] = [1.00, 0.93, 0.82];

/// Muted warm golden-hour low sun base linear RGB.
pub(crate) const SUN_GOLDEN: [f32; 3] = [1.00, 0.76, 0.46];

/// Golden-hour cool pale-blue upper sky zenith linear HDR RGB (AgX-calibrated `#8EACBF`).
pub(crate) const SUNSET_ZENITH: [f32; 3] = [0.42, 0.72, 1.04];

/// Golden-hour muted warm peach-gold horizon linear HDR RGB (AgX-calibrated `#E6B882`).
pub(crate) const SUNSET_HORIZON: [f32; 3] = [1.55, 0.88, 0.40];

/// Blue-hour urban canyon twilight zenith linear HDR RGB (AgX-calibrated `#4F739A`).
pub(crate) const TWILIGHT_ZENITH: [f32; 3] = [0.14, 0.30, 0.58];

/// Blue-hour dusty slate horizon linear HDR RGB (AgX-calibrated `#7A7784`).
pub(crate) const TWILIGHT_HORIZON: [f32; 3] = [0.34, 0.32, 0.40];

/// Deep navy-slate urban night zenith linear HDR RGB (AgX-calibrated `#1C253D`).
pub(crate) const NIGHT_ZENITH: [f32; 3] = [0.022, 0.036, 0.088];

/// Subtle urban skyline bounce night horizon linear HDR RGB (AgX-calibrated `#26325C`).
pub(crate) const NIGHT_HORIZON: [f32; 3] = [0.036, 0.060, 0.175];

/// Cool slate-blue lunar key directional fill linear RGB.
pub(crate) const MOON_KEY: [f32; 3] = [0.24, 0.34, 0.56];

/// Grounded cool slate-blue street canyon shadow fill linear RGB (`#424751`).
pub(crate) const SHADOW_AMBIENT_COOL: [f32; 3] = [0.051, 0.060, 0.080];

/// Neutral warm-gray Manhattan pavement bounce linear RGB.
pub(crate) const PAVEMENT_BOUNCE_DAY: [f32; 3] = [0.14, 0.135, 0.13];

/// Golden-hour weather preset cool upper sky tint linear RGB.
pub(crate) const GOLDEN_HAZE_ZENITH: [f32; 3] = [0.24, 0.37, 0.49];

/// Golden-hour weather preset warm hazy gold-taupe horizon linear RGB.
pub(crate) const GOLDEN_HAZE_HORIZON: [f32; 3] = [0.58, 0.46, 0.32];

/// Nighttime overcast slate cloud-deck linear RGB.
pub(crate) const OVERCAST_NIGHT: [f32; 3] = [0.025, 0.032, 0.055];

/// Daytime overcast neutral gray-blue cloud-deck linear RGB.
pub(crate) const OVERCAST_DAY: [f32; 3] = [0.30, 0.33, 0.36];

/// Inverse of the L0 spherical harmonic basis constant (`1 / 0.282095`).
pub(crate) const SH9_INV_Y00: f32 = 3.544_907_7;

/// Inverse of the L1 spherical harmonic basis constant (`1 / 0.488603`).
pub(crate) const SH9_INV_Y10: f32 = 2.046_653_5;
