// ! this file is AI-generated

use crate::game::{
    contents::card_like::AgentIcon,
    effect::{Effect, SimpleEffect},
};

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
    ConspiratorHasSwordmaster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EntryCostOverride {
    condition: EntryCostCondition,
    costs: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationMetadata {
    pub id: u16,
    pub source: &'static str,
    pub display_name: &'static str,
    pub agent_icon: AgentIcon,
    pub required_influence: Option<InfluenceRequirement>,
    default_entry_costs: &'static [Effect],
    entry_cost_overrides: &'static [EntryCostOverride],
}

impl LocationMetadata {
    pub fn entry_costs(&self, mut condition_matches: impl FnMut(EntryCostCondition) -> bool) -> &'static [Effect] {
        self.entry_cost_overrides
            .iter()
            .find(|rule| condition_matches(rule.condition))
            .map_or(self.default_entry_costs, |rule| rule.costs)
    }
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
