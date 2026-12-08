use crate::{
    analysis::world::World,
    game::{
        Faction,
        info::{PublicInfo, TurnKind},
    },
};

// ! human review required
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    Alliance { faction: Faction },
    AnotherFactionCard { faction: Faction },
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
    InfluenceAtLeast { faction: Faction, amount: u8 },
}

impl Condition {
    pub fn evaluate(self, public: &PublicInfo, world: &World) -> bool {
        match self {
            Self::Alliance { faction } => public.core.faction(faction).alliance_token == Some(public.turn.player),
            Self::AnotherFactionCard { faction } => public.core.player(public.turn.player).is_ok_and(|player| {
                let revealed = world
                    .player(public.turn.player)
                    .ok()
                    .filter(|_| public.turn.kind == TurnKind::RevealTurn);
                player
                    .in_play
                    .iter()
                    .chain(revealed.into_iter().flat_map(|player| &player.imperium_hand))
                    .filter(|card| card.metadata().factions.contains(&faction))
                    .take(2)
                    .count()
                    >= 2
            }),
            Self::AnyPlayerHasSwordmaster => public.core.players().any(|player| player.sword_master),
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
            Self::InfluenceAtLeast { faction, amount } => public
                .core
                .faction(faction)
                .influence(public.turn.player)
                .is_ok_and(|influence| influence >= amount),
        }
    }
}
