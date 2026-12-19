use super::*;

/// Ammunition state for one slot in the player's weapon wheel.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct WeaponSlot {
    #[get(type(copy))]
    pub(crate) kind: WeaponKind,
    #[get(type(copy))]
    pub(crate) ammo_in_mag: u16,
    #[get(type(copy))]
    pub(crate) reserve_ammo: u16,
}

/// Active ballistic bullet or explosive rocket in flight.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct Projectile {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) vel: [f32; 3],
    #[get(type(copy))]
    pub(crate) ttl: f32,
    #[get(type(copy))]
    pub(crate) damage: f32,
    #[get(type(copy))]
    pub(crate) explosive: bool,
    #[get(type(copy))]
    pub(crate) from_player: bool,
}

/// Recorded explosive detonation event to apply splash damage and VFX.
#[derive(Clone, Copy, CustomDebug, Data, New)]
pub struct ExplosionEvent {
    #[get(type(copy))]
    pub(crate) pos: [f32; 3],
    #[get(type(copy))]
    pub(crate) radius: f32,
    #[get(type(copy))]
    pub(crate) damage: f32,
}

/// Player weapon inventory, firing cadence, recoil, and live projectile pool.
#[derive(Clone, CustomDebug, Data)]
pub struct CombatSystem {
    pub(crate) slots: [WeaponSlot; WEAPON_SLOT_COUNT],
    #[get(type(copy))]
    pub(crate) active_slot: usize,
    #[get(type(copy))]
    pub(crate) fire_cooldown: f32,
    #[get(type(copy))]
    pub(crate) muzzle_flash: f32,
    #[get(type(copy))]
    pub(crate) recoil_kick: f32,
    pub(crate) projectiles: Vec<Projectile>,
}
