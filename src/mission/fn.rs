use super::*;

/// Constructs one of the 9 GTA mission templates by rotating index.
///
/// # Arguments
///
/// - `usize` - Mission template index (`0..9`).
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
            [144.0, 0.2, 0.0],
            4,
            120.0,
            5_000,
        ),
        1 => (
            MissionKind::StuntChallenge,
            MISSION_TITLE_STUNT,
            MISSION_OBJ_STUNT,
            [254.0, 0.2, 0.0],
            1,
            90.0,
            4_500,
        ),
        2 => (
            MissionKind::PoliceEscape,
            MISSION_TITLE_ESCAPE,
            MISSION_OBJ_ESCAPE,
            [72.0, 0.2, 72.0],
            1,
            150.0,
            6_500,
        ),
        3 => (
            MissionKind::BountyTakedown,
            MISSION_TITLE_BOUNTY,
            MISSION_OBJ_BOUNTY,
            [-72.0, 0.2, -72.0],
            1,
            120.0,
            7_500,
        ),
        4 => (
            MissionKind::HarborSmuggler,
            MISSION_TITLE_SMUGGLER,
            MISSION_OBJ_SMUGGLER,
            [216.0, 0.2, 168.0],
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
        _ => (
            MissionKind::Vigilante,
            MISSION_TITLE_VIGILANTE,
            MISSION_OBJ_VIGILANTE,
            [288.0, 0.2, -96.0],
            2,
            140.0,
            8_500,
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
            ARG_BEACH => SlashCommand::Teleport(240.0, 0.0),
            ARG_AIRPORT => SlashCommand::Teleport(-180.0, 180.0),
            ARG_HARBOR => SlashCommand::Teleport(216.0, 168.0),
            ARG_DOWNTOWN => SlashCommand::Teleport(0.0, 18.0),
            _ => {
                let tx: f32 = arg1.parse::<f32>().unwrap_or(0.0);
                let tz: f32 = arg2.parse::<f32>().unwrap_or(18.0);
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
        _ => SlashCommand::Unknown,
    }
}
