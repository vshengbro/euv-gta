/// Active Steam-ready menu modal or radial gameplay overlay.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum MenuModal {
    /// No modal overlay active.
    #[default]
    None,
    /// Full graphics, audio, camera, and HUD settings screen.
    Settings,
    /// Autosave and manual save-slot management screen.
    SaveSlots,
    /// Steam-ready unlockable achievements showcase screen.
    Achievements,
    /// Detailed keyboard, mouse, and cheat reference screen.
    Controls,
    /// GTA V-style 12-slot radial weapon wheel overlay with bullet-time slow-mo.
    WeaponWheel,
}
