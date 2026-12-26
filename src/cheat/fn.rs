use super::*;

/// Clamps a potentially non-finite float into `[min, max]`, returning `fallback` when non-finite.
///
/// # Arguments
///
/// - `f32` - Input scalar value.
/// - `f32` - Fallback value when input is NaN or infinite.
/// - `f32` - Inclusive lower bound.
/// - `f32` - Inclusive upper bound.
///
/// # Returns
///
/// - `f32` - Finite clamped scalar.
pub(crate) fn clamp_finite(val: f32, fallback: f32, min: f32, max: f32) -> f32 {
    if val.is_finite() {
        val.clamp(min, max)
    } else {
        fallback
    }
}

/// Checks whether the trailing characters of `buffer` match any classic GTA cheat code.
///
/// # Arguments
///
/// - `&str` - Uppercase ASCII sliding input buffer.
///
/// # Returns
///
/// - `Option<(CheatAction, &'static str)>` - Matched cheat action and activation caption.
pub(crate) fn match_classic_cheat_code(buffer: &str) -> Option<(CheatAction, &'static str)> {
    for &(code, action, label) in CLASSIC_CHEAT_CODES.iter() {
        if buffer.ends_with(code) {
            return Some((action, label));
        }
    }
    None
}

/// Builds the ordered list of selectable trainer items for the active [`CheatTrainerTab`].
///
/// # Arguments
///
/// - `&CheatState` - Current cheat state used to reflect active toggle indicators.
///
/// # Returns
///
/// - `Vec<CheatTrainerItem>` - Menu rows for the selected tab.
pub(crate) fn build_trainer_tab_items(state: &CheatState) -> Vec<CheatTrainerItem> {
    let mut items: Vec<CheatTrainerItem> = Vec::with_capacity(24);
    match state.get_trainer_tab() {
        CheatTrainerTab::Player => {
            items.push(CheatTrainerItem::new(
                ITEM_GOD_MODE,
                CheatAction::ToggleGodMode,
                state.get_god_mode(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_FULL_HEAL_ARMOR,
                CheatAction::FullHealArmor,
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SUPER_JUMP,
                CheatAction::ToggleSuperJump,
                state.get_super_jump(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SUPER_RUN,
                CheatAction::ToggleSuperRun,
                state.get_super_run(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_LOW_GRAVITY,
                CheatAction::ToggleLowGravity,
                state.get_low_gravity(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SLOW_MO,
                CheatAction::CycleSlowMo,
                state.get_slow_mo_index() > 0,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_RESET_ALL,
                CheatAction::ResetAllCheats,
                false,
            ));
        }
        CheatTrainerTab::Vehicles => {
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_LAMBO,
                CheatAction::SpawnVehicle(VehicleKind::Lambo),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_MUSTANG,
                CheatAction::SpawnVehicle(VehicleKind::Mustang),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_POLICE,
                CheatAction::SpawnVehicle(VehicleKind::Police),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_BIKE,
                CheatAction::SpawnVehicle(VehicleKind::Bike),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_TRUCK,
                CheatAction::SpawnVehicle(VehicleKind::Truck),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_HELI,
                CheatAction::SpawnVehicle(VehicleKind::Helicopter),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_BOAT,
                CheatAction::SpawnVehicle(VehicleKind::Speedboat),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_SEDAN,
                CheatAction::SpawnVehicle(VehicleKind::Sedan),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_COUPE,
                CheatAction::SpawnVehicle(VehicleKind::Coupe),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_SPAWN_SUV,
                CheatAction::SpawnVehicle(VehicleKind::Suv),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_REPAIR_BOOST,
                CheatAction::RepairAndBoostVehicle,
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_VEHICLE_INDESTRUCTIBLE,
                CheatAction::ToggleVehicleIndestructible,
                state.get_vehicle_indestructible(),
            ));
        }
        CheatTrainerTab::Weapons => {
            items.push(CheatTrainerItem::new(
                ITEM_GIVE_ALL_WEAPONS,
                CheatAction::GiveAllWeapons,
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_NO_RELOAD,
                CheatAction::ToggleNoReload,
                state.get_no_reload(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_MAX_CASH,
                CheatAction::MaxCash,
                false,
            ));
        }
        CheatTrainerTab::World => {
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_CLEAR,
                CheatAction::SetWeather(WeatherKind::Clear),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_CLOUDY,
                CheatAction::SetWeather(WeatherKind::Cloudy),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_HAZE,
                CheatAction::SetWeather(WeatherKind::SunsetHaze),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_RAIN,
                CheatAction::SetWeather(WeatherKind::Rain),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_STORM,
                CheatAction::SetWeather(WeatherKind::Thunderstorm),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WEATHER_FOG,
                CheatAction::SetWeather(WeatherKind::Fog),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_TIME_SUNRISE,
                CheatAction::SetTimeHour(6.5),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_TIME_NOON,
                CheatAction::SetTimeHour(12.5),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_TIME_GOLDEN,
                CheatAction::SetTimeHour(18.0),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_TIME_NIGHT,
                CheatAction::SetTimeHour(22.5),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_FREEZE_TIME,
                CheatAction::ToggleFreezeTime,
                state.get_freeze_time(),
            ));
        }
        CheatTrainerTab::Wanted => {
            items.push(CheatTrainerItem::new(
                ITEM_WANTED_CLEAR,
                CheatAction::SetWantedStars(0),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WANTED_ONE,
                CheatAction::SetWantedStars(1),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WANTED_THREE,
                CheatAction::SetWantedStars(3),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_WANTED_FIVE,
                CheatAction::SetWantedStars(5),
                false,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_NEVER_WANTED,
                CheatAction::ToggleNeverWanted,
                state.get_never_wanted(),
            ));
        }
        CheatTrainerTab::Teleport => {
            items.push(CheatTrainerItem::new(
                ITEM_TELEPORT_WAYPOINT,
                CheatAction::TeleportWaypoint,
                false,
            ));
            for (idx, &landmark_name) in CHEAT_LANDMARK_NAMES.iter().enumerate() {
                items.push(CheatTrainerItem::new(
                    landmark_name,
                    CheatAction::TeleportLandmark(idx),
                    false,
                ));
            }
            for &district in ALL_DISTRICTS.iter() {
                items.push(CheatTrainerItem::new(
                    district.name(),
                    CheatAction::TeleportDistrict(district),
                    false,
                ));
            }
        }
        CheatTrainerTab::PhotoMode => {
            let photo: PhotoModeState = state.get_photo();
            items.push(CheatTrainerItem::new(
                ITEM_PHOTO_TOGGLE,
                CheatAction::TogglePhotoMode,
                photo.get_active(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_PHOTO_FILTER,
                CheatAction::CyclePhotoFilter,
                photo.get_filter() != PhotoFilter::Natural,
            ));
            items.push(CheatTrainerItem::new(
                ITEM_PHOTO_HUD,
                CheatAction::TogglePhotoHud,
                photo.get_hide_hud(),
            ));
            items.push(CheatTrainerItem::new(
                ITEM_PHOTO_RESET,
                CheatAction::ResetPhotoCamera,
                false,
            ));
        }
    }
    items
}

/// Applies artistic color grading to a linear or display RGB triplet for the selected [`PhotoFilter`].
///
/// # Arguments
///
/// - `PhotoFilter` - Active color grading preset.
/// - `[f32; 3]` - Input RGB triplet.
///
/// # Returns
///
/// - `[f32; 3]` - Graded non-negative finite RGB triplet.
pub(crate) fn apply_photo_filter_rgb(filter: PhotoFilter, rgb: [f32; 3]) -> [f32; 3] {
    let r: f32 = clamp_finite(rgb[0], 0.0, 0.0, 8.0);
    let g: f32 = clamp_finite(rgb[1], 0.0, 0.0, 8.0);
    let b: f32 = clamp_finite(rgb[2], 0.0, 0.0, 8.0);
    match filter {
        PhotoFilter::Natural => [r, g, b],
        PhotoFilter::ViceNeon => {
            let nr: f32 = (r * 0.90 + b * 0.04).clamp(0.0, 8.0);
            let ng: f32 = (g * 0.97 + b * 0.03).clamp(0.0, 8.0);
            let nb: f32 = (b * 1.14 + g * 0.04).clamp(0.0, 8.0);
            [nr, ng, nb]
        }
        PhotoFilter::GoldenCinema => {
            let nr: f32 = (r * 1.12 + g * 0.04).clamp(0.0, 8.0);
            let ng: f32 = (g * 1.03 + r * 0.02).clamp(0.0, 8.0);
            let nb: f32 = (b * 0.88 + g * 0.03).clamp(0.0, 8.0);
            [nr, ng, nb]
        }
        PhotoFilter::Noir => {
            let luma: f32 = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let contrast: f32 = ((luma - 0.5) * 1.24 + 0.5).clamp(0.0, 8.0);
            [contrast, contrast, contrast]
        }
        PhotoFilter::Vaporwave => {
            let luma: f32 = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let nr: f32 = (r * 0.88 + luma * 0.14 + 0.012).clamp(0.0, 8.0);
            let ng: f32 = (g * 0.89 + luma * 0.13 + 0.010).clamp(0.0, 8.0);
            let nb: f32 = (b * 0.84 + luma * 0.16 + 0.008).clamp(0.0, 8.0);
            [nr, ng, nb]
        }
    }
}
