use std::num::{NonZeroI8, NonZeroU8};

use crate::{
    err::{EffectResolveFailed, PlayerNotFound},
    game::{
        CombatUnitZone, Faction, PersonalZone, PlayerSeat,
        contents::card_like::Imperium,
        state::{BaseGameState, GameState, Player},
    },
};

use super::condition::Condition;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum EffectSource {
    Imperium { imperium: Imperium },
    Location,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum EffectKind {
    Regular,
    Persistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Effect {
    AcquireFoldspace,
    DiscountSpiceMustFlow { amount: NonZeroU8 },
    GainHighCouncilSeat,
    GainPersuasion { amount: NonZeroU8 },
    GainPersuasionPerFactionInPlay { amount: NonZeroU8, faction: Faction },
    GainSolari { amount: NonZeroU8 },
    GainSpice { amount: NonZeroU8 },
    GainStrength { amount: NonZeroU8 },
    GainSwordmaster,
    GainVictoryPoints { amount: NonZeroU8 },
    GainWater { amount: NonZeroU8 },
    StealIntrigue,
    TakeMentat,
    Complex(ComplexEffect),
}

impl Effect {
    pub(crate) const fn kind(self) -> EffectKind {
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
            Self::AcquireFoldspace => matches!(&state.base_game, BaseGameState::DuneImperium(game) if game.remaining_foldspace > 0),
            Self::GainHighCouncilSeat | Self::GainSwordmaster | Self::StealIntrigue => true,
            Self::GainPersuasionPerFactionInPlay { faction, .. } => state
                .player(seat)?
                .core()
                .imperiums_in(PersonalZone::InPlay)
                .any(|card| card.metadata().factions.contains(faction)),
            Self::GainStrength { .. } => match state.player(seat)? {
                Player::RegularPlayer(_) => true,
                Player::CommanderPlayer(_) => todo!("commander strength effects"),
            },
            Self::TakeMentat => matches!(&state.base_game, BaseGameState::DuneImperium(game) if game.mentat_ownership.is_none()),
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
pub(crate) enum ComplexEffect {
    AdjustInfluence {
        amount: NonZeroI8,
        faction: Faction,
    },
    AdjustAnyInfluence {
        amount: NonZeroI8,
    },
    AdjustAnyInfluenceBehindOpponent {
        amount: NonZeroU8,
    },
    DrawImperium,
    DrawIntrigue,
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
    SpendSolari {
        amount: NonZeroU8,
    },
    SpendSpice {
        amount: NonZeroU8,
    },
    SpendWater {
        amount: NonZeroU8,
    },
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
    pub(crate) const fn kind(self) -> EffectKind {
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
            Self::AdjustInfluence { amount, faction } => state.faction(*faction).can_adjust_influence(seat, *amount)?,
            Self::AdjustAnyInfluence { amount } => {
                let mut can_resolve = false;
                for faction in [
                    Faction::Emperor,
                    Faction::SpacingGuild,
                    Faction::BeneGesserit,
                    Faction::Fremen,
                ] {
                    if state.faction(faction).can_adjust_influence(seat, *amount)? {
                        can_resolve = true;
                        break;
                    }
                }
                can_resolve
            }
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
            Self::DrawImperium => {
                let core = state.player(seat)?.core();
                core.imperiums_in(PersonalZone::Deck).next().is_some() || core.imperiums_in(PersonalZone::Discard).next().is_some()
            }
            Self::DrawIntrigue => !state.intrigue_deck.is_empty(),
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
            Self::SpendSolari { amount } => state.player(seat)?.core().solari >= amount.get(),
            Self::SpendSpice { amount } => state.player(seat)?.core().spice >= amount.get(),
            Self::SpendWater { amount } => state.player(seat)?.core().water >= amount.get(),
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
                state
                    .player(seat)?
                    .core()
                    .imperiums_in(PersonalZone::InPlay)
                    .any(|card| card == imperium)
            }
            Self::When { condition, effect } => {
                !condition.evaluate_for(seat, state, source)? || Effect::can_resolve_all_for(effect, seat, state, source)?
            }
            Self::Selectional(effect) => effect.can_resolve_for(seat, state, source)?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SelectionalEffect {
    ChooseOne { options: &'static [Effect] },
    DeployTroops { maximum: Option<NonZeroU8> },
    DiscardImperium { amount: NonZeroU8 },
    FactionImperiumToHand { zone: PersonalZone, faction: Faction },
    MakePersonalImperiumRow,
    RetreatTroops { maximum: Option<NonZeroU8> },
    TheVoice,
    TrashImperium, // TODO feat(p1): support semi-resolve that cannot pay `cost`
}

impl SelectionalEffect {
    pub(crate) const fn kind(self) -> EffectKind {
        match self {
            Self::TheVoice => EffectKind::Persistent,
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
                Player::RegularPlayer(_) => true,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            Self::DiscardImperium { .. } => state.player(seat)?.core().imperiums_in(PersonalZone::Hand).next().is_some(),
            Self::FactionImperiumToHand { zone, faction } => {
                assert!(
                    *zone != PersonalZone::Hand,
                    "FactionImperiumToHand cannot take a card from the hand"
                );
                state
                    .player(seat)?
                    .core()
                    .imperiums_in(*zone)
                    .any(|card| card.metadata().factions.contains(faction))
            }
            Self::RetreatTroops { .. } => match state.player(seat)? {
                Player::RegularPlayer(_) => true,
                Player::CommanderPlayer(_) => todo!("commander troop effects"),
            },
            _ => {
                state.player(seat)?;
                true
            }
        })
    }

    pub(crate) fn legal_selections_for(
        &self,
        seat: PlayerSeat,
        state: &GameState,
        source: Option<EffectSource>,
    ) -> Result<Box<[ResolveSelection]>, PlayerNotFound> {
        let selections = match self {
            Self::ChooseOne { options } => {
                let mut selections = Vec::new();
                for (option_index, effect) in options.iter().enumerate() {
                    if effect.can_resolve_for(seat, state, source)? {
                        selections.push(ResolveSelection::ChooseOne { option_index });
                    }
                }
                selections
            }
            Self::DeployTroops { maximum } => {
                let available = match state.player(seat)? {
                    Player::RegularPlayer(player) => player.troops_in_garrison,
                    Player::CommanderPlayer(_) => todo!("commander troop effects"),
                };
                (0..=maximum.map_or(available, |maximum| maximum.get().min(available)))
                    .map(|amount| ResolveSelection::DeployTroops { amount })
                    .collect()
            }
            Self::DiscardImperium { .. } => {
                let mut selections = Vec::new();
                for imperium in state.player(seat)?.core().imperiums_in(PersonalZone::Hand) {
                    let selection = ResolveSelection::DiscardImperium { imperium };
                    if !selections.contains(&selection) {
                        selections.push(selection);
                    }
                }
                selections
            }
            Self::FactionImperiumToHand { zone, faction } => {
                assert!(
                    *zone != PersonalZone::Hand,
                    "FactionImperiumToHand cannot take a card from the hand"
                );
                let cards = state.player(seat)?.core().imperiums_in(*zone);
                let mut selections = Vec::new();
                for imperium in cards.filter(|card| card.metadata().factions.contains(faction)) {
                    let selection = ResolveSelection::FactionImperiumToHand { imperium };
                    if !selections.contains(&selection) {
                        selections.push(selection);
                    }
                }
                selections
            }
            Self::MakePersonalImperiumRow => {
                let mut selections = Vec::new();
                for &imperium in &state.imperium_row {
                    let selection = ResolveSelection::MakePersonalImperiumRow { imperium };
                    if !selections.contains(&selection) {
                        selections.push(selection);
                    }
                }
                selections
            }
            Self::RetreatTroops { maximum } => {
                let available = match state.player(seat)? {
                    Player::RegularPlayer(player) => player.troops_in_conflict,
                    Player::CommanderPlayer(_) => todo!("commander troop effects"),
                };
                (0..=maximum.map_or(available, |maximum| maximum.get().min(available)))
                    .map(|amount| ResolveSelection::RetreatTroops { amount })
                    .collect()
            }
            Self::TheVoice => state
                .locations()
                .iter()
                .enumerate()
                .map(|(location, _)| ResolveSelection::TheVoice { location })
                .collect(),
            Self::TrashImperium => {
                let core = state.player(seat)?.core();
                let mut selections = vec![ResolveSelection::TrashImperium { selection: None }];
                for from in [
                    PersonalZone::Hand,
                    PersonalZone::InPlay,
                    PersonalZone::Discard,
                ] {
                    for imperium in core.imperiums_in(from) {
                        let selection = ResolveSelection::TrashImperium {
                            selection: Some(TrashImperiumSelection { from, imperium }),
                        };
                        if !selections.contains(&selection) {
                            selections.push(selection);
                        }
                    }
                }
                selections
            }
        };
        Ok(selections.into_boxed_slice())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PendingEffect {
    pub(crate) effect: &'static ComplexEffect,
    pub(crate) source: EffectSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct TrashImperiumSelection {
    pub(crate) from: PersonalZone,
    pub(crate) imperium: Imperium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ResolveSelection {
    ChooseOne { option_index: usize },
    DeployTroops { amount: u8 },
    DiscardImperium { imperium: Imperium },
    FactionImperiumToHand { imperium: Imperium },
    MakePersonalImperiumRow { imperium: Imperium },
    RetreatTroops { amount: u8 },
    TheVoice { location: usize },
    TrashImperium { selection: Option<TrashImperiumSelection> },
}
