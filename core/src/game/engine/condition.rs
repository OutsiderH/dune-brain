use std::num::NonZeroU8;

use crate::{
    err::PlayerNotFound,
    game::{Faction, PersonalZone, PlayerSeat, state::GameState},
};

use super::effect::EffectSource;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Condition {
    Alliance { faction: Faction },
    AnotherFactionInPlay { faction: Faction },
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
    HasAnyAlliance,
    InfluenceAtLeast { faction: Faction, amount: NonZeroU8 },
}

impl Condition {
    pub(crate) fn evaluate_for(
        self,
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        state.player(seat)?;
        Ok(match self {
            Self::Alliance { faction } => state.faction(faction).alliance_token == Some(seat),
            Self::AnotherFactionInPlay { faction } => {
                let EffectSource::Imperium { imperium } = source.unwrap() else {
                    panic!("another_faction_in_play only works for imperium effect")
                };
                state
                    .player(seat)?
                    .core()
                    .imperiums_in(PersonalZone::InPlay)
                    .any(|card| card != imperium && card.metadata().factions.contains(&faction))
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
            Self::InfluenceAtLeast { faction, amount } => state.faction(faction).influence(seat)? >= amount.get(),
        })
    }
}
