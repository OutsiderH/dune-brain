use crate::game::{
    Faction,
    contents::card_like::{AgentIcon, Source},
    effect::{ComplexEffect, Effect, SimpleEffect},
    engine::Condition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InfluenceRequirement {
    pub faction: Faction,
    pub amount: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryOption {
    pub costs: Option<&'static [Effect<'static>]>,
    pub rewards: &'static [Effect<'static>],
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
