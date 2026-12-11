use std::num::NonZeroU8;

use crate::game::{Faction, PlayerSeat, state::GameState};

use super::effect::EffectSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    Alliance { faction: Faction },
    AnotherFactionInPlay { faction: Faction },
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
    HasAnyAlliance,
    InfluenceAtLeast { faction: Faction, amount: NonZeroU8 },
}

impl Condition {
    pub fn evaluate_for(self, seat: PlayerSeat, state: &GameState, source: Option<EffectSource>) -> bool {
        match self {
            Self::Alliance { faction } => state.faction(faction).alliance_token == Some(seat),
            Self::AnotherFactionInPlay { faction } => {
                let EffectSource::Imperium { owner, card, in_play } = source.unwrap();
                let mut source_card = (owner == seat && in_play).then_some(card);
                state.player(seat).is_ok_and(|player| {
                    player.core().in_play.iter().any(|&card| {
                        if source_card == Some(card) {
                            source_card = None;
                            return false;
                        }
                        card.metadata().factions.contains(&faction)
                    })
                })
            }
            Self::AnyPlayerHasSwordmaster => state.players().any(|player| player.core().sword_master),
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
            Self::HasAnyAlliance => [
                Faction::Emperor,
                Faction::SpacingGuild,
                Faction::BeneGesserit,
                Faction::Fremen,
            ]
            .into_iter()
            .any(|faction| state.faction(faction).alliance_token == Some(seat)),
            Self::InfluenceAtLeast { faction, amount } => state
                .faction(faction)
                .influence(seat)
                .is_ok_and(|influence| influence >= amount.get()),
        }
    }
}
