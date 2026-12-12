use super::Source;
use crate::game::{
    AgentIcon, CombatUnitZone, Faction, PersonalZone,
    engine::{
        condition::Condition,
        effect::{ComplexEffect, Effect, SelectionalEffect},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum IntrigueKind {
    Plot,
    Combat,
    CombatWin,
    Endgame,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AcquireCost {
    Persuasion(u8),
    Specimens(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ImperiumMetadata {
    pub(crate) source: Source,
    pub(crate) factions: &'static [Faction],
    pub(crate) agent_icons: &'static [AgentIcon],
    pub(crate) placement_rules: &'static [Placement],
    pub(crate) acquire_cost: Option<AcquireCost>,
    pub(crate) acquire_effects: &'static [Effect],
    pub(crate) agent_effects: &'static [Effect],
    pub(crate) reveal_effects: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntrigueMetadata {
    pub(crate) source: Source,
    pub(crate) kind: &'static [IntrigueKind],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LeaderMetadata {
    pub(crate) source: Source,
    pub(crate) signet_ring: &'static [Effect],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Placement {
    pub(crate) condition: Option<Condition>,
    pub(crate) modifier: PlacementRule,
}

// TODO feat(p5): uniform as `Effect`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PlacementRule {
    Pre(PrePlacementRule),
    Post(PostPlacementRule),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PrePlacementRule {
    AddAgentIcons(&'static [AgentIcon]),
    IgnoreAgentIcons,
    IgnoreEnemyAgents,
    IgnoreSelfAgents,
    IgnoreInfluenceRequirement,
    MoveBoardAgent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PostPlacementRule {
    DoubleBaseSpiceProduction,
    DoubleLocationInfluence,
}

include!(concat!(env!("OUT_DIR"), "/card_like.rs"));
