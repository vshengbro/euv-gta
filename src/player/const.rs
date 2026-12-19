use super::*;

/// Hospital medical bill deducted when the player is Wasted.
pub const WASTED_HOSPITAL_FEE: i32 = 500;

/// Police bail fine deducted when the player is Busted.
pub const BUSTED_BAIL_FEE: i32 = 750;

/// Maximum player stamina energy pool.
pub const MAX_STAMINA: f32 = 100.0;

/// Maximum protagonist special ability meter.
pub const MAX_SPECIAL_METER: f32 = 100.0;

/// Duration in seconds before an active behavioral combo chain resets.
pub const COMBO_WINDOW_SECONDS: f32 = 6.5;

/// Minimum street reputation score (Infamous Kingpin).
pub const MIN_REPUTATION: i32 = -100;

/// Maximum street reputation score (Vice Coast Legend).
pub const MAX_REPUTATION: i32 = 100;

/// Protagonist display name: Michael.
pub const PROTAGONIST_MICHAEL_NAME: &str = "Michael De Santa";

/// Protagonist display name: Franklin.
pub const PROTAGONIST_FRANKLIN_NAME: &str = "Franklin Clinton";

/// Protagonist display name: Trevor.
pub const PROTAGONIST_TREVOR_NAME: &str = "Trevor Philips";

/// Special ability name for Michael.
pub const ABILITY_MICHAEL_NAME: &str = "Bullet-Time Precision";

/// Special ability name for Franklin.
pub const ABILITY_FRANKLIN_NAME: &str = "Driving Focus";

/// Special ability name for Trevor.
pub const ABILITY_TREVOR_NAME: &str = "Red Mist Rampage";

/// Social identity label for extreme negative street reputation.
pub const REP_TIER_KINGPIN: &str = "Infamous Kingpin";

/// Social identity label for negative street reputation.
pub const REP_TIER_OUTLAW: &str = "Street Outlaw";

/// Social identity label for neutral street reputation.
pub const REP_TIER_OUTSIDER: &str = "Vice Outsider";

/// Social identity label for positive street reputation.
pub const REP_TIER_PROTECTOR: &str = "Local Protector";

/// Social identity label for maximum positive street reputation.
pub const REP_TIER_LEGEND: &str = "Vice Coast Legend";

/// Ordered array of all playable GTA5 protagonists.
pub const ALL_PROTAGONISTS: [Protagonist; 3] = [
    Protagonist::Michael,
    Protagonist::Franklin,
    Protagonist::Trevor,
];
