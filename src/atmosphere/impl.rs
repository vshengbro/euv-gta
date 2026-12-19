use super::*;

impl WeatherKind {
    /// Returns the human-readable weather label for HUD and lobby display.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Weather display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Clear => WEATHER_NAME_CLEAR,
            Self::Cloudy => WEATHER_NAME_CLOUDY,
            Self::SunsetHaze => WEATHER_NAME_HAZE,
            Self::Rain => WEATHER_NAME_RAIN,
            Self::Thunderstorm => WEATHER_NAME_STORM,
            Self::Fog => WEATHER_NAME_FOG,
        }
    }

    /// Advances to the next weather preset in the cycle.
    ///
    /// # Returns
    ///
    /// - `Self` - Next weather preset.
    pub fn next(self) -> Self {
        match self {
            Self::Clear => Self::Cloudy,
            Self::Cloudy => Self::SunsetHaze,
            Self::SunsetHaze => Self::Rain,
            Self::Rain => Self::Thunderstorm,
            Self::Thunderstorm => Self::Fog,
            Self::Fog => Self::Clear,
        }
    }

    /// Returns whether precipitation streaks fall from the sky in this weather.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for rain or thunderstorm.
    pub fn is_raining(self) -> bool {
        matches!(self, Self::Rain | Self::Thunderstorm)
    }

    /// Returns the normalized precipitation intensity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Precipitation intensity.
    pub fn rain_intensity(self) -> f32 {
        match self {
            Self::Rain => 0.72,
            Self::Thunderstorm => 1.0,
            _ => 0.0,
        }
    }

    /// Returns the target road surface wetness factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Road wetness factor controlling puddle reflections.
    pub fn target_wetness(self) -> f32 {
        match self {
            Self::Rain => 0.85,
            Self::Thunderstorm => 1.0,
            Self::Fog => 0.30,
            Self::Cloudy => 0.15,
            _ => 0.0,
        }
    }
}
