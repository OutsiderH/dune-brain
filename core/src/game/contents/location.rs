// ! this file is AI-generated

use crate::game::{contents::card_like::AgentIcon, effect::Effect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfluenceFaction {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
    GreatHouses,
    FringeWorlds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfluenceRequirement {
    pub faction: InfluenceFaction,
    pub amount: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryCostCondition {
    AnyPlayerHasSwordmaster,
    NoPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
    NoConspiratorHasSwordmaster,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryCost {
    pub effect: Option<Effect>,
    pub condition: Option<EntryCostCondition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationMetadata {
    pub id: u16,
    pub source: &'static str,
    pub display_name: &'static str,
    pub agent_icon: AgentIcon,
    pub required_influence: Option<InfluenceRequirement>,
    pub entry_costs: &'static [EntryCost],
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
