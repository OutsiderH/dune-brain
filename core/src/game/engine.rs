use crate::{
    analysis::position::{CombatRewardRank, Position, TurnKind},
    err::PlayerNotFound,
    game::{
        contents::card_like::{Imperium, Intrigue, IntrigueKind},
        effect::ComplexEffect,
    },
};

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
        if intrigue.kind().contains(&intrigue_kind) && !result.contains(&play) {
            result.push(play);
        }
    }

    // TODO: calc rest 4 kind moves

    Ok(result)
}
