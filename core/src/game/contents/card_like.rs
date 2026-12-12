use super::Source;
use crate::game::{
    AgentIcon, CombatUnitZone, Faction, PersonalZone,
    engine::{
        condition::Condition,
        effect::{ComplexEffect, Effect, SelectionalEffect},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntrigueKind {
    Plot,
    Combat,
    CombatWin,
    Endgame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcquireCost {
    Persuasion(u8),
    Specimens(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImperiumMetadata {
    pub source: Source,
    pub factions: &'static [Faction],
    pub agent_icons: &'static [AgentIcon],
    pub placement_rules: &'static [Placement],
    pub acquire_cost: Option<AcquireCost>,
    pub acquire_effects: &'static [Effect],
    pub agent_effects: &'static [Effect],
    pub reveal_effects: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntrigueMetadata {
    pub source: Source,
    pub kind: &'static [IntrigueKind],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaderMetadata {
    pub source: Source,
    pub signet_ring: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Placement {
    pub condition: Option<Condition>,
    pub modifier: PlacementRule,
}

// TODO feat(p5): uniform as `Effect`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlacementRule {
    Pre(PrePlacementRule),
    Post(PostPlacementRule),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrePlacementRule {
    AddAgentIcons(&'static [AgentIcon]),
    IgnoreAgentIcons,
    IgnoreEnemyAgents,
    IgnoreSelfAgents,
    IgnoreInfluenceRequirement,
    MoveBoardAgent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PostPlacementRule {
    DoubleBaseSpiceProduction,
    DoubleLocationInfluence,
}

include!(concat!(env!("OUT_DIR"), "/card_like.rs"));
