use crate::{
    analysis::position::{CombatRewardRank, Position, TurnKind},
    err::PlayerNotFound,
    game::{
        contents::card_like::{Imperium, Intrigue, IntrigueKind},
        effect::ComplexEffect,
        info::BaseBoardInfo,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

impl Condition {
    pub fn matches(self, position: &Position) -> bool {
        match self {
            Self::AnyPlayerHasSwordmaster => match &position.info.base_board {
                BaseBoardInfo::DuneImperium(board) => board.players.iter().flatten().any(|player| player.sword_master),
                BaseBoardInfo::DuneImperiumUprising(_) => todo!("Track Swordmaster ownership in Uprising"),
            },
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    PlayIntrigue(Intrigue),
    SendAgent(Imperium, u8),
    Reveal,
    Resolve(ComplexEffect),
    AcquireImperium(Imperium),
}

pub fn legal_moves(position: &Position) -> Result<Vec<Move>, PlayerNotFound> {
    let player = position.world.player(position.turn.player)?;
    let intrigue_kind = match position.turn.kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn | TurnKind::RevealTurn => IntrigueKind::Plot,
        TurnKind::PlayCombatIntrigue => IntrigueKind::Combat,
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => IntrigueKind::CombatWin,
        TurnKind::CombatReward { .. } => return Ok(Vec::new()),
    };
    let mut result = Vec::new();

    for &intrigue in &player.intrigue_hand {
        let play = Move::PlayIntrigue(intrigue);
        if intrigue.metadata().kind.contains(&intrigue_kind) && !result.contains(&play) {
            result.push(play);
        }
    }

    // TODO: calc rest 4 kind moves

    Ok(result)
}
