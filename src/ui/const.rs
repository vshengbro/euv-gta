use super::*;

/// Minimap circular radar diameter in logical pixels.
pub const MINIMAP_SIZE: f32 = 176.0;

/// World radius shown on the bottom-left radar minimap in meters.
pub const MINIMAP_WORLD_RADIUS: f32 = 250.0;

/// Main lobby primary game title.
pub const LOBBY_TITLE: &str = "EuvGTA: MANHATTAN";

/// Main lobby subtitle banner.
pub const LOBBY_SUBTITLE: &str = "3072m MANHATTAN SANDBOX  |  10 DISTRICTS  |  REAL-TIME PBR";

/// Main lobby continue saved game button label.
pub const LOBBY_BTN_CONTINUE: &str = "CONTINUE SAVED GAME  [ENTER]";

/// Main lobby play button label.
pub const LOBBY_BTN_PLAY: &str = "NEW FREE ROAM  [N / CLICK]";

/// Main lobby character selector hint.
pub const LOBBY_HINT_CHAR: &str = "PROTAGONIST  [C / CLICK TO SWITCH]";

/// Main lobby district selector hint.
pub const LOBBY_HINT_DISTRICT: &str = "START DISTRICT  [B / CLICK TO CYCLE]";

/// Main lobby weather selector hint.
pub const LOBBY_HINT_WEATHER: &str = "WEATHER PRESET  [T / CLICK TO CYCLE]";

/// Main lobby secondary button for save slots.
pub const LOBBY_BTN_SLOTS: &str = "SAVE SLOTS [L]";

/// Main lobby secondary button for settings.
pub const LOBBY_BTN_SETTINGS: &str = "SETTINGS [O]";

/// Main lobby secondary button for controls.
pub const LOBBY_BTN_CONTROLS: &str = "CONTROLS [H]";

/// Main lobby footer controls summary.
pub const LOBBY_FOOTER: &str = "WASD: Move/Drive  |  F: Vehicle  |  Q: Weapon Wheel  |  HOME / ~: Trainer  |  P: Photo Mode  |  ESC: Pause";

/// Pause menu title banner.
pub const PAUSE_TITLE: &str = "PAUSED  —  MANHATTAN";

/// Pause menu resume button label.
pub const PAUSE_BTN_RESUME: &str = "RESUME GAME  [ESC]";

/// Pause menu save/load slots button label.
pub const PAUSE_BTN_SAVES: &str = "SAVE / LOAD SLOTS  [L]";

/// Pause menu cheat trainer button label.
pub const PAUSE_BTN_TRAINER: &str = "MANHATTAN TRAINER  [HOME / ~]";

/// Pause menu photo mode button label.
pub const PAUSE_BTN_PHOTO: &str = "PHOTO MODE  [P]";

/// Pause menu settings button label.
pub const PAUSE_BTN_SETTINGS: &str = "SETTINGS  [O]";

/// Pause menu achievements button label.
pub const PAUSE_BTN_ACHIEVEMENTS: &str = "ACHIEVEMENTS  [J]";

/// Pause menu return to lobby label.
pub const PAUSE_BTN_LOBBY: &str = "RETURN TO TITLE SCREEN  [Q]";

/// Wasted overlay headline.
pub const OVERLAY_WASTED: &str = "WASTED";

/// Wasted overlay penalty subtitle.
pub const OVERLAY_WASTED_SUB: &str = "Bellevue Medical Center Bill: -$500";

/// Busted overlay headline.
pub const OVERLAY_BUSTED: &str = "BUSTED";

/// Busted overlay penalty subtitle.
pub const OVERLAY_BUSTED_SUB: &str = "Midtown Precinct Bail Fine: -$750  |  Wanted Cleared";

/// Arrest warning prompt while police are closing in.
pub const HUD_ARREST_WARNING: &str = "POLICE ARRESTING! ACCELERATE OR RUN!";

/// Title banner displayed in the controls modal.
pub const HUD_TITLE_HELP: &str = "EuvGTA: MANHATTAN  —  CONTROLS & CHEATS";

/// Help modal line 1: movement and driving.
pub const HELP_LINE_MOVE: &str =
    "WASD / Arrows: Walk & Drive | SHIFT: Sprint / Nitro | SPACE: Jump / Handbrake / Heli Up";

/// Help modal line 2: vehicles and combat.
pub const HELP_LINE_ACTION: &str =
    "F: Enter/Hijack Vehicle | Q: Weapon Wheel | LMB: Fire | 1-0,-,=: 12 Weapons | R: Reload";

/// Help modal line 3: character abilities and world.
pub const HELP_LINE_COMBAT: &str = "X: Special Ability | C: Switch Hero | M: 10 Missions | E: Service / Talk NPC | U: GPS Waypoint";

