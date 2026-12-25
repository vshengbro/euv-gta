/// Maximum Vice PD Wanted star rating.
pub const MAX_WANTED_STARS: u8 = 5;

/// Seconds of evading police line-of-sight before losing one Wanted star.
pub const WANTED_EVADE_SECONDS: f32 = 22.0;

/// Cash reward dropped by a neutralized hostile or civilian NPC.
pub const NPC_CASH_DROP: u32 = 250;

/// Maximum number of active pedestrians in Vice Coast.
pub const INITIAL_PED_COUNT: usize = 120;

/// Maximum distance in meters to interact with a nearby citizen or officer.
pub const NPC_INTERACT_RADIUS: f32 = 3.8;

/// Cash stolen when intimidating a civilian while holding a firearm.
pub const NPC_ROB_CASH: u32 = 420;

/// Cash tip or street hustle bonus from talking to a friendly local.
pub const NPC_TIP_CASH: u32 = 150;

/// HUD prompt when near an unarmed civilian while unarmed.
pub const PROMPT_NPC_TALK: &str = "Press [E] to Talk / Street Interaction";

/// HUD prompt when near a civilian while holding a firearm.
pub const PROMPT_NPC_ROB: &str = "Press [E] to Intimidate / Mug Citizen";

/// HUD prompt when near a Vice PD patrol officer.
pub const PROMPT_NPC_OFFICER: &str = "Press [E] to Greet Vice PD Officer";

pub(crate) const PED_WALK_SPEED: f32 = 2.1;
pub(crate) const PED_FLEE_SPEED: f32 = 5.4;
pub(crate) const PED_OFFICER_SPEED: f32 = 4.6;
pub(crate) const PED_SWAT_SPEED: f32 = 5.1;
pub(crate) const PED_RAIDER_SPEED: f32 = 4.9;
pub(crate) const POLICE_SPAWN_INTERVAL: f32 = 8.5;
pub(crate) const ROADBLOCK_INTERVAL: f32 = 18.0;
pub(crate) const ROADBLOCK_HEAVY_INTERVAL: f32 = 12.0;
pub(crate) const SWAT_HEALTH: f32 = 180.0;
pub(crate) const RAIDER_HEALTH: f32 = 120.0;
pub(crate) const MAX_ACTIVE_PEDS: usize = 180;
pub(crate) const NPC_REANCHOR_DIST: f32 = 240.0;
pub(crate) const NPC_DIALOG_TIP: &str =
    "Local Citizen: \"Saw a high-roller stash near Neon Strip—take this tip!\" (+$150)";
pub(crate) const NPC_DIALOG_SNACK: &str =
    "Street Vendor: \"Fresh Vice Cuban espresso on the house!\" (+25 HP)";
pub(crate) const NPC_DIALOG_GREET: &str =
    "Citizen: \"Crazy traffic downtown today—watch out for those supercars!\"";
pub(crate) const NPC_DIALOG_ROB: &str =
    "Citizen dropped their wallet and fled in terror! (+$420, Wanted +1)";
pub(crate) const NPC_DIALOG_OFFICER: &str =
    "Vice PD Officer: \"Stay out of trouble, citizen. Keep it legal on the strip.\"";
