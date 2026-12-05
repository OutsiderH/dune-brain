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

include!(concat!(env!("OUT_DIR"), "/card_like.rs"));