/// Help modal line 4: trainer, photo mode, and camera.
pub const HELP_LINE_WORLD: &str =
    "HOME / ~: Built-In Trainer | P: Photo Mode | V: Camera (4 Modes) | G: Radio | TAB: Telemetry";

/// Help modal line 5: classic cheat codes and console commands.
pub const HELP_LINE_CMDS: &str = "Classic Cheats (type live): HESOYAM, BAGUVIX, AEZAKMI, FULLCLIP, LAMBO, HELI, BIKE, TRUCK, ROCKETMAN, MOONMAN";

/// Help modal line 6: slash commands.
pub const HELP_LINE_SLASH: &str = "Slash Console (/): /car <type>  /wanted 0-5  /time night|noon  /tp beach|airport|harbor|island  /save  /god";

/// Prompt shown when pointer is unlocked during play.
pub const HUD_CLICK_TO_LOCK: &str =
    "Click viewport for mouse look  |  HOME / ~: Trainer  |  Q: Weapon Wheel  |  ESC: Pause";

/// Slash command console prompt hint.
pub const HUD_CONSOLE_HINT: &str = "ENTER to execute  |  ESC to cancel";

/// Speedometer unit suffix.
pub const HUD_UNIT_KMH: &str = "KM/H";

/// Drift indicator badge.
pub const HUD_BADGE_DRIFT: &str = "DRIFT";

/// Engine fire warning badge.
pub const HUD_BADGE_FIRE: &str = "ENGINE FIRE!";

/// Nitrous bar label.
pub const HUD_LABEL_NITRO: &str = "NITRO";

/// Armor bar label.
pub const HUD_LABEL_ARMOR: &str = "ARMOR";

/// Health bar label.
pub const HUD_LABEL_HP: &str = "HP";

/// Stamina bar label.
pub const HUD_LABEL_STAMINA: &str = "STM";

/// Special ability bar label.
pub const HUD_LABEL_SPECIAL: &str = "SPEC [X]";

/// Mobile touch pause icon label.
pub const TOUCH_LABEL_PAUSE: &str = "||";

/// Mobile touch handbrake label.
pub const TOUCH_LABEL_BRAKE: &str = "BRK";

/// Mobile touch fire button label.
pub const TOUCH_LABEL_FIRE: &str = "FIRE";

/// Mobile touch enter/exit vehicle button label.
pub const TOUCH_LABEL_CAR: &str = "CAR";

/// Mobile touch jump button label.
pub const TOUCH_LABEL_JUMP: &str = "JMP";

/// Total number of interactive rows in the Settings overlay.
pub const SETTINGS_ROW_COUNT: usize = 10;

pub(crate) const SETTINGS_TITLE: &str = "SETTINGS  —  GRAPHICS, AUDIO & CONTROLS";
pub(crate) const SETTINGS_FOOTER: &str =
    "UP/DOWN: Select  |  LEFT/RIGHT/ENTER/CLICK: Adjust  |  ESC: Save & Close";
pub(crate) const SAVES_TITLE: &str = "SAVE / LOAD GAME SLOTS";
pub(crate) const SAVES_FOOTER: &str =
    "UP/DOWN: Select Slot  |  ENTER: Load  |  S: Save Here  |  DEL: Delete  |  ESC: Back";
pub(crate) const SAVES_SLOT_AUTO: &str = "SLOT 0  [AUTOSAVE]";
pub(crate) const SAVES_SLOT_EMPTY: &str = "Empty Save Slot";
pub(crate) const ACH_MODAL_TITLE: &str = "ACHIEVEMENTS  —  MANHATTAN";
pub(crate) const ACH_MODAL_FOOTER: &str = "ESC / CLICK OUTSIDE: Close Achievements";
pub(crate) const ACH_STATUS_UNLOCKED: &str = "UNLOCKED";
pub(crate) const ACH_STATUS_LOCKED: &str = "LOCKED";
pub(crate) const TRAINER_TITLE: &str = "MANHATTAN TRAINER";
pub(crate) const TRAINER_FOOTER: &str =
    "LEFT/RIGHT: Tab  |  UP/DOWN: Row  |  ENTER/CLICK: Execute  |  HOME / ~ or ESC: Close";
pub(crate) const TRAINER_CODE_HINT: &str =
    "Live Codes: HESOYAM  BAGUVIX  AEZAKMI  FULLCLIP  ROCKETMAN  MOONMAN  LAMBO  BIKE  TRUCK";
