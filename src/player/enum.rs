/// High-level game lifecycle screen state.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GamePhase {
    /// Production-grade animated 3D Vice Coast main lobby screen.
    Lobby,
    /// Active open-world gameplay.
    Playing,
    /// Interactive pause menu with character/weather/district controls.
    Paused,
    /// Cinematic Wasted death overlay before hospital respawn.
    Wasted,
    /// Cinematic Busted police arrest overlay before precinct bail respawn.
    Busted,
}

/// Playable GTA5-style switchable protagonist with unique special ability and outfit.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Protagonist {
    /// Master marksman with Bullet-Time slow-motion precision.
    Michael,
    /// Ace street racer with Driving Focus reflex slow-motion and turbo boost.
    Franklin,
    /// Unhinged pilot/brawler with Red Mist Rampage armor and 2x weapon damage.
    Trevor,
}
