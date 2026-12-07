use crate::{
    analysis::world::World,
    err::PlayerNotFound,
    game::{
        contents::card_like::{AcquireCost, Imperium, Intrigue, IntrigueKind},
        effect::ComplexEffect,
        info::{BaseGameInfo, CombatRewardRank, LocationToken, PublicInfo, TurnKind},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

impl Condition {
    pub fn matches(self, public: &PublicInfo) -> bool {
        match self {
            Self::AnyPlayerHasSwordmaster => public.core.players().any(|player| player.sword_master),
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

pub fn legal_moves(public: &PublicInfo, world: &World) -> Result<Vec<Action>, PlayerNotFound> {
    let mut result = Vec::new();
    let turn = &public.turn;

    let intrigue_kind = match turn.kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn | TurnKind::RevealTurn => Some(IntrigueKind::Plot),
        TurnKind::PlayCombatIntrigue => Some(IntrigueKind::Combat),
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => Some(IntrigueKind::CombatWin),
        TurnKind::CombatReward { .. } => None,
    };

    if let Some(intrigue_kind) = intrigue_kind {
        for &intrigue in &world.player(turn.player)?.intrigue_hand {
            if !intrigue.metadata().kind.contains(&intrigue_kind) {
                continue;
            }
            let action = Action::PlayIntrigue(intrigue);
            if result.contains(&action) {
                continue;
            }
            result.push(action);
        }
    }

    match turn.kind {
        TurnKind::PlayerTurnBegin => match &public.base_game {
            BaseGameInfo::DuneImperium(base_game) => {
                for location in public.core.locations() {
                    if location
                        .tokens
                        .iter()
                        .any(|token| matches!(token, LocationToken::TheVoice(_)))
                    {
                        continue;
                    }
                    for &imperium in &world.player(turn.player)?.imperium_hand {
                        todo!();
                    }
                }
            }
            BaseGameInfo::DuneImperiumUprising(_) => todo!(),
        },
        TurnKind::RevealTurn if !public.core.imperium_row.is_empty() => {
            let player = public.core.player(turn.player)?;
            let remaining_persuasion = player.persuasion.saturating_sub(player.persuasion_spent);
            for &card in &public.core.imperium_row {
                let Some(AcquireCost::Persuasion(cost)) = card.metadata().acquire_cost else {
                    unreachable!("Imperium Row cards must have a persuasion cost");
                };
                if cost > remaining_persuasion {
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

    for effect in &turn.pending {
        result.push(Action::Resolve { effect });
    }

    if turn.pending.is_empty() {
        result.push(Action::Pass);
    }

    Ok(result)
}