pub(crate) const TRAINER_BADGE_ON: &str = "[ON]";
pub(crate) const TRAINER_BADGE_OFF: &str = "[OFF]";
pub(crate) const TRAINER_BADGE_RUN: &str = "[RUN]";
pub(crate) const MINIMAP_COMPASS_N: &str = "N";
pub(crate) const WHEEL_TITLE: &str = "WEAPON WHEEL  [Q / CLICK / 1-0]";
pub(crate) const WHEEL_SUBTITLE: &str = "BULLET TIME ACTIVE  —  SELECT ARSENAL SLOT";
pub(crate) const PHOTO_TITLE: &str = "PHOTO MODE STUDIO";
pub(crate) const PHOTO_CONTROLS: &str = "WASD/SPACE/C: Fly  |  Arrows: Aim  |  Z/X: Roll  |  -/=: FOV  |  F: Filter  |  T: Time  |  H: Hide HUD  |  ESC: Exit";
pub(crate) const SETTING_ROW_QUALITY: &str = "Graphics Quality";
pub(crate) const SETTING_ROW_TONEMAP: &str = "HDR Tonemapper";
pub(crate) const SETTING_ROW_FOV: &str = "Field of View";
pub(crate) const SETTING_ROW_SENS: &str = "Mouse Sensitivity";
pub(crate) const SETTING_ROW_INVERT: &str = "Invert Y Look";
pub(crate) const SETTING_ROW_MASTER: &str = "Master Volume";
pub(crate) const SETTING_ROW_SFX: &str = "SFX Volume";
pub(crate) const SETTING_ROW_RADIO: &str = "Radio Volume";
pub(crate) const SETTING_ROW_MUTE: &str = "Mute Audio";
pub(crate) const SETTING_ROW_FPS: &str = "Show FPS Counter";
pub(crate) const VALUE_ON: &str = "ON";
pub(crate) const VALUE_OFF: &str = "OFF";
pub(crate) const RADIO_LABEL_PREFIX: &str = "FM:";
pub(crate) const LOBBY_BTN_CONTINUE_MOBILE: &str = "CONTINUE SAVED GAME";
pub(crate) const LOBBY_BTN_PLAY_MOBILE: &str = "NEW FREE ROAM";
pub(crate) const LOBBY_HINT_CHAR_MOBILE: &str = "PROTAGONIST  (TAP TO SWITCH)";
pub(crate) const LOBBY_HINT_DISTRICT_MOBILE: &str = "START DISTRICT  (TAP TO CYCLE)";
pub(crate) const LOBBY_HINT_WEATHER_MOBILE: &str = "WEATHER PRESET  (TAP TO CYCLE)";
pub(crate) const LOBBY_BTN_SLOTS_MOBILE: &str = "SAVES";
pub(crate) const LOBBY_BTN_SETTINGS_MOBILE: &str = "SETTINGS";
pub(crate) const LOBBY_BTN_CONTROLS_MOBILE: &str = "CONTROLS";
pub(crate) const LOBBY_FOOTER_MOBILE: &str =
    "Left Pad: Move  |  Right Drag: Look  |  Action Buttons: Fire / Car / Jump";
