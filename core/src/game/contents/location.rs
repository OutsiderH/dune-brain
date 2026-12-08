use crate::game::{
    AgentIcon, Faction,
    contents::Source,
    engine::{
        condition::Condition,
        effect::{ComplexEffect, Effect, SimpleEffect},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfluenceRequirement {
    pub faction: Faction,
    pub amount: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryOption {
    pub costs: Option<&'static [Effect]>,
    pub rewards: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocationMetadata {
    pub source: Source,
    pub display_name: &'static str,
    pub agent_icon: AgentIcon,
    pub maker: bool,
    pub required_influence: Option<InfluenceRequirement>,
    pub entry_options: &'static [EntryOption],
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
