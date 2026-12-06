use crate::game::{
    Faction,
    contents::card_like::{AgentIcon, Source},
    effect::{Effect, SimpleEffect},
    engine::Condition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InfluenceRequirement {
    pub faction: Faction,
    pub amount: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryCostsOverride {
    pub condition: Condition,
    pub costs: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryOption {
    pub costs: &'static [Effect],
    pub costs_override: &'static [EntryCostsOverride],
    pub rewards: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationMetadata {
    pub source: Source,
    pub display_name: &'static str,
    pub agent_icon: AgentIcon,
    pub required_influence: Option<InfluenceRequirement>,
    pub entry_options: &'static [EntryOption],
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
