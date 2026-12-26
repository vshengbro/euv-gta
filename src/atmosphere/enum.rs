/// Dynamic Manhattan meteorological weather preset.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WeatherKind {
    /// Crisp sunlit urban afternoon sky with soft aerial perspective haze.
    Clear,
    /// Soft overcast cloud deck with diffused architectural daylight.
    Cloudy,
    /// Muted warm golden-hour atmospheric haze over the Manhattan skyline.
    SunsetHaze,
    /// Urban downpour with silver-gray rain streaks and wet reflective asphalt.
    Rain,
    /// Heavy metropolitan thunderstorm with lightning flashes and wet streets.
    Thunderstorm,
    /// Dense Hudson and harbor mist with reduced skyline visibility.
    Fog,
}
