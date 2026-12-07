use crate::{
    analysis::world::World,
    game::{PersonalZone, contents::card_like::Imperium, info::PublicInfo},
};

use super::condition::Condition;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    Simple(SimpleEffect),
    Complex(ComplexEffect),
}

impl Effect {
    pub fn can_resolve(&self, info: &PublicInfo, world: &World) -> bool {
        match self {
            Self::Simple(effect) => effect.can_resolve(info),
            Self::Complex(effect) => effect.can_resolve(info, world),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleEffect {
    GainSpice { amount: u8 },
    GainWater { amount: u8 },
    GainSolari { amount: u8 },
    SpendSpice { amount: u8 },
    SpendWater { amount: u8 },
    SpendSolari { amount: u8 },
}

impl SimpleEffect {
    fn can_resolve(&self, info: &PublicInfo) -> bool {
        match self {
            Self::SpendSpice { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.spice >= *amount),
            Self::SpendWater { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.water >= *amount),
            Self::SpendSolari { amount } => info.core.player(info.turn.player).is_ok_and(|player| player.solari >= *amount),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComplexEffect {
    DrawImperium,
    TrashImperium,
    ResolveAll(&'static [Effect]),
    ChooseOne(&'static [Effect]),
    May {
        cost: Option<Box<Effect>>,
        to: &'static [Effect],
    },
    When {
        condition: Condition,
        effect: &'static [Effect],
    },
    Override {
        before: &'static [Effect],
        condition: Condition,
        after: &'static [Effect],
    },
}

impl ComplexEffect {
    pub(crate) fn can_resolve(&self, info: &PublicInfo, world: &World) -> bool {
        match self {
            Self::DrawImperium => info
                .core
                .player(info.turn.player)
                .is_ok_and(|player| player.deck_count > 0 || !player.discard.is_empty()),
            Self::May { cost, to } => {
                cost.as_deref().is_none_or(|cost| cost.can_resolve(info, world))
                    && to.iter().all(|effect| effect.can_resolve(info, world))
            }
            Self::TrashImperium => {
                info.core
                    .player(info.turn.player)
                    .is_ok_and(|player| !player.in_play.is_empty() || !player.discard.is_empty())
                    || world.player(info.turn.player).is_ok_and(|player| !player.imperium_hand.is_empty())
            }
            Self::ResolveAll(effects) => effects.iter().all(|effect| effect.can_resolve(info, world)),
            Self::ChooseOne(effects) => effects.iter().any(|effect| effect.can_resolve(info, world)),
            Self::When { condition, effect } => {
                !condition.evaluate(info, world) || effect.iter().all(|effect| effect.can_resolve(info, world))
            }
            Self::Override { before, condition, after } => {
                let effects = if condition.evaluate(info, world) { after } else { before };
                effects.iter().all(|effect| effect.can_resolve(info, world))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveSelection {
    ChooseOne { option_index: usize },
    TrashImperium { from: PersonalZone, imperium: Imperium },
}
