/// Behavioral archetype of a pedestrian entity in Vice Coast.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PedRole {
    /// Civilian pedestrian strolling along sidewalks and fleeing danger.
    Civilian,
    /// Armed Vice PD officer pursuing the player under a Wanted level.
    Officer,
    /// High-value mission bounty target who fights back when approached.
    BountyTarget,
    /// Tactical armored Vice PD SWAT officer deployed at 4 to 5 Wanted stars.
    Swat,
    /// Armed Syndicate hostile deployed during Rampage combat missions.
    Raider,
}
