use super::*;

/// Inherent implementation of [`MixerState`].
impl MixerState {
    /// Creates a new unmuted mixer state with an empty voice pool.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized mixer state.
    pub(crate) fn create() -> Self {
        Self {
            voices: Vec::with_capacity(32),
            muted: false,
            master_volume: 1.0,
            sfx_volume: 1.0,
            radio_volume: 0.85,
            seed: MIXER_INIT_SEED,
        }
    }

    /// Advances the internal LFSR PRNG and returns a value in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Pseudo-random sample.
    pub(crate) fn next_rand(&mut self) -> f32 {
        let mut x: u32 = self.get_seed();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.set_seed(x);
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Triggers a procedural GTA sound effect by pushing voices into the mixer.
    ///
    /// # Arguments
    ///
    /// - `SoundEvent` - Sound event to synthesize.
    pub(crate) fn trigger(&mut self, event: SoundEvent) {
        if self.get_muted() {
            return;
        }
        let master: f32 = self.get_master_volume().clamp(0.0, 1.0);
        let channel_gain: f32 = if matches!(event, SoundEvent::SynthwaveNote) {
            master * self.get_radio_volume().clamp(0.0, 1.0)
        } else {
            master * self.get_sfx_volume().clamp(0.0, 1.0)
        };
        if channel_gain <= 0.005 {
            return;
        }
        if self.get_voices().len() > MIXER_VOICE_LIMIT {
            let _: Voice = self.get_mut_voices().remove(0);
        }
        let jitter: f32 = 1.0 + self.next_rand() * 0.06;
        let rseed: u32 = self.get_seed().wrapping_add(MIXER_SEED_STEP);
        match event {
            SoundEvent::Gunshot => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::GunCrack { lp: 0.0 },
                    0.0,
                    0.0,
                    0.14,
                    220.0 * jitter,
                    0.46 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::ShotgunBlast => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::GunCrack { lp: 0.0 },
                    0.0,
                    0.0,
                    0.26,
                    110.0 * jitter,
                    0.62 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::Explosion => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ExplosionBoom { lp: 0.0 },
                    0.0,
                    0.0,
                    0.85,
                    58.0,
                    0.72 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::Crash => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::GunCrack { lp: 0.0 },
                    0.0,
                    0.0,
                    0.22,
                    140.0 * jitter,
                    0.50 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::CarHorn => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::HornTone,
                    0.0,
                    0.0,
                    0.28,
                    415.0,
                    0.28 * channel_gain,
                    rseed,
                ));
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::HornTone,
                    0.0,
                    0.0,
                    0.28,
                    523.0,
                    0.22 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::TireScreech => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ScreechTone,
                    0.0,
                    0.0,
                    0.18,
                    920.0 * jitter,
                    0.16 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::NitroBoost => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::NitroWhoosh { lp: 0.0 },
                    0.0,
                    0.0,
                    0.28,
                    280.0 * jitter,
                    0.34 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::SirenChirp => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::SirenSweep,
                    0.0,
                    0.0,
                    0.55,
                    680.0,
                    0.18 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::CashChime => {
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ChimeTone,
                    0.0,
                    0.0,
                    0.35,
                    880.0,
                    0.24 * channel_gain,
                    rseed,
                ));
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::ChimeTone,
                    0.0,
                    0.0,
                    0.45,
                    1318.5,
                    0.22 * channel_gain,
                    rseed,
                ));
            }
            SoundEvent::SynthwaveNote => {
                let idx: usize = (rseed as usize) % SYNTHWAVE_NOTES.len();
                self.get_mut_voices().push(Voice::new(
                    VoiceKind::SynthPad,
                    0.0,
                    0.0,
                    1.6,
                    SYNTHWAVE_NOTES[idx],
                    0.10 * channel_gain,
                    rseed,
                ));
            }
        }
    }

    /// Mixes all active procedural voices into a 16-bit mono PCM buffer.
    ///
    /// # Arguments
    ///
    /// - `&mut [i16]` - Destination PCM samples.
    /// - `f32` - Output sample rate in Hz.
    pub fn mix_into(&mut self, out: &mut [i16], sample_rate: f32) {
        let dt: f32 = 1.0 / sample_rate;
        for sample in out.iter_mut() {
            let mut acc: f32 = 0.0;
            let mut i: usize = 0;
            while i < self.get_voices().len() {
                let mut v: Voice = self.get_voices()[i];
                v.set_age(v.get_age() + dt);
                if v.get_age() >= v.get_duration() {
                    let _: Voice = self.get_mut_voices().swap_remove(i);
                    continue;
                }
                let t: f32 = v.get_age() / v.get_duration();
                let env: f32 = (1.0 - t).powi(2);
                let mut r: u32 = v.get_rng();
                r ^= r << 13;
                r ^= r >> 17;
                r ^= r << 5;
                v.set_rng(r);
                let noise: f32 = (r as f32 / u32::MAX as f32) * 2.0 - 1.0;
                let mut kind: VoiceKind = v.get_kind();
                let s: f32 = match &mut kind {
                    VoiceKind::GunCrack { lp } => {
                        *lp += 0.35 * (noise - *lp);
                        let f: f32 = v.get_freq() * (1.0 - t * 0.6);
                        v.set_phase(v.get_phase() + f * dt * TAU);
                        (*lp * 0.72 + v.get_phase().sin() * 0.28) * (1.0 - t).powf(1.5)
                    }
                    VoiceKind::ExplosionBoom { lp } => {
                        *lp += 0.08 * (noise - *lp);
                        v.set_phase(v.get_phase() + (v.get_freq() * (1.0 - t * 0.55)) * dt * TAU);
                        (*lp * 0.78 + v.get_phase().sin() * 0.52) * (1.0 - t).powf(1.3)
                    }
                    VoiceKind::HornTone => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let sq: f32 = (v.get_phase().sin() * 2.2).clamp(-1.0, 1.0);
                        sq * (t * 15.0).min(1.0) * (1.0 - t).min(0.25) * 4.0
                    }
                    VoiceKind::ScreechTone => {
                        let f: f32 = v.get_freq() + (t * 14.0).sin() * 75.0;
                        v.set_phase(v.get_phase() + f * dt * TAU);
                        (v.get_phase().sin() * 0.65 + noise * 0.35) * env
                    }
                    VoiceKind::NitroWhoosh { lp } => {
                        *lp += 0.16 * (noise - *lp);
                        v.set_phase(v.get_phase() + (v.get_freq() * (0.8 + t * 0.8)) * dt * TAU);
                        (*lp * 0.8 + v.get_phase().sin() * 0.2) * (t * 8.0).min(1.0) * env
                    }
                    VoiceKind::SirenSweep => {
                        let sweep: f32 = v.get_freq() + (t * TAU).sin() * 210.0;
                        v.set_phase(v.get_phase() + sweep * dt * TAU);
                        v.get_phase().sin() * (t * 10.0).min(1.0) * (1.0 - t * 0.3)
                    }
                    VoiceKind::ChimeTone => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        (v.get_phase().sin() + (v.get_phase() * 2.0).sin() * 0.25) * env
                    }
                    VoiceKind::SynthPad => {
                        v.set_phase(v.get_phase() + v.get_freq() * dt * TAU);
                        let saw: f32 = (v.get_phase().sin() * 0.7
                            + (v.get_phase() * 2.0).sin() * 0.3)
                            * (t * 6.0).min(1.0);
                        saw * (-v.get_age() * 1.4).exp()
                    }
                };
                v.set_kind(kind);
                self.get_mut_voices()[i] = v;
                acc += s * v.get_gain();
                i += 1;
            }
            let clamped: f32 = acc.clamp(-0.95, 0.95);
            *sample = (clamped * 32767.0) as i16;
        }
    }
}

