use crate::analysis::position::Position;
use crate::game::{
    Faction,
    contents::card_like::{AgentIcon, Source},
    effect::{Effect, SimpleEffect},
    engine::Condition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfluenceRequirement {
    pub faction: Faction,
    pub amount: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryCostsOverride {
    condition: Condition,
    costs: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryOption {
    costs: &'static [Effect],
    costs_override: &'static [EntryCostsOverride],
    pub rewards: &'static [Effect],
}

impl EntryOption {
    pub fn entry_costs(&self, position: &Position) -> &'static [Effect] {
        for cost_override in self.costs_override {
            if cost_override.condition.matches(position) {
                return cost_override.costs;
            }
        }
        self.costs
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocationMetadata {
    pub source: Source,
    pub display_name: &'static str,
    pub agent_icon: AgentIcon,
    pub required_influence: Option<InfluenceRequirement>,
    pub entry_options: &'static [EntryOption],
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
