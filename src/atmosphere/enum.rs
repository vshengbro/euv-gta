/// Dynamic Vice Coast meteorological weather preset.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WeatherKind {
    /// Crisp tropical coastal sunlight and clear skies.
    Clear,
    /// Soft marine cloud deck with diffused daylight.
    Cloudy,
    /// Golden tropical atmospheric haze with rich sun scattering.
    SunsetHaze,
    /// Coastal downpour with rain streaks and mirror-wet asphalt.
    Rain,
    /// Severe tropical thunderstorm with lightning flashes and heavy rain.
    Thunderstorm,
    /// Dense coastal ocean mist with reduced visibility.
    Fog,
}