/// Inherent implementation of [`AudioEngine`].
impl AudioEngine {
    /// Initializes the real-time CoreAudio synthesizer or a silent headless engine.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether running in headless mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Audio engine instance.
    pub fn create(headless: bool) -> Self {
        let mixer: Arc<Mutex<MixerState>> = Arc::new(Mutex::new(MixerState::create()));
        #[cfg(target_os = "macos")]
        let queue: Option<MacAudioQueue> = if headless {
            None
        } else {
            MacAudioQueue::start(Arc::clone(&mixer))
        };
        #[cfg(not(target_os = "macos"))]
        let _: bool = headless;
        Self {
            mixer,
            #[cfg(target_os = "macos")]
            queue,
        }
    }

    /// Plays a procedural sound effect immediately without blocking the render loop.
    ///
    /// # Arguments
    ///
    /// - `SoundEvent` - Sound effect to trigger.
    pub fn play(&self, event: SoundEvent) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.trigger(event);
        }
    }

    /// Mixes the next mono 16-bit PCM audio block into `out` at `sample_rate` Hz.
    ///
    /// # Arguments
    ///
    /// - `&mut [i16]` - Destination PCM sample slice.
    /// - `f32` - Output sample rate in Hz.
    pub fn render_pcm_block(&self, out: &mut [i16], sample_rate: f32) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.mix_into(out, sample_rate);
        }
    }

    /// Applies persisted master, SFX, radio volume sliders and mute state to the audio mixer.
    ///
    /// # Arguments
    ///
    /// - `f32` - Master gain scalar in `[0.0, 1.0]`.
    /// - `f32` - Sound effects gain scalar in `[0.0, 1.0]`.
    /// - `f32` - Radio music gain scalar in `[0.0, 1.0]`.
    /// - `bool` - Whether all audio output is muted.
    pub fn apply_settings(&self, master: f32, sfx: f32, radio: f32, muted: bool) {
        if let Ok(mut guard) = self.get_mixer().lock() {
            guard.set_master_volume(master.clamp(0.0, 1.0));
            guard.set_sfx_volume(sfx.clamp(0.0, 1.0));
            guard.set_radio_volume(radio.clamp(0.0, 1.0));
            guard.set_muted(muted);
            if muted {
                guard.get_mut_voices().clear();
            }
        }
    }

    /// Toggles global audio mute state and returns the updated mute status.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if muted after toggling.
    pub fn toggle_mute(&self) -> bool {
        if let Ok(mut guard) = self.get_mixer().lock() {
            let next_muted: bool = !guard.get_muted();
            guard.set_muted(next_muted);
            if next_muted {
                guard.get_mut_voices().clear();
            }
            next_muted
        } else {
            false
        }
    }
}

