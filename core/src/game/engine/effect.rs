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
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        Ok(match self {
            Self::AdjustInfluence { amount, faction } => state.faction(*faction).can_adjust_influence(seat, *amount),
            Self::DiscountSpiceMustFlow { .. } => false,
            Self::DrawImperium => {
                let core = state.player(seat)?.core();
                !core.imperium_deck.is_empty() || !core.discard.is_empty()
            }
            Self::DrawIntrigue => !state.intrigue_deck.is_empty(),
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
            Self::SpendSolari { amount } => state.player(seat)?.core().solari >= amount.get(),
            Self::SpendSpice { amount } => state.player(seat)?.core().spice >= amount.get(),
            Self::SpendWater { amount } => state.player(seat)?.core().water >= amount.get(),
            Self::Complex(effect) => effect.can_resolve_for(seat, state, source)?,
            _ => {
                state.player(seat)?;
                true
            }
        })
    }

    pub(crate) fn can_resolve_all_for(
        effects: &[Self],
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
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
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<bool, PlayerNotFound> {
        Ok(match self {
            Self::AdjustAnyInfluence { amount } => [
                Faction::Emperor,
                Faction::SpacingGuild,
                Faction::BeneGesserit,
                Faction::Fremen,
            ]
            .into_iter()
            .any(|faction| {
                state
                    .faction(faction)
                    .influence(seat)
                    .is_ok_and(|_| state.faction(faction).can_adjust_influence(seat, *amount))
            }),
            Self::AdjustAnyInfluenceBehindOpponent { .. } => {
                let mut can_resolve = false;
                for faction in [
                    Faction::Emperor,
                    Faction::SpacingGuild,
                    Faction::BeneGesserit,
                    Faction::Fremen,
                ] {
                    let influence = state.faction(faction).influence(seat)?;
                    if state
                        .opponents_seat_clockwise(seat)
                        .any(|opponent| state.faction(faction).influence(opponent).is_ok_and(|other| other > influence))
                    {
                        can_resolve = true;
                        break;
                    }
                }
                can_resolve
            }
            Self::ForEachOpponent { effect } => {
                let mut can_resolve = false;
                for opponent in state.opponents_seat_clockwise(seat) {
                    if Effect::can_resolve_all_for(effect, opponent, state, source)? {
                        can_resolve = true;
                        break;
                    }
                }
                can_resolve
            }
            Self::May { cost, to } => {
                if let Some(cost) = cost
                    && !cost.can_resolve_for(seat, state, source)?
                {
                    false
                } else {
                    Effect::can_resolve_all_for(to, seat, state, source)?
                }
            }
            Self::Override { before, condition, after } => {
                let effects = if condition.evaluate_for(seat, state, source)? {
                    after
                } else {
                    before
                };
                Effect::can_resolve_all_for(effects, seat, state, source)?
            }
            Self::RecruitAndDeployTroops { .. } | Self::RecruitTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_supply > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::ResolveAll { effects } => Effect::can_resolve_all_for(effects, seat, state, source)?,
            Self::SignetRing => {
                Effect::can_resolve_all_for(state.player(seat)?.core().leader.metadata().signet_ring, seat, state, source)?
            }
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
            Self::TrashSelf => {
                let Some(EffectSource::Imperium { imperium }) = source else {
                    panic!("TrashSelf requires an Imperium card source");
                };
                state.player(seat)?.core().in_play.contains(&imperium)
            }
            Self::When { condition, effect } => {
                !condition.evaluate_for(seat, state, source)? || Effect::can_resolve_all_for(effect, seat, state, source)?
            }
            Self::Selectional(effect) => effect.can_resolve_for(seat, state, source)?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SelectionalEffect {
    ChooseOne { options: &'static [Effect] },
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

    fn can_resolve_for(&self, seat: PlayerSeat, state: &GameState, source: Option<EffectSource>) -> Result<bool, PlayerNotFound> {
        Ok(match self {
            Self::ChooseOne { options } => {
                assert!(!options.is_empty(), "ChooseOne requires at least one option");
                options.iter().try_fold(false, |can_resolve, effect| {
                    if can_resolve {
                        Ok(true)
                    } else {
                        effect.can_resolve_for(seat, state, source)
                    }
                })?
            }
            Self::DeployTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_garrison > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::DiscardImperium { .. } => !state.player(seat)?.core().imperium_hand.is_empty(),
            Self::FactionImperiumToHand { zone, faction } => {
                let cards = match zone {
                    PersonalZone::Deck => &state.player(seat)?.core().imperium_deck,
                    PersonalZone::Discard => &state.player(seat)?.core().discard,
                    PersonalZone::Hand => panic!("FactionImperiumToHand cannot take a card from the hand"),
                    PersonalZone::InPlay => &state.player(seat)?.core().in_play,
                };
                cards.iter().any(|card| card.metadata().factions.contains(faction))
            }
            Self::RetreatTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(player) => player.troops_in_conflict > 0,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            _ => {
                state.player(seat)?;
                true
            }
        })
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
