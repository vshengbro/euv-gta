use super::*;

/// Computes the standard IEEE 802.3 CRC32 checksum over `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice to checksum.
///
/// # Returns
///
/// - `u32` - 32-bit IEEE CRC32 digest (`0xCBF4_3926` for `"123456789"`).
pub(crate) fn compute_crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8_u8 {
            let mask: u32 = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC32_IEEE_POLY & mask);
        }
    }
    !crc
}

/// Sanitizes a floating-point scalar, replacing non-finite values with `fallback` and clamping to `[min, max]`.
///
/// # Arguments
///
/// - `f32` - Input scalar value.
/// - `f32` - Default fallback when NaN or infinite.
/// - `f32` - Inclusive minimum bound.
/// - `f32` - Inclusive maximum bound.
///
/// # Returns
///
/// - `f32` - Sanitized finite scalar.
pub(crate) fn sanitize_f32(val: f32, fallback: f32, min: f32, max: f32) -> f32 {
    if val.is_finite() {
        val.clamp(min, max)
    } else {
        fallback
    }
}

/// Appends a single `key=value\n` wire line to `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination payload buffer.
/// - `&str` - Wire field key.
/// - `&str` - Wire field string value.
fn push_kv(out: &mut String, key: &str, value: &str) {
    out.push_str(key);
    out.push('=');
    out.push_str(value);
    out.push('\n');
}

/// Appends a boolean `key=1\n` or `key=0\n` wire line to `out`.
///
/// # Arguments
///
/// - `&mut String` - Destination payload buffer.
/// - `&str` - Wire field key.
/// - `bool` - Boolean flag value.
fn push_kv_bool(out: &mut String, key: &str, value: bool) {
    let flag: &str = if value { "1" } else { "0" };
    push_kv(out, key, flag);
}

