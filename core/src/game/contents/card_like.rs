#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntrigueKind {
    Plot,
    Combat,
    CombatWin,
    Endgame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentIcon {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
    Landsraad,
    City,
    SpiceTrade,
    EmperorInfiltration,
    SpacingGuildInfiltration,
    BeneGesseritInfiltration,
    FremenInfiltration,
    LandsraadInfiltration,
    CityInfiltration,
    SpiceTradeInfiltration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcquireCost {
    Persuasion(u8),
    Specimens(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImperiumMetadata {
    pub source: Source,
    pub agent_icons: &'static [AgentIcon],
    pub acquire_cost: Option<AcquireCost>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntrigueMetadata {
    pub source: Source,
    pub kind: &'static [IntrigueKind],
}

include!(concat!(env!("OUT_DIR"), "/card_like.rs"));
