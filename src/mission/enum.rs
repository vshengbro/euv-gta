use super::*;

/// Archetype of an active GTA open-world mission in Vice Coast.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MissionKind {
    /// Timed multi-checkpoint street race across Neon Strip and Downtown.
    StreetRace,
    /// Complete a high-speed stunt jump off a Vice Coast ramp.
    StuntChallenge,
    /// Evade a 3-star Vice PD pursuit by escaping or hitting Pay 'n' Spray.
    PoliceEscape,
    /// Track down and neutralize an armed Syndicate bounty target.
    BountyTakedown,
    /// High-speed courier sprint from Downtown to the Harbor Docks marina.
    HarborSmuggler,
    /// High-stakes bank vault heist escape to Starfish Island under 4-star heat.
    BankHeist,
    /// Intercept an armored cash convoy drop at Sunset International Airport.
    ArmoredTruck,
    /// Complete 3 timed VIP taxi passenger drop-offs across Vice Coast.
    TaxiFare,
    /// Neutralize a pair of armed street fugitives on a Vice PD vigilante run.
    Vigilante,
    /// High-intensity timed combat rampage neutralizing 8 Syndicate raiders.
    Rampage,
}

/// Parsed slash command from the in-game `/` console.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SlashCommand {
    /// Spawns a vehicle of the given kind in front of the player.
    SpawnCar(VehicleKind),
    /// Sets the Wanted star level (`0..=5`).
    SetWanted(u8),
    /// Sets the 24-hour clock in hours (`0.0..=24.0`).
    SetTime(f32),
    /// Enables or disables tropical storm rain weather.
    SetWeather(bool),
    /// Teleports the player to `(x, z)` coordinates.
    Teleport(f32, f32),
    /// Restores full health, armor, and repairs the current vehicle.
    Heal,
    /// Grants bonus cash to the player wallet.
    AddMoney(u32),
    /// Refills ammunition for all 12 weapons.
    GiveWeapons,
    /// Launches the next Vice Coast mission immediately.
    StartMission,
    /// Toggles invulnerable god mode.
    ToggleGod,
    /// Toggles interactive free-cam photo mode.
    TogglePhoto,
    /// Saves the current Vice Coast session to disk or browser storage.
    SaveGame,
    /// Loads the most recent Vice Coast save slot.
    LoadGame,
    /// Opens or toggles the interactive built-in Cheat Trainer panel.
    OpenTrainer,
    /// Unrecognized command string.
    Unknown,
}
