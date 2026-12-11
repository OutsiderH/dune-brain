use crate::{
    err::PlayerNotFound,
    game::{
        contents::card_like::{AcquireCost, Imperium, Intrigue, IntrigueKind, PlacementRule, PrePlacementRule},
        state::{BaseGameState, CombatRewardRank, GameState, LocationToken, Player, TurnKind},
    },
};

pub mod condition;
pub mod effect;

use self::effect::{ComplexEffect, Effect, ResolveSelection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    PlayIntrigue(Intrigue),
    SendAgent {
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
    pub fn legal_actions(state: &GameState) -> Result<Box<[Self]>, PlayerNotFound> {
        let mut result = Vec::new();
        let turn = &state.turn;
        let Player::RegularPlayer(player) = state.player(turn.seat)? else {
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
                        let available_agents = player.available_agents;

                        let mut sources_with_board_agents = None;
                        for &imperium in &core.imperium_hand {
                            let mut move_board_agent = false;
                            let mut ignore_agent_icons = false;
                            let mut ignore_enemy_agents = false;
                            let mut ignore_influence_requirement = false;
                            let mut added_icons = Vec::new();
                            for rule in imperium.metadata().placement_rules {
                                let PlacementRule::Pre(modifier) = rule.modifier else {
                                    continue;
                                };
                                if !rule
                                    .condition
                                    .is_none_or(|condition| condition.evaluate_for(turn.seat, state, None))
                                {
                                    continue;
                                }
                                match modifier {
                                    PrePlacementRule::AddAgentIcons(icons) => added_icons.extend_from_slice(icons),
                                    PrePlacementRule::IgnoreAgentIcons => ignore_agent_icons = true,
                                    PrePlacementRule::IgnoreEnemyAgents => ignore_enemy_agents = true,
                                    PrePlacementRule::IgnoreInfluenceRequirement => ignore_influence_requirement = true,
                                    PrePlacementRule::MoveBoardAgent => move_board_agent = true,
                                }
                            }
                            let sources: &[Option<usize>] = if move_board_agent {
                                sources_with_board_agents.get_or_insert_with(|| {
                                    state
                                        .locations()
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, location)| location.tokens.contains(LocationToken::Agent(turn.seat)))
                                        .map(|(index, _)| Some(index))
                                        .chain((available_agents > 0).then_some(None))
                                        .collect::<Vec<_>>()
                                })
                            } else if available_agents > 0 {
                                &[None]
                            } else {
                                continue;
                            };
                            for (location_index, location) in state.locations().iter().enumerate() {
                                if location.tokens.contains_the_voice() {
                                    continue;
                                }
                                let metadata = location.metadata();
                                if !ignore_influence_requirement
                                    && let Some(requirement) = metadata.required_influence
                                    && state.faction(requirement.faction).influence(turn.seat)? < requirement.amount
                                {
                                    continue;
                                }
                                let same_location = Some(location_index);
                                let sources = if location.tokens.contains(LocationToken::Agent(turn.seat)) {
                                    if !move_board_agent {
                                        continue;
                                    }
                                    std::slice::from_ref(&same_location)
                                } else {
                                    sources
                                };
                                let requires_infiltration = !ignore_enemy_agents && location.tokens.contains_enemy_agent(turn.seat);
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
                                        && !Effect::can_resolve_all(costs, turn.seat, state, None)?
                                    {
                                        continue;
                                    }
                                    result.extend(sources.iter().map(|&from_location| Self::SendAgent {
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

        if Self::can_pass(state)? {
            result.push(Self::Pass);
        }

        Ok(result.into_boxed_slice())
    }

    pub fn make_action(self, _state: &mut GameState) {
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

    fn can_pass(state: &GameState) -> Result<bool, PlayerNotFound> {
        for pending in &state.turn.pending {
            let effect = pending.effect;
            if !matches!(effect, ComplexEffect::May { .. } | ComplexEffect::TrashImperium)
                && effect.can_resolve_for(state.turn.seat, state, pending.source)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
