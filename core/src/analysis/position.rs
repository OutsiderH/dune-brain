use crate::game::{
    PlayerSeat,
    effect::ComplexEffect,
    info::{HiddenInfo, PublicInfo},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position<'a> {
    pub public: PublicInfo,
    pub hidden: HiddenInfo,
    pub turn: TurnInfo<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnInfo<'a> {
    pub player: PlayerSeat,
    pub kind: TurnKind,
    pub pending: Vec<ComplexEffect<'a>>,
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
