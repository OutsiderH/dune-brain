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

#[derive(Debug, Clone, PartialEq, Eq)]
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
    Resolve {
        effect: &'static ComplexEffect,
        selection: Option<ResolveSelection>,
    },
    AcquireImperium(Imperium),
    Pass,
}

pub fn legal_actions(info: &PublicInfo, world: &World) -> Result<Vec<Action>, PlayerNotFound> {
    let mut result = Vec::new();
    let turn = &info.turn;

    let intrigue_kind = match turn.kind {
        TurnKind::PlayerTurnBegin | TurnKind::AgentTurn | TurnKind::RevealTurn => Some(IntrigueKind::Plot),
        TurnKind::PlayCombatIntrigue => Some(IntrigueKind::Combat),
        TurnKind::CombatReward {
            rank: CombatRewardRank::First,
        } => Some(IntrigueKind::CombatWin),
        TurnKind::CombatReward { .. } => None,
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
                            if !rule.condition.is_none_or(|condition| condition.evaluate(info, world)) {
                                continue;
                            }
                            match rule.modifier {
                                PrePlacementRule::IgnoreAgentIcons => ignore_agent_icons = true,
                                PrePlacementRule::IgnoreEnemyAgents => ignore_enemy_agents = true,
                                PrePlacementRule::IgnoreInfluenceRequirement => ignore_influence_requirement = true,
                                PrePlacementRule::AddAgentIcons(icons) => added_icons.extend_from_slice(icons),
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
                                    .is_none_or(|costs| costs.iter().all(|cost| cost.can_resolve(info, world)))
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
        TurnKind::RevealTurn if !info.core.imperium_row.is_empty() => {
            let player = info.core.player(turn.player)?;
            let remaining_persuasion = player.persuasion.saturating_sub(player.persuasion_spent);
            for &card in &info.core.imperium_row {
                let Some(AcquireCost::Persuasion(cost)) = card.metadata().acquire_cost else {
                    unreachable!("Imperium Row cards must have a persuasion cost");
                };
                if cost > remaining_persuasion {
                    continue;
                }
                let action = Action::AcquireImperium(card);
                if !result.contains(&action) {
                    result.push(action);
                }
            }
            if let Some(_immortality) = &info.immortality_main {
                todo!()
            }
        }
        _ => (),
    }

    for &effect in &turn.pending {
        match effect {
            ComplexEffect::ChooseOne(options) => {
                for (option_index, option) in options.iter().enumerate() {
                    if option.can_resolve(info, world) {
                        result.push(Action::Resolve {
                            effect,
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
                                effect,
                                selection: Some(ResolveSelection::TrashImperium { from, imperium }),
                            });
                        }
                    }
                }
            }
            _ if effect.can_resolve(info, world) => {
                result.push(Action::Resolve { effect, selection: None });
            }
            _ => {}
        }
    }

    if turn
        .pending
        .iter()
        .all(|effect| matches!(effect, ComplexEffect::May { .. }) || !effect.can_resolve(info, world))
    {
        result.push(Action::Pass);
    }

    Ok(result)
}

pub fn make_action(_info: &PublicInfo, _world: &World) -> (PublicInfo, World) {
    todo!()
}
