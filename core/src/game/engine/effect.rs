use std::num::{NonZeroI8, NonZeroU8};

use crate::{
    analysis::world::World,
    err::{EffectResolveFailed, PlayerNotFound},
    game::{CombatUnitZone, Faction, PersonalZone, PlayerSeat, contents::card_like::Imperium, info::PublicInfo},
};

use super::condition::Condition;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectSource {
    Imperium { owner: PlayerSeat, card: Imperium, in_play: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PendingEffect {
    pub effect: &'static ComplexEffect,
    pub source: Option<EffectSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    Complex(ComplexEffect),
    Simple(SimpleEffect),
    Persistent(PersistentEffect),
}

impl Effect {
    pub(crate) fn can_resolve_for(&self, seat: PlayerSeat, info: &PublicInfo, world: &World, source: Option<EffectSource>) -> bool {
        match self {
            Self::Complex(effect) => effect.can_resolve_for(seat, info, world, source),
            Self::Simple(effect) => effect.can_resolve_for(seat, info),
            Self::Persistent(_) => false,
        }
    }
    pub(crate) fn resolve_for(
        &self,
        seat: PlayerSeat,
        info: &mut PublicInfo,
        world: &mut World,
        source: Option<EffectSource>,
    ) -> Result<&'static [Effect], EffectResolveFailed> {
        match self {
            Self::Complex(effect) => effect.resolve_for(seat, info, world, source),
            Self::Simple(effect) => effect.resolve_for(seat, info),
            Self::Persistent(effect) => panic!("cannot resolve persistent effect: {effect:?}"),
        }
    }
}

// TODO feat(p0): need bind life scope Game/Round/Turn/InPlay etc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PersistentEffect {
    DiscountSpiceMustFlow { amount: NonZeroU8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleEffect {
    AdjustInfluence { amount: NonZeroI8, faction: Faction },
    GainPersuasion { amount: NonZeroU8 },
    GainPersuasionPerFactionInPlay { amount: NonZeroU8, faction: Faction },
    GainSolari { amount: NonZeroU8 },
    GainSpice { amount: NonZeroU8 },
    GainStrength { amount: NonZeroU8 },
    GainVictoryPoints { amount: NonZeroU8 },
    GainWater { amount: NonZeroU8 },
    LoseTroops { amount: NonZeroU8, zone: CombatUnitZone },
    RecruitTroops { amount: NonZeroU8 },
    SpendSolari { amount: NonZeroU8 },
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
}

impl SimpleEffect {
    pub(crate) fn can_resolve_for(&self, seat: PlayerSeat, info: &PublicInfo) -> bool {
        match self {
            Self::AdjustInfluence { amount, faction } => info.core.faction(*faction).can_adjust_influence(seat, *amount),
            Self::GainPersuasionPerFactionInPlay { faction, .. } => info
                .core
                .player(seat)
                .is_ok_and(|player| player.in_play.iter().any(|card| card.metadata().factions.contains(faction))),
            Self::LoseTroops { zone, .. } => match zone {
                CombatUnitZone::Conflict => info.core.player(seat).is_ok_and(|player| player.troops_in_conflict > 0),
                CombatUnitZone::Garrison => info.core.player(seat).is_ok_and(|player| player.troops_in_garrison > 0),
                CombatUnitZone::Supply => panic!("LoseTroops cannot target the supply"),
            },
            Self::RecruitTroops { .. } => info.core.player(seat).is_ok_and(|player| player.troops_in_supply > 0),
            Self::SpendSolari { amount } => info.core.player(seat).is_ok_and(|player| player.solari >= amount.get()),
            Self::SpendSpice { amount } => info.core.player(seat).is_ok_and(|player| player.spice >= amount.get()),
            Self::SpendWater { amount } => info.core.player(seat).is_ok_and(|player| player.water >= amount.get()),
            _ => true,
        }
    }

    pub(crate) fn resolve_for(self, _seat: PlayerSeat, _info: &mut PublicInfo) -> Result<&'static [Effect], EffectResolveFailed> {
        Err(EffectResolveFailed {
            msg: "simple effect resolution is not implemented",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComplexEffect {
    AdjustAnyInfluence {
        amount: NonZeroI8,
    },
    AdjustAnyInfluenceBehindOpponent {
        amount: NonZeroU8,
    },
    ChooseOne(&'static [Effect]),
    DeployTroops {
        maximum: Option<NonZeroU8>,
    },
    DiscardImperium {
        amount: NonZeroU8,
    },
    DrawImperium,
    DrawIntrigue,
    FactionImperiumToHand {
        zone: PersonalZone,
        faction: Faction,
    },
    ForEachOpponent {
        effect: &'static [Effect],
    },
    MakePersonalImperiumRow,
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
    ResolveAll(&'static [Effect]),
    RetreatTroops {
        maximum: Option<NonZeroU8>,
    },
    SignetRing,
    // TODO refactor(p4):
    // use `PersistentEffect` instead,
    // may need new ComplexPersistentEffect for location selection and new global bind instead of per player
    TheVoice,
    TrashImperium,
    TrashSelf,
    When {
        condition: Condition,
        effect: &'static [Effect],
    },
}

impl ComplexEffect {
    pub const PERSONAL_IMPERIUM_ROW_DISCOUNT: u8 = 1;

    pub(crate) fn can_resolve_for(&self, seat: PlayerSeat, info: &PublicInfo, world: &World, source: Option<EffectSource>) -> bool {
        match self {
            Self::AdjustAnyInfluence { amount } => [
                Faction::Emperor,
                Faction::SpacingGuild,
                Faction::BeneGesserit,
                Faction::Fremen,
            ]
            .into_iter()
            .any(|faction| SimpleEffect::AdjustInfluence { amount: *amount, faction }.can_resolve_for(seat, info)),
            Self::AdjustAnyInfluenceBehindOpponent { .. } => [
                Faction::Emperor,
                Faction::SpacingGuild,
                Faction::BeneGesserit,
                Faction::Fremen,
            ]
            .into_iter()
            .any(|faction| {
                let faction = info.core.faction(faction);
                faction.influence(seat).is_ok_and(|influence| {
                    [
                        PlayerSeat::Player1,
                        PlayerSeat::Player2,
                        PlayerSeat::Player3,
                        PlayerSeat::Player4,
                    ]
                    .into_iter()
                    .filter(|&opponent| opponent != seat && info.core.player(opponent).is_ok())
                    .any(|opponent| faction.influence(opponent).is_ok_and(|other| other > influence))
                })
            }),
            Self::ChooseOne(effects) => {
                assert!(!effects.is_empty(), "ChooseOne requires at least one option");
                effects.iter().any(|effect| effect.can_resolve_for(seat, info, world, source))
            }
            Self::DeployTroops { .. } => info.core.player(seat).is_ok_and(|player| player.troops_in_garrison > 0),
            Self::DiscardImperium { .. } => info.core.player(seat).is_ok_and(|player| player.hand_count > 0),
            Self::DrawImperium => info
                .core
                .player(seat)
                .is_ok_and(|player| player.deck_count > 0 || !player.discard.is_empty()),
            Self::DrawIntrigue => !world.core.intrigue_deck.is_empty(),
            Self::FactionImperiumToHand { zone, faction } => {
                let cards = match zone {
                    PersonalZone::Deck => world.player(seat).map(|player| &player.imperium_deck),
                    PersonalZone::Discard => info.core.player(seat).map(|player| &player.discard),
                    PersonalZone::Hand => panic!("FactionImperiumToHand cannot take a card from the hand"),
                    PersonalZone::InPlay => info.core.player(seat).map(|player| &player.in_play),
                };
                cards.is_ok_and(|cards| cards.iter().any(|card| card.metadata().factions.contains(faction)))
            }
            Self::May { cost, to } => {
                cost.is_none_or(|cost| cost.can_resolve_for(seat, info, world, source))
                    && to.iter().all(|effect| effect.can_resolve_for(seat, info, world, source))
            }
            Self::Override { before, condition, after } => {
                let effects = if condition.evaluate_for(seat, info, source) {
                    after
                } else {
                    before
                };
                effects.iter().all(|effect| effect.can_resolve_for(seat, info, world, source))
            }
            Self::RecruitAndDeployTroops { amount } => SimpleEffect::RecruitTroops { amount: *amount }.can_resolve_for(seat, info),
            Self::ResolveAll(effects) => {
                assert!(!effects.is_empty(), "ResolveAll requires at least one effect");
                effects.iter().all(|effect| effect.can_resolve_for(seat, info, world, source))
            }
            Self::RetreatTroops { .. } => info.core.player(seat).is_ok_and(|player| player.troops_in_conflict > 0),
            Self::SignetRing => info.core.player(seat).is_ok_and(|player| {
                let effects = player.leader.metadata().signet_ring;
                !effects.is_empty() && effects.iter().all(|effect| effect.can_resolve_for(seat, info, world, source))
            }),
            Self::TrashImperium => {
                info.core
                    .player(seat)
                    .is_ok_and(|player| !player.in_play.is_empty() || !player.discard.is_empty())
                    || world.player(seat).is_ok_and(|player| !player.imperium_hand.is_empty())
            }
            Self::TrashSelf => {
                let Some(EffectSource::Imperium { owner, card, in_play }) = source else {
                    panic!("TrashSelf requires an Imperium card source");
                };
                assert_eq!(owner, seat, "TrashSelf requires a source owned by the resolving player");
                in_play && info.core.player(seat).is_ok_and(|player| player.in_play.contains(&card))
            }
            Self::When { condition, effect } => {
                !condition.evaluate_for(seat, info, source)
                    || effect.iter().all(|effect| effect.can_resolve_for(seat, info, world, source))
            }
            _ => true,
        }
    }
    pub(crate) fn resolve_for(
        &self,
        _seat: PlayerSeat,
        _info: &mut PublicInfo,
        _world: &mut World,
        _source: Option<EffectSource>,
    ) -> Result<&'static [Effect], EffectResolveFailed> {
        Err(EffectResolveFailed {
            msg: "complex effect resolution is not implemented",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolveSelection {
    ChooseOne { option_index: usize },
    TrashImperium { from: PersonalZone, imperium: Imperium },
}

impl ResolveSelection {
    pub fn resolve_selections_for(
        effect: &Effect,
        seat: PlayerSeat,
        info: &PublicInfo,
        world: &World,
        source: Option<EffectSource>,
    ) -> Result<Option<Box<[Self]>>, PlayerNotFound> {
        let Effect::Complex(effect) = effect else {
            return Ok(None);
        };
        let selections = match effect {
            ComplexEffect::ChooseOne(options) => {
                assert!(!options.is_empty(), "ChooseOne requires at least one option");
                options
                    .iter()
                    .enumerate()
                    .filter(|(_, option)| option.can_resolve_for(seat, info, world, source))
                    .map(|(option_index, _)| Self::ChooseOne { option_index })
                    .collect()
            }
            ComplexEffect::TrashImperium => {
                let player = info.core.player(seat)?;
                let mut selections = Vec::new();
                for (from, cards) in [
                    (PersonalZone::Hand, &world.player(seat)?.imperium_hand),
                    (PersonalZone::InPlay, &player.in_play),
                    (PersonalZone::Discard, &player.discard),
                ] {
                    for &imperium in cards {
                        let selection = Self::TrashImperium { from, imperium };
                        if !selections.contains(&selection) {
                            selections.push(selection);
                        }
                    }
                }
                selections.into_boxed_slice()
            }
            _ => return Ok(None), // TODO feat(p0): impl more
        };
        Ok(Some(selections))
    }
}
