use super::*;

/// Spawns one or more ballistic projectiles for a discharged weapon.
///
/// # Arguments
///
/// - `&mut Vec<Projectile>` - Active projectile list.
/// - `WeaponKind` - Discharged weapon archetype.
/// - `[f32; 3]` - Muzzle origin.
/// - `[f32; 3]` - Normalized aim direction.
pub(crate) fn spawn_weapon_projectiles(
    list: &mut Vec<Projectile>,
    kind: WeaponKind,
    origin: [f32; 3],
    dir: [f32; 3],
) {
    let speed: f32 = kind.projectile_speed();
    let dmg: f32 = kind.damage();
    let explosive: bool = kind == WeaponKind::Rpg;
    let ttl: f32 = match kind {
        WeaponKind::Fists => 0.14,
        WeaponKind::Shotgun | WeaponKind::Spas12 => 0.58,
        WeaponKind::Sniper => 2.4,
        WeaponKind::Rpg => 3.5,
        _ => 1.6,
    };
    if matches!(kind, WeaponKind::Shotgun | WeaponKind::Spas12) {
        let spreads: &[[f32; 3]] = if kind == WeaponKind::Spas12 {
            &[
                [0.0, 0.0, 0.0],
                [0.048, 0.014, -0.02],
                [-0.048, -0.014, 0.02],
                [0.022, -0.036, 0.03],
                [-0.022, 0.036, -0.03],
                [0.034, 0.028, 0.015],
                [-0.034, -0.028, -0.015],
            ]
        } else {
            &[
                [0.0, 0.0, 0.0],
                [0.045, 0.015, -0.02],
                [-0.045, -0.015, 0.02],
                [0.02, -0.035, 0.03],
                [-0.02, 0.035, -0.03],
            ]
        };
        for &sp in spreads {
            let dx: f32 = dir[0] + sp[0];
            let dy: f32 = dir[1] + sp[1];
            let dz: f32 = dir[2] + sp[2];
            let len: f32 = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-5);
            list.push(Projectile::new(
                origin,
                [dx / len * speed, dy / len * speed, dz / len * speed],
                ttl,
                dmg,
                false,
                true,
            ));
        }
    } else {
        list.push(Projectile::new(
            origin,
            [dir[0] * speed, dir[1] * speed, dir[2] * speed],
            ttl,
            dmg,
            explosive,
            true,
        ));
    }
}
