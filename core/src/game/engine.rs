use crate::{
    analysis::world::World,
    err::PlayerNotFound,
    game::{
        PersonalZone,
        contents::card_like::{AcquireCost, Imperium, Intrigue, IntrigueKind, PrePlacementRule},
        info::{BaseGameInfo, CombatRewardRank, LocationToken, PublicInfo, TurnKind},
    },
};

pub mod condition;
pub mod effect;

use self::effect::{ComplexEffect, ResolveSelection};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    PlayIntrigue(Intrigue),
    SendAgent {
        imperium: Imperium,
        from_location: Option<usize>,
        to_location: usize,
        entry_option: usize,
        gather_intelligence_from: Option<usize>,
    },
    Reveal,
    AcquireImperium(Imperium),
    Resolve {
        pending_index: usize,
        selection: Option<ResolveSelection>,
    },
    Pass,
}

pub fn legal_actions(info: &PublicInfo, world: &World) -> Result<impl Iterator<Item = Action>, PlayerNotFound> {
    let mut result = Vec::new();
    let turn = &info.turn;

    let intrigue_kind = match turn.kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn { .. } | TurnKind::RevealTurn => Some(IntrigueKind::Plot),
        TurnKind::PlayCombatIntrigue => Some(IntrigueKind::Combat),
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => Some(IntrigueKind::CombatWin),
        TurnKind::CombatReward { .. } | TurnKind::OpponentEffects { .. } => None,
    };

    if let Some(intrigue_kind) = intrigue_kind {
        for &intrigue in &world.player(turn.player)?.intrigue_hand {
            if !intrigue.metadata().kind.contains(&intrigue_kind) {
                continue;
            }
            let action = Action::PlayIntrigue(intrigue);
            if result.contains(&action) {
                continue;
            }
            result.push(action);
        }
    }

    match turn.kind {
        TurnKind::PlayerTurnBegin => {
            match &info.base_game {
                BaseGameInfo::DuneImperium(_) => {
                    let available_agents = info.core.player(turn.player)?.available_agents;
                    let mut sources_with_board_agents = None;
                    for &imperium in &world.player(turn.player)?.imperium_hand {
                        let mut move_board_agent = false;
                        let mut ignore_agent_icons = false;
                        let mut ignore_enemy_agents = false;
                        let mut ignore_influence_requirement = false;
                        let mut added_icons = Vec::new();
                        for rule in imperium.metadata().pre_placement {
                            if !rule
                                .condition
                                .is_none_or(|condition| condition.evaluate_for(turn.player, info, None))
                            {
                                continue;
                            }
                            match rule.modifier {
                                PrePlacementRule::AddAgentIcons(icons) => added_icons.extend_from_slice(icons),
                                PrePlacementRule::IgnoreAgentIcons => ignore_agent_icons = true,
                                PrePlacementRule::IgnoreEnemyAgents => ignore_enemy_agents = true,
                                PrePlacementRule::IgnoreInfluenceRequirement => ignore_influence_requirement = true,
                                PrePlacementRule::MoveBoardAgent => move_board_agent = true,
                            }
                        }
                        let sources: &[Option<usize>] = if move_board_agent {
                            sources_with_board_agents.get_or_insert_with(|| {
                                info.core
                                    .locations()
                                    .enumerate()
                                    .filter(|(_, location)| location.tokens.contains(LocationToken::Agent(turn.player)))
                                    .map(|(index, _)| Some(index))
                                    .chain((available_agents > 0).then_some(None))
                                    .collect::<Vec<_>>()
                            })
                        } else if available_agents > 0 {
                            &[None]
                        } else {
                            continue;
                        };
                        for (location_index, location) in info.core.locations().enumerate() {
                            if location.tokens.contains_the_voice() {
                                continue;
                            }
                            if !ignore_influence_requirement
                                && let Some(requirement) = location.metadata.required_influence
                                && info.core.faction(requirement.faction).influence(turn.player)? < requirement.amount
                            {
                                continue;
                            }
                            let same_location = Some(location_index);
                            let sources = if location.tokens.contains(LocationToken::Agent(turn.player)) {
                                if !move_board_agent {
                                    continue;
                                }
                                std::slice::from_ref(&same_location)
                            } else {
                                sources
                            };
                            let requires_infiltration = !ignore_enemy_agents && location.tokens.contains_enemy_agent(turn.player);
                            if requires_infiltration || !ignore_agent_icons {
                                if !imperium.metadata().agent_icons.iter().chain(&added_icons).any(|&icon| {
                                    if requires_infiltration {
                                        icon == location.metadata.agent_icon.infiltration_icon()
                                    } else {
                                        icon.base_icon() == location.metadata.agent_icon
                                    }
                                }) {
                                    continue;
                                }
                            }
                            for (option_index, option) in location.metadata.entry_options.iter().enumerate() {
                                if option
                                    .costs
                                    .is_none_or(|costs| costs.iter().all(|cost| cost.can_resolve_for(turn.player, info, world, None)))
                                {
                                    result.extend(sources.iter().map(|&from_location| Action::SendAgent {
                                        imperium,
                                        from_location,
                                        to_location: location_index,
                                        entry_option: option_index,
                                        gather_intelligence_from: None,
                                    }));
                                }
                            }
                        }
                    }
                }
                BaseGameInfo::DuneImperiumUprising(_) => todo!(),
            }
            result.push(Action::Reveal);
        }
        TurnKind::RevealTurn => {
            let player = info.core.player(turn.player)?;
            let remaining_persuasion = player.persuasion.saturating_sub(player.persuasion_spent);
            for &imperium in &info.core.imperium_row {
                let Some(AcquireCost::Persuasion(cost)) = imperium.metadata().acquire_cost else {
                    debug_unreachable!("Imperium Row cards must have a persuasion cost");
                };
                if cost > remaining_persuasion {
                    continue;
                }
                let action = Action::AcquireImperium(imperium);
                if !result.contains(&action) {
                    result.push(action);
                }
            }
            match &info.base_game {
                BaseGameInfo::DuneImperium(base_game) => {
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
                            result.push(Action::AcquireImperium(imperium));
                        }
                    }
                }
                BaseGameInfo::DuneImperiumUprising(_) => todo!(),
            }
            if let Some(_immortality) = &info.immortality_main {
                todo!()
            }
        }
        _ => (),
    }

    for (pending_index, pending) in turn.pending.iter().enumerate() {
        match pending.effect {
            ComplexEffect::ChooseOne(options) => {
                for (option_index, option) in options.iter().enumerate() {
                    if option.can_resolve_for(turn.player, info, world, pending.source) {
                        result.push(Action::Resolve {
                            pending_index,
                            selection: Some(ResolveSelection::ChooseOne { option_index }),
                        });
                    }
                }
            }
            ComplexEffect::TrashImperium => {
                let player = info.core.player(turn.player)?;
                let hand = &world.player(turn.player)?.imperium_hand;
                for (from, cards) in [
                    (PersonalZone::Hand, hand),
                    (PersonalZone::InPlay, &player.in_play),
                    (PersonalZone::Discard, &player.discard),
                ] {
                    for (index, &imperium) in cards.iter().enumerate() {
                        if !cards[..index].contains(&imperium) {
                            result.push(Action::Resolve {
                                pending_index,
                                selection: Some(ResolveSelection::TrashImperium { from, imperium }),
                            });
                        }
                    }
                }
            }
            effect if effect.can_resolve_for(turn.player, info, world, pending.source) => {
                result.push(Action::Resolve {
                    pending_index,
                    selection: None,
                });
            }
            _ => {}
        }
    }

    if can_pass(info, world) {
        result.push(Action::Pass);
    }

    Ok(result.into_iter())
}

pub fn make_action(_info: &mut PublicInfo, _world: &mut World, action: Action) {
    match action {
        Action::PlayIntrigue(_) => {}
        Action::SendAgent { .. } => {}
        Action::Reveal => {}
        Action::AcquireImperium(_) => {}
        Action::Resolve { .. } => {}
        Action::Pass => {}
    }
}

fn can_pass(info: &PublicInfo, world: &World) -> bool {
    info.turn.pending.iter().all(|pending| {
        let effect = pending.effect;
        matches!(effect, ComplexEffect::May { .. } | ComplexEffect::TrashImperium)
            || !effect.can_resolve_for(info.turn.player, info, world, pending.source)
    })
}
