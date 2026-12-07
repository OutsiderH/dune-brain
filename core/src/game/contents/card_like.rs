use super::Source;
use crate::game::{AgentIcon, engine::condition::Condition};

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
    pub agent_icons: &'static [AgentIcon],
    pub pre_placement: &'static [PrePlacement],
    pub acquire_cost: Option<AcquireCost>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntrigueMetadata {
    pub source: Source,
    pub kind: &'static [IntrigueKind],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrePlacement {
    pub condition: Option<Condition>,
    pub modifier: PrePlacementRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrePlacementRule {
    AddAgentIcons(&'static [AgentIcon]),
    IgnoreAgentIcons,
    IgnoreEnemyAgents,
    IgnoreInfluenceRequirement,
    MoveBoardAgent,
}

include!(concat!(env!("OUT_DIR"), "/card_like.rs"));
