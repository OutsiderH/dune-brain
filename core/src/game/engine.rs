use crate::{
    analysis::position::{CombatRewardRank, Position, TurnKind},
    err::PlayerNotFound,
    game::{
        contents::card_like::{Imperium, Intrigue, IntrigueKind},
        effect::ComplexEffect,
        info::BaseBoardInfo,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

impl Condition {
    pub fn matches(self, position: &Position) -> bool {
        match self {
            Self::AnyPlayerHasSwordmaster => match &position.info.base_board {
                BaseBoardInfo::DuneImperium(board) => board.players().any(|player| player.sword_master),
                BaseBoardInfo::DuneImperiumUprising(_) => todo!("Track Swordmaster ownership in Uprising"),
            },
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    PlayIntrigue {
        card: Intrigue,
    },
    SendAgent {
        card: Imperium,
        from_location_index: Option<usize>,
        location_index: usize,
        entry_option: usize,
    },
    Reveal,
    Resolve {
        effect: ComplexEffect,
    },
    AcquireImperium {
        card: Imperium,
    },
}

pub fn legal_moves(position: &Position) -> Result<Vec<Move>, PlayerNotFound> {
    let player = position.world.player(position.turn.player)?;
    let mut result = Vec::new();

    add_play_intrigue_moves(position.turn.kind, &player.intrigue_hand, &mut result);
    if position.turn.kind == TurnKind::PlayerTurnBegin && position.turn.pending.is_empty() {
        add_send_agent_moves(position, &mut result)?;
    }

    Ok(result)
}

fn add_play_intrigue_moves(turn_kind: TurnKind, hand: &[Intrigue], result: &mut Vec<Move>) {
    let intrigue_kind = match turn_kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn | TurnKind::RevealTurn => IntrigueKind::Plot,
        TurnKind::PlayCombatIntrigue => IntrigueKind::Combat,
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => IntrigueKind::CombatWin,
        TurnKind::CombatReward { .. } => return,
    };

    for &card in hand {
        let play = Move::PlayIntrigue { card };
        if card.metadata().kind.contains(&intrigue_kind) && !result.contains(&play) {
            result.push(play);
        }
    }
}

fn add_send_agent_moves(position: &Position, result: &mut Vec<Move>) -> Result<(), PlayerNotFound> {
    match &position.info.base_board {
        BaseBoardInfo::DuneImperium(_) => todo!("Enumerate SendAgent moves for Imperium"),
        BaseBoardInfo::DuneImperiumUprising(_) => todo!("Enumerate SendAgent moves for Uprising"),
    }
}
