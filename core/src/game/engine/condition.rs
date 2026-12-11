use std::num::NonZeroU8;

use crate::game::{Faction, PlayerSeat, info::PublicInfo};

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
    pub fn evaluate_for(self, seat: PlayerSeat, public: &PublicInfo, source: Option<EffectSource>) -> bool {
        match self {
            Self::Alliance { faction } => public.core.faction(faction).alliance_token == Some(seat),
            Self::AnotherFactionInPlay { faction } => {
                let EffectSource::Imperium { owner, card, in_play } = source.unwrap();
                let mut source_card = (owner == seat && in_play).then_some(card);
                public.core.player(seat).is_ok_and(|player| {
                    player.in_play.iter().any(|&card| {
                        if source_card == Some(card) {
                            source_card = None;
                            return false;
                        }
                        card.metadata().factions.contains(&faction)
                    })
                })
            }
            Self::AnyPlayerHasSwordmaster => public.core.players().iter().any(|player| player.sword_master),
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
            Self::HasAnyAlliance => [
                Faction::Emperor,
                Faction::SpacingGuild,
                Faction::BeneGesserit,
                Faction::Fremen,
            ]
            .into_iter()
            .any(|faction| public.core.faction(faction).alliance_token == Some(seat)),
            Self::InfluenceAtLeast { faction, amount } => public
                .core
                .faction(faction)
                .influence(seat)
                .is_ok_and(|influence| influence >= amount.get()),
        }
    }
}
