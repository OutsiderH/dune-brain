pub(crate) mod contents;
pub(crate) mod engine;
pub(crate) mod scoring;
pub(crate) mod state;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum Phase {
    RoundStart,
    PlayerTurns,
    Combat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum PlayerSeat {
    Player1,
    Player2,
    Player3,
    Player4,
    SixPlayersMuadDib,
    SixPlayersShaddam,
}

impl PlayerSeat {
    pub(crate) const BY_INDEX: [Self; 6] = [
        Self::Player1,
        Self::Player2,
        Self::Player3,
        Self::Player4,
        Self::SixPlayersMuadDib,
        Self::SixPlayersShaddam,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Faction {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AgentIcon {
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
pub(crate) enum PersonalZone {
    Deck,
    Hand,
    InPlay,
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CombatUnitZone {
    Conflict,
    Garrison,
    Supply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AgentKind {
    Regular,
    CommanderLhs,
    CommanderRhs,
    CommanderBoth,
}

impl AgentIcon {
    pub(crate) const fn infiltration_icon(self) -> Self {
        match self {
            Self::Emperor => Self::EmperorInfiltration,
            Self::SpacingGuild => Self::SpacingGuildInfiltration,
            Self::BeneGesserit => Self::BeneGesseritInfiltration,
            Self::Fremen => Self::FremenInfiltration,
            Self::Landsraad => Self::LandsraadInfiltration,
            Self::City => Self::CityInfiltration,
            Self::SpiceTrade => Self::SpiceTradeInfiltration,
            infiltration => infiltration,
        }
    }

    pub(crate) const fn base_icon(self) -> Self {
        match self {
            Self::EmperorInfiltration => Self::Emperor,
            Self::SpacingGuildInfiltration => Self::SpacingGuild,
            Self::BeneGesseritInfiltration => Self::BeneGesserit,
            Self::FremenInfiltration => Self::Fremen,
            Self::LandsraadInfiltration => Self::Landsraad,
            Self::CityInfiltration => Self::City,
            Self::SpiceTradeInfiltration => Self::SpiceTrade,
            base => base,
        }
    }
}
