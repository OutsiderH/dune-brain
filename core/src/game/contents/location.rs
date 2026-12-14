use crate::game::{
    AgentIcon, Faction,
    contents::Source,
    engine::{
        condition::Condition,
        effect::{ComplexEffect, Effect, SelectionalEffect},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct InfluenceRequirement {
    pub(crate) faction: Faction,
    pub(crate) amount: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct EntryOption {
    pub(crate) costs: Option<Box<[Effect]>>,
    pub(crate) rewards: Box<[Effect]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LocationMetadata {
    pub(crate) source: Source,
    pub(crate) display_name: &'static str,
    pub(crate) agent_icon: AgentIcon,
    pub(crate) combat_icon: bool,
    pub(crate) maker: bool,
    pub(crate) required_influence: Option<InfluenceRequirement>,
    pub(crate) limit_once_per_game: bool,
    pub(crate) entry_options: Box<[EntryOption]>,
}

include!(concat!(env!("OUT_DIR"), "/location.rs"));
