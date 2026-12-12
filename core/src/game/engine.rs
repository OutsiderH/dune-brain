use crate::game::{
    AgentKind,
    contents::card_like::{AcquireCost, Imperium, Intrigue, IntrigueKind, PlacementRule, PrePlacementRule},
    state::{BaseGameState, CombatRewardRank, GameState, LocationToken, Player, TurnKind},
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
    Resolve {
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
            for &intrigue in &core.intrigue_hand {
                if !intrigue.metadata().kind.contains(&intrigue_kind) {
                    continue;
                }
                let action = Self::PlayIntrigue(intrigue);
                if result.contains(&action) {
                    continue;
                }
                result.push(action);
            }
        }

        match turn.kind {
            TurnKind::PlayerTurnBegin => {
                match &state.base_game {
                    BaseGameState::DuneImperium(_) => {
                        let available_agents = &core.available_agents;

                        let mut sources_with_board_agents: Option<Vec<(Option<usize>, AgentKind)>> = None;
                        for &imperium in &core.imperium_hand {
                            let mut move_board_agent = false;
                            let mut ignore_agent_icons = false;
                            let mut ignore_enemy_agents = false;
                            let mut ignore_self_agents = false;
                            let mut ignore_influence_requirement = false;
                            let mut added_icons = Vec::new();
                            for rule in imperium.metadata().placement_rules {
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
                                    PrePlacementRule::AddAgentIcons(icons) => added_icons.extend_from_slice(icons),
                                    PrePlacementRule::IgnoreAgentIcons => ignore_agent_icons = true,
                                    PrePlacementRule::IgnoreEnemyAgents => ignore_enemy_agents = true,
                                    PrePlacementRule::IgnoreSelfAgents => ignore_self_agents = true,
                                    PrePlacementRule::IgnoreInfluenceRequirement => ignore_influence_requirement = true,
                                    PrePlacementRule::MoveBoardAgent => move_board_agent = true,
                                }
                            }
                            let sources: Vec<(Option<usize>, AgentKind)> = if move_board_agent {
                                sources_with_board_agents
                                    .get_or_insert_with(|| {
                                        state
                                            .locations()
                                            .iter()
                                            .enumerate()
                                            .flat_map(|(index, location)| {
                                                location.tokens.iter().filter_map(move |token| match token {
                                                    LocationToken::Agent { seat, kind } if *seat == turn.seat => {
                                                        Some((Some(index), *kind))
                                                    }
                                                    _ => None,
                                                })
                                            })
                                            .chain(available_agents.iter().copied().map(|kind| (None, kind)))
                                            .collect::<Vec<_>>()
                                    })
                                    .clone()
                            } else if !available_agents.is_empty() {
                                available_agents.iter().copied().map(|kind| (None, kind)).collect()
                            } else {
                                continue;
                            };
                            for (location_index, location) in state.locations().iter().enumerate() {
                                let metadata = location.metadata();
                                if !ignore_influence_requirement
                                    && let Some(requirement) = metadata.required_influence
                                    && state.faction(requirement.faction).influence(turn.seat).unwrap() < requirement.amount
                                {
                                    continue;
                                }
                                let has_self_agent = location
                                    .tokens
                                    .iter()
                                    .any(|token| matches!(token, LocationToken::Agent { seat, .. } if *seat == turn.seat));
                                if has_self_agent && !ignore_self_agents {
                                    continue;
                                }
                                let sources = sources.clone();
                                let requires_infiltration = !ignore_enemy_agents
                                    && location
                                        .tokens
                                        .iter()
                                        .any(|token| matches!(token, LocationToken::Agent { seat, .. } if *seat != turn.seat));
                                if requires_infiltration || !ignore_agent_icons {
                                    let agent_icon = metadata.agent_icon;
                                    if !imperium.metadata().agent_icons.iter().chain(&added_icons).any(|&icon| {
                                        if requires_infiltration {
                                            icon == agent_icon.infiltration_icon()
                                        } else {
                                            icon.base_icon() == agent_icon
                                        }
                                    }) {
                                        continue;
                                    }
                                }
                                for (option_index, option) in metadata.entry_options.iter().enumerate() {
                                    if let Some(costs) = option.costs
                                        && !Effect::can_resolve_all_for(costs, turn.seat, state, None).unwrap()
                                    {
                                        continue;
                                    }
                                    result.extend(sources.iter().map(|&(from_location, agent_kind)| Self::SendAgent {
                                        agent_kind,
                                        imperium,
                                        from_location,
                                        to_location: location_index,
                                        entry_option: option_index,
                                        use_spy_from: None,
                                    }));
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
                for &imperium in &state.imperium_row {
                    let Some(AcquireCost::Persuasion(cost)) = imperium.metadata().acquire_cost else {
                        debug_unreachable!("Imperium Row cards must have a persuasion cost");
                    };
                    if cost > remaining_persuasion {
                        continue;
                    }
                    let action = Self::AcquireImperium(imperium);
                    if !result.contains(&action) {
                        result.push(action);
                    }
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

        if Self::can_pass(state) {
            result.push(Self::Pass);
        }

        result.into_boxed_slice()
    }

    pub(crate) fn make_action(self, _state: &mut GameState) {
        match self {
            Self::PlayIntrigue(_) => {
                todo!("on intrigue effect implemented")
            }
            Self::SendAgent { .. } => {}
            Self::Reveal => {}
            Self::AcquireImperium(_) => {}
            Self::Resolve { .. } => {}
            Self::Pass => {}
        }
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