pub(crate) const HUD_LABEL_SPECIAL_MOBILE: &str = "SPEC";
pub(crate) const TOUCH_LABEL_MOVE: &str = "MOVE";
pub(crate) const UI_INK_WHITE: Color = Color::rgba(255, 255, 255, 255);
pub(crate) const UI_INK_IVORY: Color = Color::rgba(245, 243, 238, 255);
pub(crate) const UI_INK_MUTED: Color = Color::rgba(255, 255, 255, 184);
pub(crate) const UI_INK_SUBTLE: Color = Color::rgba(255, 255, 255, 128);
pub(crate) const UI_INK_DARK: Color = Color::rgba(20, 24, 27, 255);
pub(crate) const UI_ACCENT_AMBER: Color = Color::rgba(255, 210, 122, 255);
pub(crate) const UI_ACCENT_AMBER_DIM: Color = Color::rgba(255, 210, 122, 168);
pub(crate) const UI_ALERT_CRIMSON: Color = Color::rgba(217, 72, 59, 255);
pub(crate) const UI_ALERT_CRIMSON_BG: Color = Color::rgba(136, 40, 36, 216);
pub(crate) const UI_VITAL_HEALTH: Color = Color::rgba(116, 198, 142, 255);
pub(crate) const UI_VITAL_ARMOR: Color = Color::rgba(128, 174, 212, 255);
pub(crate) const UI_VITAL_TRACK: Color = Color::rgba(20, 24, 27, 196);
pub(crate) const UI_SURFACE_PILL: Color = Color::rgba(20, 24, 27, 214);
pub(crate) const UI_SURFACE_HUD: Color = Color::rgba(14, 18, 21, 148);
pub(crate) const UI_SURFACE_SPEEDO: Color = Color::rgba(14, 18, 21, 136);
pub(crate) const UI_SURFACE_RADAR: Color = Color::rgba(28, 34, 38, 222);
pub(crate) const UI_SURFACE_MENU: Color = Color::rgba(12, 15, 17, 236);
pub(crate) const UI_SURFACE_BACKDROP: Color = Color::rgba(10, 13, 16, 164);
pub(crate) const UI_SURFACE_ROW: Color = Color::rgba(255, 255, 255, 16);
pub(crate) const UI_SURFACE_ROW_ACTIVE: Color = Color::rgba(255, 210, 122, 34);
pub(crate) const UI_SURFACE_BTN_SUBTLE: Color = Color::rgba(32, 38, 43, 218);
pub(crate) const UI_SURFACE_TOUCH: Color = Color::rgba(20, 24, 27, 108);
pub(crate) const UI_HAIRLINE: Color = Color::rgba(255, 255, 255, 44);
pub(crate) const UI_HAIRLINE_STRONG: Color = Color::rgba(255, 255, 255, 112);
pub(crate) const UI_SHADOW_TEXT: Color = Color::rgba(8, 10, 12, 185);
pub(crate) const UI_STAR_INACTIVE: Color = Color::rgba(255, 255, 255, 48);
pub(crate) const UI_RADAR_SHADOW: Color = Color::rgba(8, 10, 12, 92);
pub(crate) const UI_TOUCH_KNOB_IDLE: Color = Color::rgba(255, 255, 255, 78);
pub(crate) const RADAR_RIVER: Color = Color::rgba(62, 85, 107, 226);
pub(crate) const RADAR_ESPLANADE: Color = Color::rgba(110, 106, 101, 204);
pub(crate) const RADAR_ROAD: Color = Color::rgba(100, 109, 116, 214);
pub(crate) const RADAR_VEHICLE: Color = Color::rgba(220, 225, 230, 184);
pub(crate) const RADAR_POLICE_BLUE: Color = Color::rgba(92, 146, 210, 255);
pub(crate) const FALLBACK_SKY_ZENITH_RGB: [f32; 3] = [0.125, 0.276, 0.488];
pub(crate) const FALLBACK_SKY_MID_RGB: [f32; 3] = [0.227, 0.364, 0.517];
pub(crate) const FALLBACK_SKY_HORIZON_RGB: [f32; 3] = [0.334, 0.384, 0.405];
pub(crate) const FALLBACK_RIVER_FAR_RGB: [f32; 3] = [0.105, 0.172, 0.248];
pub(crate) const FALLBACK_RIVER_NEAR_RGB: [f32; 3] = [0.058, 0.095, 0.135];
pub(crate) const FALLBACK_DISTANT_TOWER: Color = Color::rgba(126, 140, 152, 192);
pub(crate) const FALLBACK_LIMESTONE_LIT: Color = Color::rgba(176, 166, 146, 250);
pub(crate) const FALLBACK_LIMESTONE_SHADE: Color = Color::rgba(124, 117, 104, 248);
pub(crate) const FALLBACK_GLASS_LIT: Color = Color::rgba(102, 122, 141, 250);
pub(crate) const FALLBACK_GLASS_SHADE: Color = Color::rgba(70, 82, 94, 248);
pub(crate) const FALLBACK_BROWNSTONE: Color = Color::rgba(129, 98, 78, 248);
pub(crate) const FALLBACK_CAST_IRON: Color = Color::rgba(198, 193, 182, 248);
pub(crate) const FALLBACK_MULLION: Color = Color::rgba(164, 178, 190, 112);
pub(crate) const FALLBACK_WINDOW_DAY: Color = Color::rgba(62, 76, 88, 176);
pub(crate) const FALLBACK_WINDOW_TUNGSTEN: Color = Color::rgba(232, 190, 120, 212);
pub(crate) const FALLBACK_SIDEWALK: Color = Color::rgba(146, 144, 139, 255);
pub(crate) const FALLBACK_CURB_SHADOW: Color = Color::rgba(66, 71, 81, 156);
pub(crate) const FALLBACK_ASPHALT: Color = Color::rgba(112, 111, 107, 255);
pub(crate) const FALLBACK_CROSSWALK: Color = Color::rgba(212, 210, 204, 224);
pub(crate) const FALLBACK_LANE_YELLOW: Color = Color::rgba(199, 162, 74, 206);
pub(crate) const FALLBACK_TREE_BARK: Color = Color::rgba(82, 75, 69, 246);
pub(crate) const FALLBACK_TREE_CROWN_DARK: Color = Color::rgba(74, 86, 54, 244);
pub(crate) const FALLBACK_TREE_CROWN_LIT: Color = Color::rgba(96, 104, 62, 244);
