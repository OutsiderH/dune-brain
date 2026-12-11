use std::num::{NonZeroI8, NonZeroU8};

use crate::{
    err::{EffectResolveFailed, PlayerNotFound},
    game::{
        CombatUnitZone, Faction, PersonalZone, PlayerSeat,
        contents::card_like::Imperium,
        state::{GameState, Player},
    },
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
    /// # Panics
    ///
    /// Panics if the effect itself is invalid.
    pub(crate) fn can_resolve_for(
        &self,
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        match self {
            Self::Complex(effect) => effect.can_resolve_for(seat, state, source),
            Self::Simple(effect) => effect.can_resolve_for(seat, state),
            Self::Persistent(_) => Ok(false),
        }
    }
    /// # Panics
    ///
    /// Panics if this is a `Persistent` effect.
    pub(crate) fn resolve_for(
        &self,
        seat: PlayerSeat,
        state: &mut GameState,
        source: Option<EffectSource>,
    ) -> Result<&'static [Effect], EffectResolveFailed> {
        match self {
            Self::Complex(effect) => effect.resolve_for(seat, state, source),
            Self::Simple(effect) => effect.resolve_for(seat, state),
            Self::Persistent(effect) => panic!("cannot resolve persistent effect: {effect:?}"),
        }
    }

    pub(super) fn can_resolve_all(
        effects: &[Self],
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        for effect in effects {
            if !effect.can_resolve_for(seat, state, source)? {
                return Ok(false);
            }
        }
        Ok(true)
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
    pub(crate) fn can_resolve_for(&self, seat: PlayerSeat, state: &GameState) -> Result<bool, PlayerNotFound> {
        Ok(match self {
            Self::AdjustInfluence { amount, faction } => {
                let faction = state.faction(*faction);
                faction.influence(seat)?;
                faction.can_adjust_influence(seat, *amount)
            }
            Self::GainPersuasionPerFactionInPlay { faction, .. } => state
                .player(seat)?
                .core()
                .in_play
                .iter()
                .any(|card| card.metadata().factions.contains(faction)),
            Self::GainStrength { .. } => match state.player(seat)? {
                Player::RegularPlayer(_) => true,
                Player::CommanderPlayer(_) => todo!("commander strength effects"),
            },
            Self::LoseTroops {
                zone: CombatUnitZone::Supply,
                ..
            } => panic!("LoseTroops cannot target the supply"),
            Self::LoseTroops { zone, .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => match zone {
                    CombatUnitZone::Conflict => player.troops_in_conflict > 0,
                    CombatUnitZone::Garrison => player.troops_in_garrison > 0,
                    CombatUnitZone::Supply => unreachable!(),
                },
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::RecruitTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_supply > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::SpendSolari { amount } => state.player(seat)?.core().solari >= amount.get(),
            Self::SpendSpice { amount } => state.player(seat)?.core().spice >= amount.get(),
            Self::SpendWater { amount } => state.player(seat)?.core().water >= amount.get(),
            _ => true,
        })
    }

    pub(crate) fn resolve_for(self, _seat: PlayerSeat, _state: &mut GameState) -> Result<&'static [Effect], EffectResolveFailed> {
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

    pub(crate) fn can_resolve_for(
        &self,
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        Ok(match self {
            Self::AdjustAnyInfluence { amount } => {
                for faction in [
                    Faction::Emperor,
                    Faction::SpacingGuild,
                    Faction::BeneGesserit,
                    Faction::Fremen,
                ] {
                    if (SimpleEffect::AdjustInfluence { amount: *amount, faction }).can_resolve_for(seat, state)? {
                        return Ok(true);
                    }
                }
                false
            }
            Self::AdjustAnyInfluenceBehindOpponent { .. } => {
                for faction in [
                    Faction::Emperor,
                    Faction::SpacingGuild,
                    Faction::BeneGesserit,
                    Faction::Fremen,
                ] {
                    let faction = state.faction(faction);
                    let influence = faction.influence(seat)?;
                    if [
                        PlayerSeat::Player1,
                        PlayerSeat::Player2,
                        PlayerSeat::Player3,
                        PlayerSeat::Player4,
                    ]
                    .into_iter()
                    .filter(|&opponent| opponent != seat && state.player(opponent).is_ok())
                    .any(|opponent| faction.influence(opponent).is_ok_and(|other| other > influence))
                    {
                        return Ok(true);
                    }
                }
                false
            }
            Self::ChooseOne(effects) => {
                assert!(!effects.is_empty(), "ChooseOne requires at least one option");
                for effect in *effects {
                    if effect.can_resolve_for(seat, state, source)? {
                        return Ok(true);
                    }
                }
                false
            }
            Self::DeployTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_garrison > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::DiscardImperium { .. } => !state.player(seat)?.core().imperium_hand.is_empty(),
            Self::DrawImperium => {
                let core = state.player(seat)?.core();
                !core.imperium_deck.is_empty() || !core.discard.is_empty()
            }
            Self::DrawIntrigue => !state.intrigue_deck.is_empty(),
            Self::FactionImperiumToHand { zone, faction } => {
                let cards = match zone {
                    PersonalZone::Deck => state.player(seat).map(|player| &player.core().imperium_deck),
                    PersonalZone::Discard => state.player(seat).map(|player| &player.core().discard),
                    PersonalZone::Hand => panic!("FactionImperiumToHand cannot take a card from the hand"),
                    PersonalZone::InPlay => state.player(seat).map(|player| &player.core().in_play),
                };
                cards?.iter().any(|card| card.metadata().factions.contains(faction))
            }
            Self::May { cost, to } => {
                if let Some(cost) = cost
                    && !cost.can_resolve_for(seat, state, source)?
                {
                    return Ok(false);
                }
                Effect::can_resolve_all(to, seat, state, source)?
            }
            Self::Override { before, condition, after } => {
                let effects = if condition.evaluate_for(seat, state, source) {
                    after
                } else {
                    before
                };
                Effect::can_resolve_all(effects, seat, state, source)?
            }
            Self::RecruitAndDeployTroops { amount } => SimpleEffect::RecruitTroops { amount: *amount }.can_resolve_for(seat, state)?,
            Self::ResolveAll(effects) => {
                assert!(!effects.is_empty(), "ResolveAll requires at least one effect");
                Effect::can_resolve_all(effects, seat, state, source)?
            }
            Self::RetreatTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_conflict > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::SignetRing => {
                let effects = state.player(seat)?.core().leader.metadata().signet_ring;
                !effects.is_empty() && Effect::can_resolve_all(effects, seat, state, source)?
            }
            Self::TrashImperium => {
                let core = state.player(seat)?.core();
                !core.in_play.is_empty() || !core.discard.is_empty() || !core.imperium_hand.is_empty()
            }
            Self::TrashSelf => {
                let Some(EffectSource::Imperium { owner, card, in_play }) = source else {
                    panic!("TrashSelf requires an Imperium card source");
                };
                assert_eq!(owner, seat, "TrashSelf requires a source owned by the resolving player");
                in_play && state.player(seat)?.core().in_play.contains(&card)
            }
            Self::When { condition, effect } => {
                !condition.evaluate_for(seat, state, source) || Effect::can_resolve_all(effect, seat, state, source)?
            }
            _ => true,
        })
    }
    pub(crate) fn resolve_for(
        &self,
        _seat: PlayerSeat,
        _state: &mut GameState,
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
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<Option<Box<[Self]>>, PlayerNotFound> {
        let Effect::Complex(effect) = effect else {
            return Ok(None);
        };
        let selections = match effect {
            ComplexEffect::ChooseOne(options) => {
                assert!(!options.is_empty(), "ChooseOne requires at least one option");
                let mut selections = Vec::new();
                for (option_index, option) in options.iter().enumerate() {
                    if option.can_resolve_for(seat, state, source)? {
                        selections.push(Self::ChooseOne { option_index });
                    }
                }
                selections.into_boxed_slice()
            }
            ComplexEffect::TrashImperium => {
                let core = state.player(seat)?.core();
                let mut selections = Vec::new();
                for (from, cards) in [
                    (PersonalZone::Hand, &core.imperium_hand),
                    (PersonalZone::InPlay, &core.in_play),
                    (PersonalZone::Discard, &core.discard),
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
