use std::num::NonZeroI8;

use smallvec::SmallVec;

use crate::err::{EffectResolveFailed, PlayerNotFound};
use crate::game::{
    AgentKind, Faction, PersonalZone, Phase, PlayerSeat,
    contents::{
        card_like::{Conflict, Imperium, Intrigue, Leader, PostPlacementRule},
        faction::{FactionMetadata, MAX_INFLUENCE},
        location::LocationMetadata,
    },
    engine::effect::{Effect, PendingEffect},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct GameState {
    pub(crate) round: u8,
    pub(crate) phase: Option<Phase>,
    pub(crate) first_player_token: PlayerSeat,
    pub(crate) revealed_conflict: Option<Conflict>,
    pub(crate) imperium_row: [Imperium; 5],
    pub(crate) imperium_deck: Vec<Imperium>,
    pub(crate) intrigue_deck: Vec<Intrigue>,

    players: [Option<Player>; 4],
    factions: [FactionState; 4],
    locations: Vec<LocationState>,

    pub(crate) turn: TurnState,
    pub(crate) base_game: BaseGameState,
    pub(crate) tech_board: Option<TechBoardState>,
    pub(crate) immortality_main: Option<ImmortalityMainState>,
    pub(crate) immortality_family_atomic: Option<ImmortalityFamilyAtomicState>,
    pub(crate) uprising_choam_module: Option<UprisingChoamModuleState>,
    pub(crate) uprising_six_players: Option<UprisingSixPlayersState>,
    pub(crate) bloodlines_main: Option<BloodlinesMainState>,
    pub(crate) conspiracy_main: Option<ConspiracyMainState>,
    pub(crate) conspiracy_stoneburner: Option<ConspiracyStoneburnerState>,
    pub(crate) conspiracy_imperial_edict: Option<ConspiracyImperialEdictState>,
    pub(crate) conspiracy_overthrow: Option<ConspiracyOverthrowState>,
}

impl GameState {
    pub(crate) fn player(&self, seat: PlayerSeat) -> Result<&Player, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 | PlayerSeat::Player2 | PlayerSeat::Player3 | PlayerSeat::Player4 => {
                self.players[seat as usize].as_ref()
            }
            PlayerSeat::SixPlayersMuadDib | PlayerSeat::SixPlayersShaddam => self
                .uprising_six_players
                .as_ref()
                .map(|state| &state.commanders[seat as usize - PlayerSeat::SixPlayersMuadDib as usize]),
        }
        .ok_or(PlayerNotFound { seat })
    }

    pub(crate) fn player_mut(&mut self, seat: PlayerSeat) -> Result<&mut Player, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 | PlayerSeat::Player2 | PlayerSeat::Player3 | PlayerSeat::Player4 => {
                self.players[seat as usize].as_mut()
            }
            PlayerSeat::SixPlayersMuadDib | PlayerSeat::SixPlayersShaddam => self
                .uprising_six_players
                .as_mut()
                .map(|state| &mut state.commanders[seat as usize - PlayerSeat::SixPlayersMuadDib as usize]),
        }
        .ok_or(PlayerNotFound { seat })
    }

    pub(crate) fn players(&self) -> impl Iterator<Item = &Player> {
        PlayerSeat::BY_INDEX.into_iter().filter_map(|seat| self.player(seat).ok())
    }

    pub(crate) fn opponents_seat_clockwise(&self, from_seat: PlayerSeat) -> impl Iterator<Item = PlayerSeat> {
        use PlayerSeat::*;

        const STANDARD: &[PlayerSeat] = &[
            Player1, Player2, Player3, Player4,
        ];
        const SIX_PLAYERS: &[PlayerSeat] = &[
            SixPlayersMuadDib,
            Player1,
            Player2,
            SixPlayersShaddam,
            Player3,
            Player4,
        ];

        let (order, step) = if self.uprising_six_players.is_some() {
            (SIX_PLAYERS, 2)
        } else {
            (STANDARD, 1)
        };
        order
            .iter()
            .position(|&seat| seat == from_seat)
            .into_iter()
            .flat_map(move |start| order.iter().copied().cycle().skip(start + 1).take(order.len() - 1).step_by(step))
            .filter(|&seat| self.player(seat).is_ok())
    }

    pub(crate) fn faction(&self, faction: Faction) -> &FactionState {
        &self.factions[faction as usize]
    }

    pub(crate) fn faction_mut(&mut self, faction: Faction) -> &mut FactionState {
        &mut self.factions[faction as usize]
    }

    pub(crate) fn location(&self, metadata: &LocationMetadata) -> Option<&LocationState> {
        self.locations().iter().find(|location| location.metadata() == metadata)
    }

    pub(crate) fn locations(&self) -> &[LocationState] {
        &self.locations
    }

    pub(crate) fn board_agents(&self, seat: PlayerSeat) -> impl Iterator<Item = (usize, AgentKind)> {
        self.locations().iter().enumerate().flat_map(move |(index, location)| {
            location.tokens.iter().filter_map(move |token| match token {
                LocationToken::Agent { seat: owner, kind } if *owner == seat => Some((index, *kind)),
                _ => None,
            })
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct TurnState {
    pub(crate) seat: PlayerSeat,
    pub(crate) kind: TurnKind,
    pub(crate) pending: SmallVec<[Vec<PendingEffect>; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum BaseGameState {
    DuneImperium(DuneImperiumState),
    DuneImperiumUprising(DuneImperiumUprisingState),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumState {
    pub(crate) mentat_ownership: Option<PlayerSeat>,

    pub(crate) remaining_foldspace: u8,
    pub(crate) remaining_arrakis_liaison: u8,
    pub(crate) remaining_the_spice_must_flow: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumUprisingState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum TechBoardState {
    RiseOfIxMain(RiseOfIxMainState),
    BloodlinesIxianEmbassy(BloodlinesIxianEmbassyState),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RiseOfIxMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BloodlinesIxianEmbassyState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ImmortalityMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ImmortalityFamilyAtomicState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct UprisingChoamModuleState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct UprisingSixPlayersState {
    commanders: [Player; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BloodlinesMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyStoneburnerState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyImperialEdictState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyOverthrowState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum TurnKind {
    PlayerTurnBegin,
    AgentTurn {
        agent_kind: AgentKind,
        location: usize,
        post_placement_rules: Box<[PostPlacementRule]>,
    },
    RevealTurn,
    PlayCombatIntrigue,
    CombatReward {
        rank: CombatRewardRank,
    },
    OpponentResolution {
        parent: Box<TurnState>,
        trigger: PendingEffect,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CombatRewardRank {
    First,
    Second,
    Third,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Player {
    RegularPlayer(RegularPlayer),
    CommanderPlayer(CommanderPlayer),
}

impl Player {
    pub(crate) fn core(&self) -> &PlayerCore {
        match self {
            Self::RegularPlayer(player) => &player.core,
            Self::CommanderPlayer(player) => &player.core,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RegularPlayer {
    pub(crate) core: PlayerCore,

    pub(crate) troops_in_supply: u8,
    pub(crate) troops_in_garrison: u8,
    pub(crate) troops_in_conflict: u8,

    pub(crate) extra_strength: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CommanderPlayer {
    pub(crate) core: PlayerCore,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct PlayerCore {
    pub(crate) leader: Leader,
    pub(crate) extra_vp: u8,
    pub(crate) high_council: bool,
    pub(crate) sword_master: bool,
    pub(crate) available_agents: Vec<AgentKind>,

    pub(crate) spice: u8,
    pub(crate) water: u8,
    pub(crate) solari: u8,

    imperium_deck: Vec<Imperium>,
    imperium_hand: Vec<Imperium>,
    in_play: Vec<InPlayImperium>,
    discard: Vec<Imperium>,

    pub(crate) intrigue_hand: Vec<Intrigue>,

    pub(crate) personal_imperium_row: Vec<Imperium>,

    pub(crate) persuasion: u8,
    pub(crate) persuasion_spent: u8,

    per_game_persistent_effects: Vec<Effect>,
    per_round_persistent_effects: Vec<Effect>,
    per_turn_persistent_effects: Vec<Effect>,
}

impl PlayerCore {
    pub(crate) fn imperiums_in(&self, zone: PersonalZone) -> impl Iterator<Item = Imperium> {
        let (cards, in_play): (&[Imperium], &[InPlayImperium]) = match zone {
            PersonalZone::Deck => (&self.imperium_deck, &[]),
            PersonalZone::Discard => (&self.discard, &[]),
            PersonalZone::Hand => (&self.imperium_hand, &[]),
            PersonalZone::InPlay => (&[], &self.in_play),
        };
        cards.iter().copied().chain(in_play.iter().map(|card| card.imperium))
    }

    pub(crate) fn persistent_effects(&self) -> impl Iterator<Item = &Effect> {
        self.per_game_persistent_effects
            .iter()
            .chain(&self.per_round_persistent_effects)
            .chain(&self.per_turn_persistent_effects)
            .chain(self.in_play.iter().flat_map(|card| card.persistent_effects.iter().flatten()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct InPlayImperium {
    imperium: Imperium,
    persistent_effects: Option<Vec<Effect>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct FactionState {
    metadata: &'static FactionMetadata,
    influence_track: [Option<u8>; 4],
    pub(crate) alliance_token: Option<PlayerSeat>,
}

impl FactionState {
    pub(crate) const fn metadata(&self) -> &'static FactionMetadata {
        self.metadata
    }

    pub(crate) fn influence(&self, seat: PlayerSeat) -> Result<u8, PlayerNotFound> {
        self.influence_track
            .get(seat as usize)
            .copied()
            .flatten()
            .ok_or(PlayerNotFound { seat })
    }

    pub(crate) fn can_adjust_influence(&self, seat: PlayerSeat, amount: NonZeroI8) -> Result<bool, PlayerNotFound> {
        let current = self.influence(seat)?;
        Ok(if amount.get() < 0 {
            current >= amount.get().unsigned_abs()
        } else {
            current < MAX_INFLUENCE
        })
    }

    pub(crate) fn adjust_influence(
        &mut self,
        seat: PlayerSeat,
        amount: NonZeroI8,
    ) -> Result<Box<[Effect]>, EffectResolveFailed> {
        let influence = self
            .influence_track
            .get_mut(seat as usize)
            .and_then(Option::as_mut)
            .ok_or(EffectResolveFailed {
                msg: "no influence track entry for the requested seat",
            })?;
        if amount.get() < 0 {
            *influence = influence.checked_sub(amount.get().unsigned_abs()).ok_or(EffectResolveFailed {
                msg: "influence cannot be adjusted by the requested amount",
            })?;
            return Ok(Box::default());
        }
        if *influence == MAX_INFLUENCE {
            return Err(EffectResolveFailed {
                msg: "influence cannot be adjusted by the requested amount",
            });
        }

        let next = influence.saturating_add(amount.get().unsigned_abs()).min(MAX_INFLUENCE);
        let rewards = self.metadata.influence_rewards[usize::from(*influence)..usize::from(next)]
            .iter()
            .flat_map(|effects| effects.iter().cloned())
            .collect();
        *influence = next;
        Ok(rewards)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct LocationState {
    metadata: &'static LocationMetadata,
    pub(crate) tokens: Vec<LocationToken>,
    pub(crate) extra_spice: u8,
    pub(crate) controller: Option<PlayerSeat>,
    visited_by: [bool; PlayerSeat::BY_INDEX.len()],
}

impl LocationState {
    pub(crate) const fn metadata(&self) -> &'static LocationMetadata {
        self.metadata
    }

    pub(crate) fn agent_occupancy(&self, seat: PlayerSeat) -> (bool, bool) {
        let mut has_self_agent = false;
        let mut has_enemy_agent = false;
        for LocationToken::Agent { seat: owner, .. } in &self.tokens {
            has_self_agent |= *owner == seat;
            has_enemy_agent |= *owner != seat;
        }
        (has_self_agent, has_enemy_agent)
    }

    pub(crate) fn has_visited(&self, seat: PlayerSeat) -> bool {
        self.visited_by[seat as usize]
    }

    pub(crate) fn record_visit(&mut self, seat: PlayerSeat) {
        self.visited_by[seat as usize] = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LocationToken {
    Agent { seat: PlayerSeat, kind: AgentKind },
}
