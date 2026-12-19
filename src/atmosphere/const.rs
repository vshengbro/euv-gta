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

/// Clear-weather exponential atmospheric fog density.
pub(crate) const CLEAR_FOG_DENSITY: f32 = 0.00105;

/// Cloudy-weather exponential atmospheric fog density.
pub(crate) const CLOUDY_FOG_DENSITY: f32 = 0.00072;

/// Sunset-haze exponential atmospheric fog density.
pub(crate) const HAZE_FOG_DENSITY: f32 = 0.00095;

/// Rain-weather exponential atmospheric fog density.
pub(crate) const RAIN_FOG_DENSITY: f32 = 0.0018;

/// Thunderstorm exponential atmospheric fog density.
pub(crate) const STORM_FOG_DENSITY: f32 = 0.0024;

/// Dense coastal fog exponential atmospheric fog density.
pub(crate) const DENSE_FOG_DENSITY: f32 = 0.0046;

/// Display name for clear weather.
pub(crate) const WEATHER_NAME_CLEAR: &str = "Clear";

/// Display name for cloudy weather.
pub(crate) const WEATHER_NAME_CLOUDY: &str = "Cloudy";

/// Display name for sunset haze weather.
pub(crate) const WEATHER_NAME_HAZE: &str = "Sunset Haze";

/// Display name for rain weather.
pub(crate) const WEATHER_NAME_RAIN: &str = "Rain";

/// Display name for thunderstorm weather.
pub(crate) const WEATHER_NAME_STORM: &str = "Thunderstorm";

/// Display name for dense fog weather.
pub(crate) const WEATHER_NAME_FOG: &str = "Coastal Fog";