/// Parses a wire boolean representation (`"1"` / `"0"` / `"true"` / `"false"`).
///
/// # Arguments
///
/// - `&str` - Encoded boolean string.
///
/// # Returns
///
/// - `Result<bool, SaveLoadError>` - Parsed boolean or [`SaveLoadError::MalformedPayload`].
fn parse_bool_field(val: &str) -> Result<bool, SaveLoadError> {
    match val {
        "1" | "true" => Ok(true),
        "0" | "false" => Ok(false),
        _ => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses an `f32` wire value, rejecting unparseable text as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded floating-point string.
///
/// # Returns
///
/// - `Result<f32, SaveLoadError>` - Parsed float (caller clamps/checks finiteness).
fn parse_f32_field(val: &str) -> Result<f32, SaveLoadError> {
    match val.parse::<f32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses a `u8` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded unsigned 8-bit integer string.
///
/// # Returns
///
/// - `Result<u8, SaveLoadError>` - Parsed integer.
fn parse_u8_field(val: &str) -> Result<u8, SaveLoadError> {
    match val.parse::<u8>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses a `u16` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded unsigned 16-bit integer string.
///
/// # Returns
///
/// - `Result<u16, SaveLoadError>` - Parsed integer.
fn parse_u16_field(val: &str) -> Result<u16, SaveLoadError> {
    match val.parse::<u16>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses a `u32` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded unsigned 32-bit integer string.
///
/// # Returns
///
/// - `Result<u32, SaveLoadError>` - Parsed integer.
fn parse_u32_field(val: &str) -> Result<u32, SaveLoadError> {
    match val.parse::<u32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses a `u64` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded unsigned 64-bit integer string.
///
/// # Returns
///
/// - `Result<u64, SaveLoadError>` - Parsed integer.
fn parse_u64_field(val: &str) -> Result<u64, SaveLoadError> {
    match val.parse::<u64>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses an `i32` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded signed 32-bit integer string.
///
/// # Returns
///
/// - `Result<i32, SaveLoadError>` - Parsed integer.
fn parse_i32_field(val: &str) -> Result<i32, SaveLoadError> {
    match val.parse::<i32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Parses a `usize` wire value, rejecting invalid integers as [`SaveLoadError::MalformedPayload`].
///
/// # Arguments
///
/// - `&str` - Encoded pointer-sized unsigned integer string.
///
/// # Returns
///
/// - `Result<usize, SaveLoadError>` - Parsed integer.
fn parse_usize_field(val: &str) -> Result<usize, SaveLoadError> {
    match val.parse::<usize>() {
        Ok(num) => Ok(num),
        Err(_) => Err(SaveLoadError::MalformedPayload),
    }
}

/// Encodes a [`Protagonist`] into a stable numeric wire code.
///
/// # Arguments
///
/// - `Protagonist` - Protagonist variant to encode.
///
/// # Returns
///
/// - `u8` - Wire enum discriminant.
pub(crate) fn protagonist_to_u8(val: Protagonist) -> u8 {
    match val {
        Protagonist::Michael => 0,
        Protagonist::Franklin => 1,
        Protagonist::Trevor => 2,
    }
}

/// Decodes a [`Protagonist`] from its numeric wire code.
///
/// # Arguments
///
/// - `u8` - Wire enum discriminant.
///
/// # Returns
///
/// - `Result<Protagonist, SaveLoadError>` - Decoded protagonist or error on unknown code.
pub(crate) fn protagonist_from_u8(code: u8) -> Result<Protagonist, SaveLoadError> {
    match code {
        0 => Ok(Protagonist::Michael),
        1 => Ok(Protagonist::Franklin),
        2 => Ok(Protagonist::Trevor),
        _ => Err(SaveLoadError::MalformedPayload),
    }
}

/// Encodes a [`District`] into a stable numeric wire code (`0..=9`).
///
/// # Arguments
///
/// - `District` - District variant to encode.
///
/// # Returns
///
/// - `u8` - Wire enum discriminant.
pub(crate) fn district_to_u8(val: District) -> u8 {
    match val {
        District::Downtown => 0,
        District::ViceBeach => 1,
        District::NeonStrip => 2,
        District::HarborDocks => 3,
        District::PalmHills => 4,
        District::SunsetAirport => 5,
        District::CoastalHighway => 6,
        District::MilitaryBase => 7,
        District::StarfishIsland => 8,
        District::VinewoodHills => 9,
    }
}

/// Decodes a [`District`] from its numeric wire code (`0..=9`).
///
/// # Arguments
///
/// - `u8` - Wire enum discriminant.
///
/// # Returns
///
/// - `Result<District, SaveLoadError>` - Decoded district or error on unknown code.
pub(crate) fn district_from_u8(code: u8) -> Result<District, SaveLoadError> {
    match code {
        0 => Ok(District::Downtown),
        1 => Ok(District::ViceBeach),
        2 => Ok(District::NeonStrip),
        3 => Ok(District::HarborDocks),
        4 => Ok(District::PalmHills),
        5 => Ok(District::SunsetAirport),
        6 => Ok(District::CoastalHighway),
        7 => Ok(District::MilitaryBase),
        8 => Ok(District::StarfishIsland),
        9 => Ok(District::VinewoodHills),
        _ => Err(SaveLoadError::MalformedPayload),
    }
}

/// Returns the single-bit discovery mask corresponding to `district`.
///
/// # Arguments
///
/// - `District` - Vice Coast district.
///
/// # Returns
///
/// - `u16` - One-hot bitmask for the district.
pub(crate) fn district_bit_mask(district: District) -> u16 {
    1_u16 << u32::from(district_to_u8(district))
}

/// Encodes a [`WeatherKind`] into a stable numeric wire code (`0..=5`).
///
/// # Arguments
///
/// - `WeatherKind` - Weather preset to encode.
///
/// # Returns
///
/// - `u8` - Wire enum discriminant.
pub(crate) fn weather_to_u8(val: WeatherKind) -> u8 {
    match val {
        WeatherKind::Clear => 0,
        WeatherKind::Cloudy => 1,
        WeatherKind::SunsetHaze => 2,
        WeatherKind::Rain => 3,
        WeatherKind::Thunderstorm => 4,
        WeatherKind::Fog => 5,
    }
}

/// Decodes a [`WeatherKind`] from its numeric wire code (`0..=5`).
///
/// # Arguments
///
/// - `u8` - Wire enum discriminant.
///
/// # Returns
///
/// - `Result<WeatherKind, SaveLoadError>` - Decoded weather preset or error on unknown code.
pub(crate) fn weather_from_u8(code: u8) -> Result<WeatherKind, SaveLoadError> {
    match code {
        0 => Ok(WeatherKind::Clear),
        1 => Ok(WeatherKind::Cloudy),
        2 => Ok(WeatherKind::SunsetHaze),
        3 => Ok(WeatherKind::Rain),
        4 => Ok(WeatherKind::Thunderstorm),
        5 => Ok(WeatherKind::Fog),
        _ => Err(SaveLoadError::MalformedPayload),
    }
}

/// Encodes a [`VehicleKind`] into a stable numeric wire code (`0..=9`).
///
/// # Arguments
///
/// - `VehicleKind` - Vehicle archetype to encode.
///
/// # Returns
///
/// - `u8` - Wire enum discriminant.
pub(crate) fn vehicle_to_u8(val: VehicleKind) -> u8 {
    match val {
        VehicleKind::Lambo => 0,
        VehicleKind::Mustang => 1,
        VehicleKind::Police => 2,
        VehicleKind::Sedan => 3,
        VehicleKind::Coupe => 4,
        VehicleKind::Suv => 5,
        VehicleKind::Helicopter => 6,
        VehicleKind::Speedboat => 7,
        VehicleKind::Bike => 8,
        VehicleKind::Truck => 9,
    }
}

/// Decodes a [`VehicleKind`] from its numeric wire code (`0..=9`).
///
/// # Arguments
///
/// - `u8` - Wire enum discriminant.
///
/// # Returns
///
/// - `Result<VehicleKind, SaveLoadError>` - Decoded vehicle archetype or error on unknown code.
pub(crate) fn vehicle_from_u8(code: u8) -> Result<VehicleKind, SaveLoadError> {
    match code {
        0 => Ok(VehicleKind::Lambo),
        1 => Ok(VehicleKind::Mustang),
        2 => Ok(VehicleKind::Police),
        3 => Ok(VehicleKind::Sedan),
        4 => Ok(VehicleKind::Coupe),
        5 => Ok(VehicleKind::Suv),
        6 => Ok(VehicleKind::Helicopter),
        7 => Ok(VehicleKind::Speedboat),
        8 => Ok(VehicleKind::Bike),
        9 => Ok(VehicleKind::Truck),
        _ => Err(SaveLoadError::MalformedPayload),
    }
}

/// Splits a CRC-protected wire payload into verified `(key, value)` pairs after validating its IEEE CRC32 footer.
///
/// # Arguments
///
/// - `&str` - Raw wire payload text ending with a `crc=<8-hex>` line.
///
/// # Returns
///
/// - `Result<Vec<(&str, &str)>, SaveLoadError>` - Verified key-value pairs or a corruption/format error.
pub(crate) fn split_and_verify_crc(raw: &str) -> Result<Vec<(&str, &str)>, SaveLoadError> {
    let mut lines: Vec<&str> = raw.lines().collect();
    while let Some(&last) = lines.last() {
        if last.is_empty() {
            let _: Option<&str> = lines.pop();
        } else {
            break;
        }
    }
    if lines.len() < 2 {
        return Err(SaveLoadError::MalformedPayload);
    }
    let crc_line: &str = match lines.pop() {
        Some(line) => line,
        None => return Err(SaveLoadError::MalformedPayload),
    };
    let (crc_key, crc_hex): (&str, &str) = match crc_line.split_once('=') {
        Some(pair) => pair,
        None => return Err(SaveLoadError::MalformedPayload),
    };
    if crc_key != KEY_CRC {
        return Err(SaveLoadError::MalformedPayload);
    }
    if crc_hex.len() != 8 {
        return Err(SaveLoadError::CorruptedChecksum);
    }
    let expected_crc: u32 = match u32::from_str_radix(crc_hex, 16) {
        Ok(val) => val,
        Err(_) => return Err(SaveLoadError::CorruptedChecksum),
    };
    let mut canonical_body: String = String::with_capacity(raw.len());
    let mut pairs: Vec<(&str, &str)> = Vec::with_capacity(lines.len());
    for line in lines {
        canonical_body.push_str(line);
        canonical_body.push('\n');
        let pair: (&str, &str) = match line.split_once('=') {
            Some(kv) => kv,
            None => return Err(SaveLoadError::MalformedPayload),
        };
        pairs.push(pair);
    }
    let actual_crc: u32 = compute_crc32(canonical_body.as_bytes());
    if actual_crc != expected_crc {
        return Err(SaveLoadError::CorruptedChecksum);
    }
    Ok(pairs)
}

/// Serializes a [`SaveSlotData`] snapshot into a deterministic CRC32-protected text wire payload.
///
/// # Arguments
///
/// - `&SaveSlotData` - Save slot snapshot to serialize.
///
/// # Returns
///
/// - `String` - Complete wire text with trailing `crc=<hex>` line.
pub(crate) fn encode_save_slot(data: &SaveSlotData) -> String {
    let mut safe: SaveSlotData = data.clone();
    safe.sanitize();
    let mut out: String = String::with_capacity(768);
    let skills: PlayerSkills = safe.get_skills();
    let pos: [f32; 3] = safe.get_player_pos();
    let wp: [f32; 2] = safe.get_custom_waypoint_xz();
    push_kv(&mut out, KEY_MAGIC, SAVE_MAGIC_SLOT);
    push_kv(&mut out, KEY_SCHEMA, &safe.get_schema_version().to_string());
    push_kv(&mut out, KEY_SLOT, &safe.get_slot_index().to_string());
    push_kv(
        &mut out,
        KEY_TIMESTAMP,
        &safe.get_timestamp_secs().to_string(),
    );
    push_kv(
        &mut out,
        KEY_PLAY_TIME,
        &safe.get_play_time_secs().to_string(),
    );
    push_kv(
        &mut out,
        KEY_PROTAGONIST,
        &protagonist_to_u8(safe.get_protagonist()).to_string(),
    );
    push_kv(
        &mut out,
        KEY_DISTRICT,
        &district_to_u8(safe.get_district()).to_string(),
    );
    push_kv(&mut out, KEY_POS_X, &pos[0].to_string());
    push_kv(&mut out, KEY_POS_Y, &pos[1].to_string());
    push_kv(&mut out, KEY_POS_Z, &pos[2].to_string());
    push_kv(&mut out, KEY_YAW, &safe.get_player_yaw().to_string());
    push_kv(&mut out, KEY_HEALTH, &safe.get_health().to_string());
    push_kv(&mut out, KEY_ARMOR, &safe.get_armor().to_string());
    push_kv(&mut out, KEY_CASH, &safe.get_cash().to_string());
    push_kv(
        &mut out,
        KEY_SKILL_STAMINA,
        &skills.get_stamina().to_string(),
    );
    push_kv(
        &mut out,
        KEY_SKILL_DRIVING,
        &skills.get_driving().to_string(),
    );
    push_kv(
        &mut out,
        KEY_SKILL_SHOOTING,
        &skills.get_shooting().to_string(),
    );
    push_kv(&mut out, KEY_SKILL_FLYING, &skills.get_flying().to_string());
    push_kv(
        &mut out,
        KEY_SKILL_STRENGTH,
        &skills.get_strength().to_string(),
    );
    push_kv(&mut out, KEY_REPUTATION, &safe.get_reputation().to_string());
    push_kv(
        &mut out,
        KEY_STUNT_COUNT,
        &safe.get_stunt_count().to_string(),
    );
    push_kv(
        &mut out,
        KEY_KILL_STREAK,
        &safe.get_kill_streak().to_string(),
    );
    push_kv(
        &mut out,
        KEY_WASTED_COUNT,
        &safe.get_wasted_count().to_string(),
    );
    push_kv(
        &mut out,
        KEY_BUSTED_COUNT,
        &safe.get_busted_count().to_string(),
    );
    push_kv(
        &mut out,
        KEY_TIME_OF_DAY,
        &safe.get_time_of_day().to_string(),
    );
    push_kv(
        &mut out,
        KEY_WEATHER,
        &weather_to_u8(safe.get_weather()).to_string(),
    );
    push_kv(
        &mut out,
        KEY_WEAPON_SLOT,
        &safe.get_active_weapon_slot().to_string(),
    );
    push_kv(
        &mut out,
        KEY_MISSIONS_COMPLETED,
        &safe.get_missions_completed().to_string(),
    );
    push_kv(
        &mut out,
        KEY_NEXT_MISSION_IDX,
        &safe.get_next_mission_idx().to_string(),
    );
    push_kv(
        &mut out,
        KEY_DISCOVERED_MASK,
        &safe.get_discovered_districts_mask().to_string(),
    );
    push_kv(
        &mut out,
        KEY_ACHIEVEMENTS_MASK,
        &safe.get_achievements_mask().to_string(),
    );
    let mut garage_csv: String = String::new();
    for (idx, &veh) in safe.get_garage_vehicles().iter().enumerate() {
        if idx > 0 {
            garage_csv.push(',');
        }
        garage_csv.push_str(&vehicle_to_u8(veh).to_string());
    }
    push_kv(&mut out, KEY_GARAGE, &garage_csv);
    push_kv_bool(
        &mut out,
        KEY_WAYPOINT_ACTIVE,
        safe.get_custom_waypoint_active(),
    );
    push_kv(&mut out, KEY_WAYPOINT_X, &wp[0].to_string());
    push_kv(&mut out, KEY_WAYPOINT_Z, &wp[1].to_string());
    let crc: u32 = compute_crc32(out.as_bytes());
    let crc_hex: String = format!("{crc:08x}");
    push_kv(&mut out, KEY_CRC, &crc_hex);
    out
}

/// Decodes and validates a [`SaveSlotData`] wire payload, automatically migrating legacy `schema=0` saves to v1.
///
/// # Arguments
///
/// - `&str` - Raw CRC32-protected save payload text.
///
/// # Returns
///
/// - `Result<SaveSlotData, SaveLoadError>` - Validated and sanitized save snapshot or error.
pub(crate) fn decode_save_slot(raw: &str) -> Result<SaveSlotData, SaveLoadError> {
    let pairs: Vec<(&str, &str)> = split_and_verify_crc(raw)?;
    let mut magic_ok: bool = false;
    let mut schema_opt: Option<u32> = None;
    for &(key, val) in pairs.iter() {
        if key == KEY_MAGIC && val == SAVE_MAGIC_SLOT {
            magic_ok = true;
        } else if key == KEY_SCHEMA {
            schema_opt = Some(parse_u32_field(val)?);
        }
    }
    if !magic_ok {
        return Err(SaveLoadError::MalformedPayload);
    }
    let schema: u32 = match schema_opt {
        Some(ver) => ver,
        None => return Err(SaveLoadError::MalformedPayload),
    };
    if schema > SAVE_SCHEMA_VERSION {
        return Err(SaveLoadError::UnsupportedSchema(schema));
    }
    let mut data: SaveSlotData = SaveSlotData::default();
    let mut skills: PlayerSkills = data.get_skills();
    let mut pos: [f32; 3] = data.get_player_pos();
    let mut wp: [f32; 2] = data.get_custom_waypoint_xz();
    let mut has_slot: bool = false;
    let mut has_protagonist: bool = false;
    let mut has_district: bool = false;
    let mut has_skills: bool = false;
    let mut has_pos_x: bool = false;
    let mut has_pos_y: bool = false;
    let mut has_pos_z: bool = false;
    let mut has_health: bool = false;
    let mut has_cash: bool = false;
    for &(key, val) in pairs.iter() {
        match key {
            KEY_MAGIC | KEY_SCHEMA => {}
            KEY_SLOT => {
                data.set_slot_index(parse_u8_field(val)?);
                has_slot = true;
            }
            KEY_TIMESTAMP => {
                data.set_timestamp_secs(parse_u64_field(val)?);
            }
            KEY_PLAY_TIME => {
                data.set_play_time_secs(parse_f32_field(val)?);
            }
            KEY_PROTAGONIST => {
                let protagonist: Protagonist = protagonist_from_u8(parse_u8_field(val)?)?;
                data.set_protagonist(protagonist);
                has_protagonist = true;
            }
            KEY_DISTRICT => {
                let district: District = district_from_u8(parse_u8_field(val)?)?;
                data.set_district(district);
                has_district = true;
            }
            KEY_POS_X => {
                pos[0] = parse_f32_field(val)?;
                has_pos_x = true;
            }
            KEY_POS_Y => {
                pos[1] = parse_f32_field(val)?;
                has_pos_y = true;
            }
            KEY_POS_Z => {
                pos[2] = parse_f32_field(val)?;
                has_pos_z = true;
            }
            KEY_YAW => {
                data.set_player_yaw(parse_f32_field(val)?);
            }
            KEY_HEALTH => {
                data.set_health(parse_f32_field(val)?);
                has_health = true;
            }
            KEY_ARMOR => {
                data.set_armor(parse_f32_field(val)?);
            }
            KEY_CASH => {
                data.set_cash(parse_u32_field(val)?);
                has_cash = true;
            }
            KEY_SKILL_STAMINA => {
                skills.set_stamina(parse_f32_field(val)?);
                has_skills = true;
            }
            KEY_SKILL_DRIVING => {
                skills.set_driving(parse_f32_field(val)?);
                has_skills = true;
            }
            KEY_SKILL_SHOOTING => {
                skills.set_shooting(parse_f32_field(val)?);
                has_skills = true;
            }
            KEY_SKILL_FLYING => {
                skills.set_flying(parse_f32_field(val)?);
                has_skills = true;
            }
            KEY_SKILL_STRENGTH => {
                skills.set_strength(parse_f32_field(val)?);
                has_skills = true;
            }
            KEY_REPUTATION => {
                data.set_reputation(parse_i32_field(val)?);
            }
            KEY_STUNT_COUNT => {
                data.set_stunt_count(parse_u32_field(val)?);
            }
            KEY_KILL_STREAK => {
                data.set_kill_streak(parse_u32_field(val)?);
            }
            KEY_WASTED_COUNT => {
                data.set_wasted_count(parse_u32_field(val)?);
            }
            KEY_BUSTED_COUNT => {
                data.set_busted_count(parse_u32_field(val)?);
            }
            KEY_TIME_OF_DAY => {
                data.set_time_of_day(parse_f32_field(val)?);
            }
            KEY_WEATHER => {
                let weather: WeatherKind = weather_from_u8(parse_u8_field(val)?)?;
                data.set_weather(weather);
            }
            KEY_WEAPON_SLOT => {
                data.set_active_weapon_slot(parse_usize_field(val)?);
            }
            KEY_MISSIONS_COMPLETED => {
                data.set_missions_completed(parse_u32_field(val)?);
            }
            KEY_NEXT_MISSION_IDX => {
                data.set_next_mission_idx(parse_usize_field(val)?);
            }
            KEY_DISCOVERED_MASK => {
                data.set_discovered_districts_mask(parse_u16_field(val)?);
            }
            KEY_ACHIEVEMENTS_MASK => {
                data.set_achievements_mask(parse_u32_field(val)?);
            }
            KEY_GARAGE => {
                let mut garage: Vec<VehicleKind> = Vec::new();
                if !val.is_empty() {
                    for part in val.split(',') {
                        if garage.len() >= SAVE_MAX_GARAGE_VEHICLES {
                            break;
                        }
                        let kind: VehicleKind = vehicle_from_u8(parse_u8_field(part)?)?;
                        garage.push(kind);
                    }
                }
                data.set_garage_vehicles(garage);
            }
            KEY_WAYPOINT_ACTIVE => {
                data.set_custom_waypoint_active(parse_bool_field(val)?);
            }
            KEY_WAYPOINT_X => {
                wp[0] = parse_f32_field(val)?;
            }
            KEY_WAYPOINT_Z => {
                wp[1] = parse_f32_field(val)?;
            }
            _ => {}
        }
    }
    let has_v0_core: bool = has_protagonist || has_cash;
    let required_ok: bool = if schema == 0 {
        has_v0_core || has_health
    } else {
        has_slot
            && has_protagonist
            && has_district
            && has_pos_x
            && has_pos_y
            && has_pos_z
            && has_health
            && has_cash
    };
    if !required_ok {
        return Err(SaveLoadError::MalformedPayload);
    }
    if schema == 0 && !has_skills {
        skills = data.get_protagonist().base_skills();
    }
    data.set_skills(skills);
    data.set_player_pos(pos);
    data.set_custom_waypoint_xz(wp);
    data.set_schema_version(SAVE_SCHEMA_VERSION);
    data.sanitize();
    Ok(data)
}

/// Serializes [`GameSettings`] into a deterministic CRC32-protected text wire payload.
///
/// # Arguments
///
/// - `&GameSettings` - Settings snapshot to serialize.
///
/// # Returns
///
/// - `String` - Complete wire text with trailing `crc=<hex>` line.
pub(crate) fn encode_game_settings(settings: &GameSettings) -> String {
    let mut safe: GameSettings = *settings;
    safe.sanitize();
    let mut out: String = String::with_capacity(256);
    push_kv(&mut out, KEY_MAGIC, SAVE_MAGIC_SETTINGS);
    push_kv(&mut out, KEY_SCHEMA, &SAVE_SCHEMA_VERSION.to_string());
    push_kv(
        &mut out,
        KEY_SET_QUALITY,
        &safe.get_quality().to_u8().to_string(),
    );
    push_kv(
        &mut out,
        KEY_SET_TONEMAP,
        &safe.get_tonemap().to_u8().to_string(),
    );
    push_kv(&mut out, KEY_SET_FOV, &safe.get_fov_deg().to_string());
    push_kv(
        &mut out,
        KEY_SET_SENSITIVITY,
        &safe.get_mouse_sensitivity().to_string(),
    );
    push_kv_bool(&mut out, KEY_SET_INVERT_Y, safe.get_invert_y());
    push_kv(
        &mut out,
        KEY_SET_MASTER_VOL,
        &safe.get_master_volume().to_string(),
    );
    push_kv(
        &mut out,
        KEY_SET_SFX_VOL,
        &safe.get_sfx_volume().to_string(),
    );
    push_kv(
        &mut out,
        KEY_SET_RADIO_VOL,
        &safe.get_radio_volume().to_string(),
    );
    push_kv_bool(&mut out, KEY_SET_MUTED, safe.get_muted());
    push_kv_bool(&mut out, KEY_SET_SHOW_FPS, safe.get_show_fps());
    push_kv(
        &mut out,
        KEY_SET_HUD_SCALE,
        &safe.get_hud_scale().to_string(),
    );
    let crc: u32 = compute_crc32(out.as_bytes());
    let crc_hex: String = format!("{crc:08x}");
    push_kv(&mut out, KEY_CRC, &crc_hex);
    out
}

/// Decodes and validates a CRC32-protected [`GameSettings`] wire payload.
///
/// # Arguments
///
/// - `&str` - Raw wire payload text.
///
/// # Returns
///
/// - `Result<GameSettings, SaveLoadError>` - Decoded and clamped settings or error.
pub(crate) fn decode_game_settings(raw: &str) -> Result<GameSettings, SaveLoadError> {
    let pairs: Vec<(&str, &str)> = split_and_verify_crc(raw)?;
    let mut magic_ok: bool = false;
    let mut schema_opt: Option<u32> = None;
    for &(key, val) in pairs.iter() {
        if key == KEY_MAGIC && val == SAVE_MAGIC_SETTINGS {
            magic_ok = true;
        } else if key == KEY_SCHEMA {
            schema_opt = Some(parse_u32_field(val)?);
        }
    }
    if !magic_ok {
        return Err(SaveLoadError::MalformedPayload);
    }
    let schema: u32 = match schema_opt {
        Some(ver) => ver,
        None => return Err(SaveLoadError::MalformedPayload),
    };
    if schema > SAVE_SCHEMA_VERSION {
        return Err(SaveLoadError::UnsupportedSchema(schema));
    }
    let mut settings: GameSettings = GameSettings::default();
    for &(key, val) in pairs.iter() {
        match key {
            KEY_MAGIC | KEY_SCHEMA => {}
            KEY_SET_QUALITY => {
                settings.set_quality(GraphicsQuality::from_u8(parse_u8_field(val)?));
            }
            KEY_SET_TONEMAP => {
                settings.set_tonemap(TonemapMode::from_u8(parse_u8_field(val)?));
            }
            KEY_SET_FOV => {
                settings.set_fov_deg(parse_f32_field(val)?);
            }
            KEY_SET_SENSITIVITY => {
                settings.set_mouse_sensitivity(parse_f32_field(val)?);
            }
            KEY_SET_INVERT_Y => {
                settings.set_invert_y(parse_bool_field(val)?);
            }
            KEY_SET_MASTER_VOL => {
                settings.set_master_volume(parse_f32_field(val)?);
            }
            KEY_SET_SFX_VOL => {
                settings.set_sfx_volume(parse_f32_field(val)?);
            }
            KEY_SET_RADIO_VOL => {
                settings.set_radio_volume(parse_f32_field(val)?);
            }
            KEY_SET_MUTED => {
                settings.set_muted(parse_bool_field(val)?);
            }
            KEY_SET_SHOW_FPS => {
                settings.set_show_fps(parse_bool_field(val)?);
            }
            KEY_SET_HUD_SCALE => {
                settings.set_hud_scale(parse_f32_field(val)?);
            }
            _ => {}
        }
    }
    settings.sanitize();
    Ok(settings)
}

/// Formats the canonical primary storage key for save `slot`.
///
/// # Arguments
///
/// - `u8` - Save slot index.
///
/// # Returns
///
/// - `String` - Primary key name (`slot_<n>.sav`).
pub(crate) fn slot_key_name(slot: u8) -> String {
    format!("slot_{slot}.sav")
}

/// Formats the canonical backup storage key for save `slot`.
///
/// # Arguments
///
/// - `u8` - Save slot index.
///
/// # Returns
///
/// - `String` - Backup key name (`slot_<n>.sav.bak`).
pub(crate) fn slot_backup_key_name(slot: u8) -> String {
    format!("slot_{slot}.sav.bak")
}

/// Returns the current Unix UTC timestamp in seconds on native targets.
///
/// # Returns
///
/// - `u64` - Seconds since `UNIX_EPOCH` (or `0` if clock is unavailable).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn current_unix_timestamp_secs() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(dur) => dur.as_secs(),
        Err(_) => 0,
    }
}

/// Returns a fallback timestamp value on WebAssembly builds without a wall-clock import.
///
/// # Returns
///
/// - `u64` - Monotonic fallback timestamp (`0` when wall clock is omitted).
#[cfg(target_arch = "wasm32")]
pub(crate) fn current_unix_timestamp_secs() -> u64 {
    0
}

/// Sanitizes a logical storage key into a safe single-component filename inside the save directory.
///
/// # Arguments
///
/// - `&str` - Raw logical key.
///
/// # Returns
///
/// - `String` - Safe filename free of path separators or parent directory segments.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sanitize_disk_filename(key: &str) -> String {
    let mut clean: String = String::with_capacity(key.len());
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.' {
            clean.push(ch);
        } else {
            clean.push('_');
        }
    }
    while clean.starts_with('.') {
        let _: char = clean.remove(0);
    }
    while clean.contains("..") {
        clean = clean.replace("..", "_");
    }
    if clean.is_empty() {
        DISK_FALLBACK_KEY.to_string()
    } else {
        clean
    }
}

/// Resolves the platform-standard native save directory under the user's OS data folder.
///
/// # Returns
///
/// - `PathBuf` - Absolute or fallback directory path for Vice Coast save files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn default_native_save_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = var(ENV_HOME)
            && !home.is_empty()
        {
            return PathBuf::from(home)
                .join(MACOS_LIBRARY_DIR)
                .join(MACOS_APP_SUPPORT_DIR)
                .join(SAVE_APP_DIR_NAME);
        }
        PathBuf::from(SAVE_FALLBACK_DIR)
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = var(ENV_APPDATA)
            && !appdata.is_empty()
        {
            return PathBuf::from(appdata).join(SAVE_APP_DIR_NAME);
        }
        PathBuf::from(SAVE_FALLBACK_DIR)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Ok(xdg) = var(ENV_XDG_DATA_HOME)
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join(SAVE_APP_DIR_NAME);
        }
        if let Ok(home) = var(ENV_HOME)
            && !home.is_empty()
        {
            return PathBuf::from(home)
                .join(LINUX_LOCAL_DIR)
                .join(LINUX_SHARE_DIR)
                .join(SAVE_APP_DIR_NAME);
        }
        PathBuf::from(SAVE_FALLBACK_DIR)
    }
}