#[cfg(target_os = "macos")]
/// Implements [`Drop`] for [`MacAudioQueue`].
impl Drop for MacAudioQueue {
    /// Stops and disposes the native CoreAudio queue and releases mixer context.
    fn drop(&mut self) {
        unsafe {
            let _: i32 = AudioQueueStop(self.get_queue(), 1);
            let _: i32 = AudioQueueDispose(self.get_queue(), 1);
            if !self.get_user_data().is_null() {
                drop(Box::from_raw(self.get_user_data()));
            }
        }
    }
}

#[cfg(target_os = "macos")]
/// Inherent implementation of [`MacAudioQueue`].
impl MacAudioQueue {
    /// Starts a macOS CoreAudio linear PCM output queue.
    ///
    /// # Arguments
    ///
    /// - `Arc<Mutex<MixerState>>` - Shared mixer handle.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Active CoreAudio queue handle on success.
    pub(crate) fn start(mixer: Arc<Mutex<MixerState>>) -> Option<Self> {
        let format: AudioStreamBasicDescription = AudioStreamBasicDescription {
            m_sample_rate: SAMPLE_RATE,
            m_format_id: LPCM_FORMAT_ID,
            m_format_flags: LPCM_FORMAT_FLAGS,
            m_bytes_per_packet: 2,
            m_frames_per_packet: 1,
            m_bytes_per_frame: 2,
            m_channels_per_frame: 1,
            m_bits_per_channel: 16,
            m_reserved: 0,
        };
        let user_data: *mut Arc<Mutex<MixerState>> = Box::into_raw(Box::new(mixer));
        let mut queue: *mut c_void = null_mut();
        let status: i32 = unsafe {
            AudioQueueNewOutput(
                &format,
                audio_queue_callback,
                user_data as *mut c_void,
                null_mut(),
                null_mut(),
                0,
                &mut queue,
            )
        };
        if status != 0 || queue.is_null() {
            unsafe {
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        let byte_size: u32 = BUFFER_FRAMES * 2;
        for _ in 0..NUM_BUFFERS {
            let mut buf: *mut AudioQueueBuffer = null_mut();
            let alloc_st: i32 = unsafe { AudioQueueAllocateBuffer(queue, byte_size, &mut buf) };
            if alloc_st == 0 && !buf.is_null() {
                audio_queue_callback(user_data as *mut c_void, queue, buf);
            }
        }
        let start_st: i32 = unsafe { AudioQueueStart(queue, null()) };
        if start_st != 0 {
            unsafe {
                let _: i32 = AudioQueueDispose(queue, 1);
                drop(Box::from_raw(user_data));
            }
            return None;
        }
        Some(Self { queue, user_data })
    }
}
