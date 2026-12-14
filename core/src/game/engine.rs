use smallvec::SmallVec;

use crate::{
    err::IllegalAction,
    game::{
        AgentIcon, AgentKind, PersonalZone,
        contents::card_like::{AcquireCost, Imperium, Intrigue, IntrigueKind, PlacementRule, PrePlacementRule},
        state::{BaseGameState, CombatRewardRank, GameState, LocationToken, Player, TurnKind},
    },
};

pub(crate) mod condition;
pub(crate) mod effect;

use self::effect::{ComplexEffect, Effect, ResolveSelection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    PlayIntrigue(Intrigue),
    SendAgent {
        agent_kind: AgentKind,
        imperium: Imperium,
        from_location: Option<usize>,
        to_location: usize,
        entry_option: usize,
        use_spy_from: Option<usize>,
    },
    Reveal,
    AcquireImperium(Imperium),
    ResolveEffect {
        pending_index: usize,
        selection: Option<ResolveSelection>,
    },
    Pass,
}

impl Action {
    pub(crate) fn legal_actions(state: &GameState) -> Box<[Self]> {
        let mut result = Vec::new();
        let turn = &state.turn;
        let Player::RegularPlayer(player) = state.player(turn.seat).unwrap() else {
            todo!("commander actions are not implemented")
        };
        let core = &player.core;

        let intrigue_kind = match turn.kind {
            TurnKind::PlayerTurnBegin | TurnKind::AgentTurn { .. } | TurnKind::RevealTurn => Some(IntrigueKind::Plot),
            TurnKind::PlayCombatIntrigue => Some(IntrigueKind::Combat),
            TurnKind::CombatReward {
                rank: CombatRewardRank::First,
            } => Some(IntrigueKind::CombatWin),
            TurnKind::CombatReward { .. } | TurnKind::OpponentResolution { .. } => None,
        };

        if let Some(intrigue_kind) = intrigue_kind {
            for (index, &intrigue) in core.intrigue_hand.iter().enumerate() {
                if !intrigue.metadata().kind.contains(&intrigue_kind) || core.intrigue_hand[..index].contains(&intrigue) {
                    continue;
                }
                result.push(Self::PlayIntrigue(intrigue));
            }
        }

        match turn.kind {
            TurnKind::PlayerTurnBegin => {
                match &state.base_game {
                    BaseGameState::DuneImperium(_) => {
                        let available_agents = &core.available_agents;

                        let locations = state.locations();
                        let mut board_agents: Option<SmallVec<[(usize, AgentKind); 4]>> = None;
                        let mut occupancy: Option<SmallVec<[(bool, bool); 32]>> = None;
                        for (imperium_index, imperium) in core.imperiums_in(PersonalZone::Hand).enumerate() {
                            if core
                                .imperiums_in(PersonalZone::Hand)
                                .take(imperium_index)
                                .any(|card| card == imperium)
                            {
                                continue;
                            }
                            let metadata = imperium.metadata();
                            let mut move_board_agent = false;
                            let mut ignore_agent_icons = false;
                            let mut ignore_enemy_agents = false;
                            let mut ignore_self_agents = false;
                            let mut ignore_influence_requirement = false;
                            let mut base_icons = 0u16;
                            let mut exact_icons = 0u16;
                            let mut add_icon = |icon: AgentIcon| {
                                base_icons |= 1u16 << icon.base_icon() as u8;
                                exact_icons |= 1u16 << icon as u8;
                            };
                            for &icon in metadata.agent_icons {
                                add_icon(icon);
                            }
                            for rule in metadata.placement_rules {
                                let PlacementRule::Pre(modifier) = rule.modifier else {
                                    continue;
                                };
                                if !rule
                                    .condition
                                    .is_none_or(|condition| condition.evaluate_for(turn.seat, state, None).unwrap())
                                {
                                    continue;
                                }
                                match modifier {
                                    PrePlacementRule::AddAgentIcons(icons) => {
                                        for &icon in icons {
                                            add_icon(icon);
                                        }
                                    }
                                    PrePlacementRule::IgnoreAgentIcons => ignore_agent_icons = true,
                                    PrePlacementRule::IgnoreEnemyAgents => ignore_enemy_agents = true,
                                    PrePlacementRule::IgnoreSelfAgents => ignore_self_agents = true,
                                    PrePlacementRule::IgnoreInfluenceRequirement => ignore_influence_requirement = true,
                                    PrePlacementRule::MoveBoardAgent => move_board_agent = true,
                                }
                            }
                            let movable_agents: &[(usize, AgentKind)] = if move_board_agent {
                                board_agents
                                    .get_or_insert_with(|| {
                                        locations
                                            .iter()
                                            .enumerate()
                                            .flat_map(|(index, location)| {
                                                location.tokens.iter().filter_map(move |token| match token {
                                                    LocationToken::Agent { seat, kind } if *seat == turn.seat => Some((index, *kind)),
                                                    _ => None,
                                                })
                                            })
                                            .collect()
                                    })
                                    .as_slice()
                            } else if !available_agents.is_empty() {
                                &[]
                            } else {
                                continue;
                            };
                            let occupancy = occupancy.get_or_insert_with(|| {
                                locations
                                    .iter()
                                    .map(|location| {
                                        let mut has_self_agent = false;
                                        let mut has_enemy_agent = false;
                                        for LocationToken::Agent { seat, .. } in &location.tokens {
                                            has_self_agent |= *seat == turn.seat;
                                            has_enemy_agent |= *seat != turn.seat;
                                        }
                                        (has_self_agent, has_enemy_agent)
                                    })
                                    .collect()
                            });
                            for (location_index, location) in locations.iter().enumerate() {
                                let metadata = location.metadata();
                                if !ignore_influence_requirement
                                    && let Some(requirement) = metadata.required_influence
                                    && state.faction(requirement.faction).influence(turn.seat).unwrap() < requirement.amount
                                {
                                    continue;
                                }
                                let (has_self_agent, has_enemy_agent) = occupancy[location_index];
                                if has_self_agent && !ignore_self_agents {
                                    continue;
                                }
                                let requires_infiltration = !ignore_enemy_agents && has_enemy_agent;
                                if requires_infiltration || !ignore_agent_icons {
                                    let (icons, required_icon) = if requires_infiltration {
                                        (exact_icons, metadata.agent_icon.infiltration_icon())
                                    } else {
                                        (base_icons, metadata.agent_icon)
                                    };
                                    if icons & (1u16 << required_icon as u8) == 0 {
                                        continue;
                                    }
                                }
                                for (option_index, option) in metadata.entry_options.iter().enumerate() {
                                    if let Some(costs) = option.costs
                                        && !Effect::can_resolve_all_for(costs, turn.seat, state, None).unwrap()
                                    {
                                        continue;
                                    }
                                    result.extend(
                                        movable_agents
                                            .iter()
                                            .map(|&(index, kind)| (Some(index), kind))
                                            .chain(available_agents.iter().copied().map(|kind| (None, kind)))
                                            .map(|(from_location, agent_kind)| Self::SendAgent {
                                                agent_kind,
                                                imperium,
                                                from_location,
                                                to_location: location_index,
                                                entry_option: option_index,
                                                use_spy_from: None,
                                            }),
                                    );
                                }
                            }
                        }
                    }
                    BaseGameState::DuneImperiumUprising(_) => todo!(),
                }
                result.push(Self::Reveal);
            }
            TurnKind::RevealTurn => {
                let remaining_persuasion = core.persuasion.saturating_sub(core.persuasion_spent);
                for (index, &imperium) in state.imperium_row.iter().enumerate() {
                    if state.imperium_row[..index].contains(&imperium) {
                        continue;
                    }
                    let Some(AcquireCost::Persuasion(cost)) = imperium.metadata().acquire_cost else {
                        debug_unreachable!("Imperium Row cards must have a persuasion cost");
                    };
                    if cost > remaining_persuasion {
                        continue;
                    }
                    result.push(Self::AcquireImperium(imperium));
                }
                match &state.base_game {
                    BaseGameState::DuneImperium(base_game) => {
                        for (imperium, remaining) in [
                            (Imperium::IdReserve1, base_game.remaining_arrakis_liaison),
                            (Imperium::IdReserve3, base_game.remaining_the_spice_must_flow),
                        ] {
                            if remaining == 0 {
                                continue;
                            }
                            let Some(AcquireCost::Persuasion(cost)) = imperium.metadata().acquire_cost else {
                                debug_unreachable!("Purchasable reserve cards must have a persuasion cost");
                            };
                            if cost <= remaining_persuasion {
                                result.push(Self::AcquireImperium(imperium));
                            }
                        }
                    }
                    BaseGameState::DuneImperiumUprising(_) => todo!(),
                }
                if let Some(_immortality) = &state.immortality_main {
                    todo!()
                }
            }
            _ => (),
        }

        if let Some(pending) = turn.pending.last() {
            for (pending_index, entry) in pending.iter().enumerate() {
                let source = Some(entry.source);
                if pending[..pending_index].contains(entry) || !entry.effect.can_resolve_for(turn.seat, state, source).unwrap() {
                    continue;
                }

                if let ComplexEffect::Selectional(effect) = entry.effect {
                    let selections = effect.legal_selections_for(turn.seat, state, source).unwrap();
                    result.extend(selections.iter().copied().map(|selection| Self::ResolveEffect {
                        pending_index,
                        selection: Some(selection),
                    }));
                } else {
                    result.push(Self::ResolveEffect {
                        pending_index,
                        selection: None,
                    });
                }
            }
        }

        if Self::can_pass(state) {
            result.push(Self::Pass);
        }

        result.into_boxed_slice()
    }

    pub(crate) fn make_action(self, state: &mut GameState) -> Result<(), IllegalAction> {
        match self {
            Self::PlayIntrigue(_) => {
                todo!("on intrigue effect implemented")
            }
            Self::SendAgent { .. } => {
                if state.turn.kind != TurnKind::PlayerTurnBegin {
                    return Err(IllegalAction { action: self });
                }
            }
            Self::Reveal => {}
            Self::AcquireImperium(_) => {}
            Self::ResolveEffect { .. } => {}
            Self::Pass => {}
        }
        Ok(())
    }

    fn can_pass(state: &GameState) -> bool {
        if state.turn.pending.len() != 1 {
            return false;
        }
        for pending in state.turn.pending.last().into_iter().flatten() {
            let effect = pending.effect;
            if !matches!(effect, ComplexEffect::May { .. })
                && effect.can_resolve_for(state.turn.seat, state, Some(pending.source)).unwrap()
            {
                return false;
            }
        }
        true
    }
}
