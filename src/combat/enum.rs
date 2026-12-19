/// Selectable player weapon archetype across the 12-slot real-world GTA arsenal.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum WeaponKind {
    /// Close-range melee strike with unlimited stamina.
    Fists = 0,
    /// Accurate 9mm semi-automatic Glock 19 sidearm.
    Pistol = 1,
    /// Heavy .50 AE Desert Eagle magnum handgun.
    DesertEagle = 2,
    /// Rapid-fire close-quarters H&K MP5A3 submachine gun.
    Smg = 3,
    /// High-velocity M4A1 tactical assault carbine.
    Rifle = 4,
    /// Hard-hitting 7.62mm AK-47 Kalashnikov assault rifle.
    Ak47 = 5,
    /// Devastating 5-pellet Remington 870 pump shotgun.
    Shotgun = 6,
    /// Rapid 7-pellet Franchi SPAS-12 semi-automatic combat shotgun.
    Spas12 = 7,
    /// Long-range high-damage M24 SWS precision sniper rifle.
    Sniper = 8,
    /// Sustained-fire 100-round M249 SAW light machine gun.
    Lmg = 9,
    /// Ultra-high-RPM M134 6-barrel rotary minigun.
    Minigun = 10,
    /// High-explosive RPG-7 rocket launcher capable of detonating vehicles.
    Rpg = 11,
}
