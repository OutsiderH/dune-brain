use std::num::{NonZeroI8, NonZeroU8};

use crate::{
    err::{EffectResolveFailed, PlayerNotFound},
    game::{CombatUnitZone, Faction, PersonalZone, PlayerSeat, contents::card_like::Imperium, state::GameState},
};

use super::condition::Condition;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectSource {
    Imperium { imperium: Imperium },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectKind {
    Regular,
    Persistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    AdjustInfluence { amount: NonZeroI8, faction: Faction },
    DiscountSpiceMustFlow { amount: NonZeroU8 },
    DrawImperium,
    DrawIntrigue,
    GainPersuasion { amount: NonZeroU8 },
    GainPersuasionPerFactionInPlay { amount: NonZeroU8, faction: Faction },
    GainSolari { amount: NonZeroU8 },
    GainSpice { amount: NonZeroU8 },
    GainStrength { amount: NonZeroU8 },
    GainVictoryPoints { amount: NonZeroU8 },
    GainWater { amount: NonZeroU8 },
    SpendSolari { amount: NonZeroU8 },
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
    Complex(ComplexEffect),
}

impl Effect {
    pub const fn kind(self) -> EffectKind {
        match self {
            Self::DiscountSpiceMustFlow { .. } => EffectKind::Persistent,
            Self::Complex(effect) => effect.kind(),
            _ => EffectKind::Regular,
        }
    }

    pub(crate) fn can_resolve_for(
        &self,
        _seat: PlayerSeat,
        _state: &GameState,
        _source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        todo!()
    }

    pub(crate) fn can_resolve_all_for(
        _effects: &[Self],
        _seat: PlayerSeat,
        _state: &GameState,
        _source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        todo!()
    }

    pub(crate) fn resolve_for(
        &self,
        _seat: PlayerSeat,
        _state: &mut GameState,
        _source: Option<EffectSource>,
    ) -> Result<&'static [Effect], EffectResolveFailed> {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComplexEffect {
    AdjustAnyInfluence {
        amount: NonZeroI8,
    },
    AdjustAnyInfluenceBehindOpponent {
        amount: NonZeroU8,
    },
    ForEachOpponent {
        effect: &'static [Effect],
    },
    May {
        cost: Option<&'static Effect>,
        to: &'static [Effect],
    },
    Override {
        before: &'static [Effect],
        condition: Condition,
        after: &'static [Effect],
    },
    RecruitAndDeployTroops {
        amount: NonZeroU8,
    },
    ResolveAll {
        effects: &'static [Effect],
    },
    SignetRing,
    LoseTroops {
        amount: NonZeroU8,
        zone: CombatUnitZone,
    },
    RecruitTroops {
        amount: NonZeroU8,
    },
    TrashSelf,
    When {
        condition: Condition,
        effect: &'static [Effect],
    },
    Selectional(SelectionalEffect),
}

impl ComplexEffect {
    pub const fn kind(self) -> EffectKind {
        match self {
            Self::Selectional(effect) => effect.kind(),
            _ => EffectKind::Regular,
        }
    }

    pub(crate) fn can_resolve_for(
        &self,
        _seat: PlayerSeat,
        _state: &GameState,
        _source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SelectionalEffect {
    ChooseOne { options: &'static [&'static [Effect]] },
    DeployTroops { maximum: Option<NonZeroU8> },
    DiscardImperium { amount: NonZeroU8 },
    FactionImperiumToHand { zone: PersonalZone, faction: Faction },
    MakePersonalImperiumRow,
    RetreatTroops { maximum: Option<NonZeroU8> },
    TheVoice,
    TrashImperium,
}

impl SelectionalEffect {
    pub const fn kind(self) -> EffectKind {
        match self {
            Self::TheVoice => EffectKind::Persistent,
            _ => EffectKind::Regular,
        }
    }

    pub fn legal_selections_for(
        &self,
        _seat: PlayerSeat,
        _state: &GameState,
        _source: Option<EffectSource>,
    ) -> Result<Option<Box<[ResolveSelection]>>, PlayerNotFound> {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PendingEffect {
    pub effect: &'static ComplexEffect,
    pub source: EffectSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveSelection {
    ChooseOne { option_index: usize },
    TrashImperium { from: PersonalZone, imperium: Imperium },
}
