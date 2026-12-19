/// CoreAudio output sample rate in hertz.
pub const SAMPLE_RATE: f64 = 44_100.0;

/// Maximum simultaneous procedural synthesizer voices.
pub const MIXER_VOICE_LIMIT: usize = 24;

pub(crate) const MIXER_INIT_SEED: u32 = 0x9E37_79B9;
pub(crate) const MIXER_SEED_STEP: u32 = 0x517C_C1B7;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_ID: u32 = 0x6C70_636D;
#[cfg(target_os = "macos")]
pub(crate) const LPCM_FORMAT_FLAGS: u32 = 12;
#[cfg(target_os = "macos")]
pub(crate) const BUFFER_FRAMES: u32 = 1024;
#[cfg(target_os = "macos")]
pub(crate) const NUM_BUFFERS: usize = 3;
pub(crate) const SYNTHWAVE_NOTES: [f32; 8] =
    [110.0, 130.81, 146.83, 164.81, 196.0, 220.0, 261.63, 329.63];
