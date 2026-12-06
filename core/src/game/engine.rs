use crate::{
    err::PlayerNotFound,
    game::{
        contents::card_like::{
            AcquireCost, Imperium, Intrigue,
            IntrigueKind::{self, CombatWin},
        },
        effect::ComplexEffect,
        info::{BaseBoardInfo, LocationToken},
        position::{CombatRewardRank, Position, TurnKind},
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
            Self::AnyPlayerHasSwordmaster => match &position.public.base_board {
                BaseBoardInfo::DuneImperium(board) => board.players().any(|player| player.sword_master),
                BaseBoardInfo::DuneImperiumUprising(_) => todo!("Track Swordmaster ownership in Uprising"),
            },
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    PlayIntrigue(Intrigue),
    SendAgent {
        card: Imperium,
        from_location_index: Option<usize>,
        location_index: usize,
        entry_option: usize,
        gather_intelligence_from: Option<usize>,
    },
    Reveal,
    Resolve {
        effect: &'static ComplexEffect,
        // TODO: add selection
    },
    AcquireImperium(Imperium),
    Pass,
}

pub fn legal_moves(position: &Position) -> Result<Vec<Action>, PlayerNotFound> {
    let mut result = Vec::new();

    let intrigue_kind = match position.turn.kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn | TurnKind::RevealTurn => IntrigueKind::Plot,
        TurnKind::PlayCombatIntrigue => IntrigueKind::Combat,
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => CombatWin,
        TurnKind::CombatReward { .. } => return Ok(result),
    };

    for &intrigue in &position.hidden.player(position.turn.player)?.intrigue_hand {
        if !intrigue.metadata().kind.contains(&intrigue_kind) {
            continue;
        }
        let action = Action::PlayIntrigue(intrigue);
        if result.contains(&action) {
            continue;
        }
        result.push(action);
    }

    match position.turn.kind {
        TurnKind::PlayerTurnBegin => match &position.public.base_board {
            BaseBoardInfo::DuneImperium(board) => {
                for location in position.public.base.locations() {
                    if location
                        .tokens
                        .iter()
                        .any(|token| matches!(token, LocationToken::TheVoice(_)))
                    {
                        continue;
                    }
                    for &card in &position.hidden.player(position.turn.player)?.imperium_hand {
                        todo!();
                    }
                }
            }
            BaseBoardInfo::DuneImperiumUprising(board) => todo!(),
        },
        TurnKind::RevealTurn => {
            for &card in &position.public.base.imperium_row {
                let Some(AcquireCost::Persuasion(cost)) = card.metadata().acquire_cost else {
                    unreachable!("Imperium Row cards must have a persuasion cost");
                };
                if cost
                    > match &position.public.base_board {
                        BaseBoardInfo::DuneImperium(board) => {
                            let player = board.player(position.turn.player)?;
                            player.persuasion.saturating_sub(player.persuasion_spent)
                        }
                        BaseBoardInfo::DuneImperiumUprising(_) => todo!(),
                    }
                {
                    continue;
                }
                let action = Action::AcquireImperium(card);
                if !result.contains(&action) {
                    result.push(action);
                }
            }
        }
        _ => (),
    }

    for effect in &position.turn.pending {
        result.push(Action::Resolve { effect });
    }

    if position.turn.pending.len() == 0 {
        result.push(Action::Pass);
    }

    Ok(result)
}
