use super::*;

/// Single active synthesizer voice in the real-time audio mixer.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub(crate) struct Voice {
    #[get(type(copy))]
    pub(crate) kind: VoiceKind,
    #[get(type(copy))]
    pub(crate) age: f32,
    #[get(type(copy))]
    pub(crate) phase: f32,
    #[get(type(copy))]
    pub(crate) duration: f32,
    #[get(type(copy))]
    pub(crate) freq: f32,
    #[get(type(copy))]
    pub(crate) gain: f32,
    #[get(type(copy))]
    pub(crate) rng: u32,
}

/// Shared lock-protected voice pool mixed on the CoreAudio callback thread.
#[derive(Clone, CustomDebug, Data)]
pub(crate) struct MixerState {
    pub(crate) voices: Vec<Voice>,
    #[get(type(copy))]
    pub(crate) muted: bool,
    #[get(type(copy))]
    pub(crate) master_volume: f32,
    #[get(type(copy))]
    pub(crate) sfx_volume: f32,
    #[get(type(copy))]
    pub(crate) radio_volume: f32,
    #[get(type(copy))]
    pub(crate) seed: u32,
}

/// Owned macOS CoreAudio output queue handle.
#[cfg(target_os = "macos")]
#[derive(CustomDebug, Getter)]
pub(crate) struct MacAudioQueue {
    #[get(type(copy))]
    pub(crate) queue: *mut c_void,
    #[get(type(copy))]
    pub(crate) user_data: *mut Arc<Mutex<MixerState>>,
}

/// Real-time procedural CoreAudio sound engine for Vice Coast.
#[derive(CustomDebug, Getter)]
pub struct AudioEngine {
    pub(crate) mixer: Arc<Mutex<MixerState>>,
    #[cfg(target_os = "macos")]
    #[get(skip)]
    pub(crate) queue: Option<MacAudioQueue>,
}

/// CoreAudio stream format descriptor for 16-bit mono linear PCM.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioStreamBasicDescription {
    pub(crate) m_sample_rate: f64,
    pub(crate) m_format_id: u32,
    pub(crate) m_format_flags: u32,
    pub(crate) m_bytes_per_packet: u32,
    pub(crate) m_frames_per_packet: u32,
    pub(crate) m_bytes_per_frame: u32,
    pub(crate) m_channels_per_frame: u32,
    pub(crate) m_bits_per_channel: u32,
    pub(crate) m_reserved: u32,
}

/// CoreAudio output buffer header layout.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct AudioQueueBuffer {
    pub(crate) m_audio_data_bytes_capacity: u32,
    pub(crate) m_audio_data: *mut c_void,
    pub(crate) m_audio_data_byte_size: u32,
    pub(crate) m_user_data: *mut c_void,
    pub(crate) m_packet_description_capacity: u32,
    pub(crate) m_packet_descriptions: *mut c_void,
    pub(crate) m_packet_description_count: u32,
}
