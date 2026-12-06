use crate::game::{
    PlayerSeat,
    effect::ComplexEffect,
    info::PublicInfo,
};

use super::World;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub info: PublicInfo,
    pub world: World,
    pub turn: TurnInfo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnInfo {
    pub player: PlayerSeat,
    pub kind: TurnKind,
    pub pending: Vec<ComplexEffect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnKind {
    PlayerTurnBegin,
    AgentTurn,
    RevealTurn,
    PlayCombatIntrigue,
    CombatReward { rank: CombatRewardRank },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatRewardRank {
    First,
    Second,
    Third,
    None,
}
