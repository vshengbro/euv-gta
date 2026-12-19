/// Procedural GTA sound effects synthesized in real time on CoreAudio.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SoundEvent {
    /// Crisp pistol or rifle gunshot crack.
    Gunshot,
    /// Heavy multi-pellet shotgun blast.
    ShotgunBlast,
    /// Deep sub-bass RPG or vehicle explosion boom.
    Explosion,
    /// Vehicle collision metallic crunch.
    Crash,
    /// Dual-tone car horn honk.
    CarHorn,
    /// High-pitched tire screech burst during handbrake drift.
    TireScreech,
    /// Jet-like nitrous oxide boost whoosh.
    NitroBoost,
    /// Vice PD police siren wail chirp.
    SirenChirp,
    /// Uplifting cash / mission completion arpeggio chime.
    CashChime,
    /// Warm 80s Vice Coast synthwave bass/pad note.
    SynthwaveNote,
}

/// Internal DSP oscillator/filter envelope mode for a synthesizer voice.
#[derive(Clone, Copy, Debug)]
pub(crate) enum VoiceKind {
    GunCrack { lp: f32 },
    ExplosionBoom { lp: f32 },
    HornTone,
    ScreechTone,
    NitroWhoosh { lp: f32 },
    SirenSweep,
    ChimeTone,
    SynthPad,
}
