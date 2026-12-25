use super::*;

/// Interactive Cheat Trainer category tab.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CheatTrainerTab {
    /// Player vitals, movement multipliers, god mode, and global cheat reset.
    #[default]
    Player,
    /// Instant vehicle spawning, repair, nitro boost, and indestructibility.
    Vehicles,
    /// Full 12-weapon arsenal grant, infinite ammo, and instant cash injection.
    Weapons,
    /// Meteorological weather presets, time-of-day jumps, and clock freeze.
    World,
    /// Direct Wanted star adjustment and permanent Never Wanted immunity.
    Wanted,
    /// Instant teleportation to custom waypoint, 12 landmarks, and 10 districts.
    Teleport,
    /// Free-camera Photo Mode toggle, color grading filters, and HUD hiding.
    PhotoMode,
}

/// Post-process color grading preset selectable inside Photo Mode.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum PhotoFilter {
    /// Neutral photorealistic tone with no artistic tint.
    #[default]
    Natural,
    /// High-contrast Miami magenta and cyan neon night grade.
    ViceNeon,
    /// Warm golden-hour cinema split tone with rich amber highlights.
    GoldenCinema,
    /// Crisp high-contrast monochrome silver-gelatin film noir grade.
    Noir,
    /// Dreamy retro pastel pink, violet, and turquoise vaporwave grade.
    Vaporwave,
}

/// Action triggered either by the interactive Cheat Trainer or classic cheat code entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CheatAction {
    /// Toggles player invulnerability to health, fall, and explosion damage.
    ToggleGodMode,
    /// Restores player health and body armor to 100%.
    FullHealArmor,
    /// Toggles enhanced vertical jump impulse multiplier.
    ToggleSuperJump,
    /// Toggles enhanced on-foot sprint velocity multiplier.
    ToggleSuperRun,
    /// Toggles reduced moon-like vertical gravity.
    ToggleLowGravity,
    /// Cycles simulation time scale across `1.0x -> 0.5x -> 0.25x -> 1.0x`.
    CycleSlowMo,
    /// Spawns a fresh vehicle of the specified archetype near the player.
    SpawnVehicle(VehicleKind),
    /// Repairs the active vehicle to full durability and fires an instant nitro surge.
    RepairAndBoostVehicle,
    /// Toggles damage and fire immunity on the player's current vehicle.
    ToggleVehicleIndestructible,
    /// Unlocks all 12 weapons and refills all magazines and reserve ammo.
    GiveAllWeapons,
    /// Toggles infinite magazine ammunition with zero reload interruptions.
    ToggleNoReload,
    /// Grants a large instant cash injection to the player wallet.
    MaxCash,
    /// Switches the open-world meteorological weather preset immediately.
    SetWeather(WeatherKind),
    /// Jumps the world clock to the specified 24-hour time value.
    SetTimeHour(f32),
    /// Toggles freezing the diurnal day/night clock at its current hour.
    ToggleFreezeTime,
    /// Sets the police Wanted level directly to the specified star count (`0..=5`).
    SetWantedStars(u8),
    /// Toggles permanent immunity from accruing Wanted stars.
    ToggleNeverWanted,
    /// Teleports the player to the canonical spawn point of the specified district.
    TeleportDistrict(District),
    /// Teleports the player to the indexed iconic Vice Coast landmark.
    TeleportLandmark(usize),
    /// Teleports the player to the currently placed custom map waypoint.
    TeleportWaypoint,
    /// Toggles Free-Cam Photo Mode on or off.
    TogglePhotoMode,
    /// Cycles through the five Photo Mode artistic color grading filters.
    CyclePhotoFilter,
    /// Toggles hiding all HUD overlays while inside Photo Mode.
    TogglePhotoHud,
    /// Resets Photo Mode camera roll, pitch, and field of view to defaults.
    ResetPhotoCamera,
    /// Disables all active toggle cheats and restores default simulation scales.
    ResetAllCheats,
}
