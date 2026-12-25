use super::*;

/// Constructs one of the 10 GTA mission templates by rotating index.
///
/// # Arguments
///
/// - `usize` - Mission template index (`0..10`).
///
/// # Returns
///
/// - `ActiveMission` - Configured mission instance.
pub(crate) fn build_mission_by_index(idx: usize) -> ActiveMission {
    let (kind, title, objective, target_pos, total_steps, time_left, reward_cash): (
        MissionKind,
        &'static str,
        &'static str,
        [f32; 3],
        u32,
        f32,
        u32,
    ) = match idx % MISSION_TEMPLATE_COUNT {
        0 => (
            MissionKind::StreetRace,
            MISSION_TITLE_RACE,
            MISSION_OBJ_RACE,
            [192.0, 0.2, 0.0],
            4,
            120.0,
            5_000,
        ),
        1 => (
            MissionKind::StuntChallenge,
            MISSION_TITLE_STUNT,
            MISSION_OBJ_STUNT,
            [716.0, 0.2, 48.0],
            1,
            90.0,
            4_500,
        ),
        2 => (
            MissionKind::PoliceEscape,
            MISSION_TITLE_ESCAPE,
            MISSION_OBJ_ESCAPE,
            [96.0, 0.22, 96.0],
            1,
            150.0,
            6_500,
        ),
        3 => (
            MissionKind::BountyTakedown,
            MISSION_TITLE_BOUNTY,
            MISSION_OBJ_BOUNTY,
            [-96.0, 0.22, -96.0],
            1,
            120.0,
            7_500,
        ),
        4 => (
            MissionKind::HarborSmuggler,
            MISSION_TITLE_SMUGGLER,
            MISSION_OBJ_SMUGGLER,
            [480.0, 0.25, 576.0],
            1,
            110.0,
            5_500,
        ),
        5 => (
            MissionKind::BankHeist,
            MISSION_TITLE_HEIST,
            MISSION_OBJ_HEIST,
            [1180.0, 0.36, 0.0],
            1,
            180.0,
            18_000,
        ),
        6 => (
            MissionKind::ArmoredTruck,
            MISSION_TITLE_ARMORED,
            MISSION_OBJ_ARMORED,
            [-480.0, 0.25, 560.0],
            1,
            140.0,
            12_000,
        ),
        7 => (
            MissionKind::TaxiFare,
            MISSION_TITLE_TAXI,
            MISSION_OBJ_TAXI,
            [192.0, 0.2, 96.0],
            3,
            150.0,
            4_200,
        ),
        8 => (
            MissionKind::Vigilante,
            MISSION_TITLE_VIGILANTE,
            MISSION_OBJ_VIGILANTE,
            [288.0, 0.2, -96.0],
            2,
            140.0,
            8_500,
        ),
        _ => (
            MissionKind::Rampage,
            MISSION_TITLE_RAMPAGE,
            MISSION_OBJ_RAMPAGE,
            [384.0, 0.25, 0.0],
            8,
            90.0,
            14_000,
        ),
    };
    ActiveMission {
        kind,
        title,
        objective,
        target_pos,
        checkpoints_done: 0,
        checkpoints_total: total_steps,
        time_left,
        reward_cash,
    }
}

/// Converts a named district into a [`SlashCommand::Teleport`] target using its canonical spawn coordinates.
///
/// # Arguments
///
/// - `District` - Destination Vice Coast district.
///
/// # Returns
///
/// - `SlashCommand` - Teleport command targeting `(spawn_x, spawn_z)`.
fn teleport_district(district: District) -> SlashCommand {
    let sp: [f32; 3] = district.spawn_point();
    SlashCommand::Teleport(sp[0], sp[2])
}

/// Parses a user slash command string into a typed [`SlashCommand`].
///
/// # Arguments
///
/// - `&str` - Raw input line.
///
/// # Returns
///
/// - `SlashCommand` - Parsed command enum.
pub(crate) fn parse_command_str(raw: &str) -> SlashCommand {
    let trimmed: &str = raw.trim().trim_start_matches('/');
    let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
    let Some(cmd_raw) = parts.next() else {
        return SlashCommand::Unknown;
    };
    let cmd: String = cmd_raw.to_ascii_lowercase();
    let arg1: String = parts.next().unwrap_or_default().to_ascii_lowercase();
    let arg2: String = parts.next().unwrap_or_default().to_ascii_lowercase();
    match cmd.as_str() {
        CMD_CAR => {
            let kind: VehicleKind = match arg1.as_str() {
                ARG_MUSTANG => VehicleKind::Mustang,
                ARG_POLICE => VehicleKind::Police,
                ARG_HELI => VehicleKind::Helicopter,
                ARG_BOAT => VehicleKind::Speedboat,
                ARG_SUV => VehicleKind::Suv,
                ARG_COUPE => VehicleKind::Coupe,
                ARG_BIKE => VehicleKind::Bike,
                ARG_TRUCK => VehicleKind::Truck,
                ARG_SEDAN => VehicleKind::Sedan,
                ARG_LAMBO => VehicleKind::Lambo,
                _ => VehicleKind::Lambo,
            };
            SlashCommand::SpawnCar(kind)
        }
        CMD_WANTED => {
            let stars: u8 = arg1.parse::<u8>().unwrap_or(0).min(5);
            SlashCommand::SetWanted(stars)
        }
        CMD_TIME => {
            let hour: f32 = match arg1.as_str() {
                ARG_NIGHT => 22.5,
                ARG_SUNSET => 18.2,
                ARG_NOON => 12.5,
                _ => arg1.parse::<f32>().unwrap_or(17.5).rem_euclid(24.0),
            };
            SlashCommand::SetTime(hour)
        }
        CMD_WEATHER => {
            let rain: bool = match arg1.as_str() {
                ARG_RAIN => true,
                ARG_CLEAR => false,
                _ => false,
            };
            SlashCommand::SetWeather(rain)
        }
        CMD_TP => match arg1.as_str() {
            ARG_BEACH => teleport_district(District::ViceBeach),
            ARG_AIRPORT => teleport_district(District::SunsetAirport),
            ARG_HARBOR => teleport_district(District::HarborDocks),
            ARG_DOWNTOWN => teleport_district(District::Downtown),
            ARG_NEON => teleport_district(District::NeonStrip),
            ARG_ISLAND => teleport_district(District::StarfishIsland),
            ARG_MILITARY => teleport_district(District::MilitaryBase),
            ARG_HILLS => teleport_district(District::PalmHills),
            ARG_VINEWOOD => teleport_district(District::VinewoodHills),
            ARG_HIGHWAY => teleport_district(District::CoastalHighway),
            _ => {
                let tx: f32 = arg1.parse::<f32>().unwrap_or(0.0);
                let tz: f32 = arg2.parse::<f32>().unwrap_or(22.0);
                SlashCommand::Teleport(tx, tz)
            }
        },
        CMD_HEAL => SlashCommand::Heal,
        CMD_MONEY => {
            let amt: u32 = arg1.parse::<u32>().unwrap_or(10_000);
            SlashCommand::AddMoney(amt)
        }
        CMD_WEAPONS => SlashCommand::GiveWeapons,
        CMD_MISSION => SlashCommand::StartMission,
        CMD_GOD => SlashCommand::ToggleGod,
        CMD_PHOTO => SlashCommand::TogglePhoto,
        CMD_SAVE => SlashCommand::SaveGame,
        CMD_LOAD => SlashCommand::LoadGame,
        CMD_CHEAT => SlashCommand::OpenTrainer,
        _ => SlashCommand::Unknown,
    }
}
