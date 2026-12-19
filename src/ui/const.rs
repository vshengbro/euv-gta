/// Minimap square size in logical pixels.
pub const MINIMAP_SIZE: f32 = 172.0;

/// World radius shown on the bottom-left radar minimap in meters.
pub const MINIMAP_WORLD_RADIUS: f32 = 240.0;

/// Main lobby primary game title.
pub const LOBBY_TITLE: &str = "EuvGTA: VICE COAST";

/// Main lobby subtitle banner.
pub const LOBBY_SUBTITLE: &str = "3072m OPEN-WORLD METROPOLIS  |  10 DISTRICTS  |  METAL PBR";

/// Main lobby play button label.
pub const LOBBY_BTN_PLAY: &str = "PLAY FREE ROAM  [ENTER / CLICK]";

/// Main lobby character selector hint.
pub const LOBBY_HINT_CHAR: &str = "PROTAGONIST  [C / CLICK TO SWITCH]";

/// Main lobby district selector hint.
pub const LOBBY_HINT_DISTRICT: &str = "START DISTRICT  [B / CLICK TO CYCLE]";

/// Main lobby weather selector hint.
pub const LOBBY_HINT_WEATHER: &str = "WEATHER PRESET  [T / CLICK TO CYCLE]";

/// Main lobby footer controls summary.
pub const LOBBY_FOOTER: &str = "WASD/ARROWS: Drive & Walk  |  F: Enter Car  |  X: Special Ability  |  SPACE: Handbrake  |  SHIFT: Nitro";

/// Pause menu title banner.
pub const PAUSE_TITLE: &str = "GAME PAUSED  -  VICE COAST";

/// Pause menu resume button label.
pub const PAUSE_BTN_RESUME: &str = "RESUME GAME  [ESC / CLICK]";

/// Pause menu switch character label.
pub const PAUSE_BTN_CHAR: &str = "SWITCH PROTAGONIST  [C / CLICK]";

/// Pause menu weather toggle label.
pub const PAUSE_BTN_WEATHER: &str = "CYCLE WEATHER  [T / CLICK]";

/// Pause menu fast travel label.
pub const PAUSE_BTN_TRAVEL: &str = "FAST TRAVEL NEXT DISTRICT  [B / CLICK]";

/// Pause menu return to lobby label.
pub const PAUSE_BTN_LOBBY: &str = "RETURN TO MAIN LOBBY  [Q / CLICK]";

/// Wasted overlay headline.
pub const OVERLAY_WASTED: &str = "WASTED";

/// Wasted overlay penalty subtitle.
pub const OVERLAY_WASTED_SUB: &str = "Oceanview Medical Center Bill: -$500";

/// Busted overlay headline.
pub const OVERLAY_BUSTED: &str = "BUSTED";

/// Busted overlay penalty subtitle.
pub const OVERLAY_BUSTED_SUB: &str = "Vice PD Bail Fine: -$750  |  Wanted Cleared";

/// Arrest warning prompt while police are closing in.
pub const HUD_ARREST_WARNING: &str = "POLICE ARRESTING! ACCELERATE OR RUN!";

/// Title banner displayed in the help modal.
pub const HUD_TITLE_HELP: &str = "EuvGTA: VICE COAST - CONTROLS";

/// Help modal line 1: movement and driving.
pub const HELP_LINE_MOVE: &str =
    "W/S or UP/DOWN: Throttle & Brake/Reverse  |  A/D or LEFT/RIGHT: Steer";

/// Help modal line 2: vehicles and combat.
pub const HELP_LINE_ACTION: &str =
    "F: Enter/Hijack Vehicle  |  SPACE: Handbrake Drift / Jump / Heli Up  |  SHIFT: Nitro / Sprint";

/// Help modal line 3: weapons and character abilities.
pub const HELP_LINE_COMBAT: &str = "LMB: Fire  |  1-9,0,-,= or [/]: 12 Weapons (INF Ammo)  |  R: Reload  |  X: Special  |  C: Switch";

/// Help modal line 4: world and HUD shortcuts.
pub const HELP_LINE_WORLD: &str = "M: 9 Missions  |  V: Camera  |  T: Weather  |  G: Radio  |  E: Service / Talk NPC  |  ESC: Pause";

/// Help modal line 5: console commands.
pub const HELP_LINE_CMDS: &str =
    "Commands (/): /car lambo|heli|boat  /wanted 0-5  /weather rain|storm  /tp airport|military";

/// Prompt shown when pointer is unlocked during play.
pub const HUD_CLICK_TO_LOCK: &str =
    "Click viewport for mouse look  |  H: Controls  |  ESC: Pause Menu";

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
