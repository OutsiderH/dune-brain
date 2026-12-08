use std::num::{NonZeroI8, NonZeroU8};

use crate::{
    analysis::world::World,
    game::{Faction, PersonalZone, contents::card_like::Imperium, info::PublicInfo},
};

use super::condition::Condition;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    Complex(ComplexEffect),
    Simple(SimpleEffect),
}

impl Effect {
    pub fn can_resolve(&self, info: &PublicInfo, world: &World) -> bool {
        match self {
            Self::Complex(effect) => effect.can_resolve(info, world),
            Self::Simple(effect) => effect.can_resolve(info),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleEffect {
    AdjustInfluence { amount: NonZeroI8, faction: Faction },
    AllOpponentsLoseGarrisonTroops { amount: NonZeroU8 },
    DiscountSpiceMustFlow { amount: NonZeroU8 }, // ? PersistentEffect
    DoubleBaseSpiceProduction,
    DoubleLocationInfluence,
    GainPersuasion { amount: NonZeroU8 },
    GainPersuasionPerFactionInPlay { amount: NonZeroU8, faction: Faction },
    GainSolari { amount: NonZeroU8 },
    GainSpice { amount: NonZeroU8 },
    GainStrength { amount: NonZeroU8 },
    GainVictoryPoints { amount: NonZeroU8 },
    GainWater { amount: NonZeroU8 },
    RecruitTroops { amount: NonZeroU8 },
    SpendSolari { amount: NonZeroU8 },
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
}

impl SimpleEffect {
    fn can_resolve(&self, info: &PublicInfo) -> bool {
        match self {
            Self::AdjustInfluence { amount, faction } => {
                info.core.faction(*faction).influence(info.turn.player).is_ok_and(|influence| {
                    const MAX_INFLUENCE: u8 = 6;
                    if amount.get() < 0 {
                        influence >= amount.get().unsigned_abs()
                    } else {
                        influence < MAX_INFLUENCE
                    }
                })
            }
            Self::AllOpponentsLoseGarrisonTroops { .. } => info
                .core
                .players()
                .enumerate()
                .any(|(seat, player)| seat != info.turn.player as usize && player.troops_in_garrison > 0),
            Self::DoubleBaseSpiceProduction => todo!("Track the current agent placement's base spice reward"),
            Self::DoubleLocationInfluence => todo!("Track the current agent placement's influence reward"),
            Self::GainPersuasionPerFactionInPlay { faction, .. } => info
                .core
                .player(info.turn.player)
                .is_ok_and(|player| player.in_play.iter().any(|card| card.metadata().factions.contains(faction))),
            Self::RecruitTroops { .. } => info.core.player(info.turn.player).is_ok_and(|player| player.troops_in_supply > 0),
            Self::SpendSolari { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.solari >= amount.get()),
            Self::SpendSpice { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.spice >= amount.get()),
            Self::SpendWater { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.water >= amount.get()),
            _ => true,
        }
    }
}

// ! human review required
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComplexEffect {
    AdjustAnyInfluence {
        amount: i8,
    },
    AllOpponentsDiscardCards {
        amount: u8,
    },
    AllOpponentsDiscardOrLoseConflictTroop,
    ChooseOne(&'static [Effect]),
    DeployTroops {
        maximum: Option<u8>,
    },
    DrawImperium,
    DrawIntrigue,
    May {
        cost: Option<&'static Effect>,
        to: &'static [Effect],
    },
    Override {
        before: &'static [Effect],
        condition: Condition,
        after: &'static [Effect],
    },
    RecallBeneGesseritFromDiscard,
    RecruitAndDeployTroops {
        amount: u8,
    },
    ResolveAll(&'static [Effect]),
    RetreatTroops {
        maximum: Option<u8>,
    },
    SignetRing,
    TheVoice,
    TrashImperium,
    TrashSelf,
    When {
        condition: Condition,
        effect: &'static [Effect],
    },
}

impl ComplexEffect {
    pub(crate) fn can_resolve(&self, info: &PublicInfo, world: &World) -> bool {
        match self {
            Self::AdjustAnyInfluence { .. }
            | Self::AllOpponentsDiscardCards { .. }
            | Self::AllOpponentsDiscardOrLoseConflictTroop
            | Self::DeployTroops { .. }
            | Self::DrawIntrigue
            | Self::RecallBeneGesseritFromDiscard
            | Self::RecruitAndDeployTroops { .. }
            | Self::RetreatTroops { .. }
            | Self::SignetRing
            | Self::TheVoice
            | Self::TrashSelf => todo!(),
            Self::ChooseOne(effects) => effects.iter().any(|effect| effect.can_resolve(info, world)),
            Self::DrawImperium => info
                .core
                .player(info.turn.player)
                .is_ok_and(|player| player.deck_count > 0 || !player.discard.is_empty()),
            Self::May { cost, to } => {
                cost.is_none_or(|cost| cost.can_resolve(info, world)) && to.iter().all(|effect| effect.can_resolve(info, world))
            }
            Self::Override { before, condition, after } => {
                let effects = if condition.evaluate(info, world) { after } else { before };
                effects.iter().all(|effect| effect.can_resolve(info, world))
            }
            Self::ResolveAll(effects) => effects.iter().all(|effect| effect.can_resolve(info, world)),
            Self::TrashImperium => {
                info.core
                    .player(info.turn.player)
                    .is_ok_and(|player| !player.in_play.is_empty() || !player.discard.is_empty())
                    || world.player(info.turn.player).is_ok_and(|player| !player.imperium_hand.is_empty())
            }
            Self::When { condition, effect } => {
                !condition.evaluate(info, world) || effect.iter().all(|effect| effect.can_resolve(info, world))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveSelection {
    ChooseOne { option_index: usize },
    TrashImperium { from: PersonalZone, imperium: Imperium },
}
