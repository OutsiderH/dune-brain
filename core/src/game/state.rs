use std::{fmt, num::NonZeroI8};

use crate::err::{EffectResolveFailed, PlayerNotFound};
use crate::game::{
    Faction, Phase, PlayerSeat,
    contents::{
        card_like::{Conflict, Imperium, Intrigue, Leader, PostPlacementRule},
        faction::{FactionMetadata, MAX_INFLUENCE},
        location::LocationMetadata,
    },
    engine::effect::{Effect, PendingEffect},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameState {
    pub round: u8,
    pub phase: Option<Phase>,
    pub first_player_token: PlayerSeat,
    pub revealed_conflict: Option<Conflict>,
    pub imperium_row: [Imperium; 5],
    pub imperium_deck: Vec<Imperium>,
    pub intrigue_deck: Vec<Intrigue>,

    pub turn: TurnState,
    pub base_game: BaseGameState,
    pub tech_board: Option<TechBoardState>,
    pub immortality_main: Option<ImmortalityMainState>,
    pub immortality_family_atomic: Option<ImmortalityFamilyAtomicState>,
    pub uprising_choam_module: Option<UprisingChoamModuleState>,
    pub uprising_six_players: Option<UprisingSixPlayersState>,
    pub bloodlines_main: Option<BloodlinesMainState>,
    pub conspiracy_main: Option<ConspiracyMainState>,
    pub conspiracy_stoneburner: Option<ConspiracyStoneburnerState>,
    pub conspiracy_imperial_edict: Option<ConspiracyImperialEdictState>,
    pub conspiracy_overthrow: Option<ConspiracyOverthrowState>,

    players: [Option<Player>; 4],
    factions: [FactionState; 4],
    locations: Vec<LocationState>,
}

impl GameState {
    pub fn player(&self, seat: PlayerSeat) -> Result<&Player, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 | PlayerSeat::Player2 | PlayerSeat::Player3 | PlayerSeat::Player4 => {
                self.players[seat as usize].as_ref()
            }
            PlayerSeat::SixPlayers1 | PlayerSeat::SixPlayers2 => self
                .uprising_six_players
                .as_ref()
                .map(|state| &state.commanders[seat as usize - PlayerSeat::SixPlayers1 as usize]),
        }
        .ok_or(PlayerNotFound { seat })
    }

    pub(crate) fn player_mut(&mut self, seat: PlayerSeat) -> Result<&mut Player, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 | PlayerSeat::Player2 | PlayerSeat::Player3 | PlayerSeat::Player4 => {
                self.players[seat as usize].as_mut()
            }
            PlayerSeat::SixPlayers1 | PlayerSeat::SixPlayers2 => self
                .uprising_six_players
                .as_mut()
                .map(|state| &mut state.commanders[seat as usize - PlayerSeat::SixPlayers1 as usize]),
        }
        .ok_or(PlayerNotFound { seat })
    }

    pub fn players(&self) -> impl Iterator<Item = &Player> + '_ {
        PlayerSeat::BY_INDEX.into_iter().filter_map(|seat| self.player(seat).ok())
    }

    pub(crate) fn opponents_seat_clockwise(&self, initiator: PlayerSeat) -> impl Iterator<Item = PlayerSeat> {
        use PlayerSeat::*;

        const STANDARD: &[PlayerSeat] = &[
            Player1, Player2, Player3, Player4,
        ];
        const SIX_PLAYERS: &[PlayerSeat] = &[
            SixPlayers1,
            Player1,
            Player2,
            SixPlayers2,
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
            .position(|&seat| seat == initiator)
            .into_iter()
            .flat_map(move |start| order.iter().copied().cycle().skip(start + 1).take(order.len() - 1).step_by(step))
            .filter(|&seat| self.player(seat).is_ok())
    }

    pub fn faction(&self, faction: Faction) -> &FactionState {
        &self.factions[faction as usize]
    }

    pub(crate) fn faction_mut(&mut self, faction: Faction) -> &mut FactionState {
        &mut self.factions[faction as usize]
    }

    pub fn location(&self, metadata: &LocationMetadata) -> Option<&LocationState> {
        self.locations().iter().find(|location| location.metadata() == metadata)
    }

    pub fn locations(&self) -> &[LocationState] {
        &self.locations
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TurnState {
    pub seat: PlayerSeat,
    pub kind: TurnKind,
    pub pending: Vec<PendingEffect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BaseGameState {
    DuneImperium(DuneImperiumState),
    DuneImperiumUprising(DuneImperiumUprisingState),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumState {
    pub mentat_ownership: Option<PlayerSeat>,

    pub remaining_foldspace: u8,
    pub remaining_arrakis_liaison: u8,
    pub remaining_the_spice_must_flow: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumUprisingState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TechBoardState {
    RiseOfIxMain(RiseOfIxMainState),
    BloodlinesIxianEmbassy(BloodlinesIxianEmbassyState),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RiseOfIxMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BloodlinesIxianEmbassyState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImmortalityMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImmortalityFamilyAtomicState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UprisingChoamModuleState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UprisingSixPlayersState {
    commanders: [Player; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BloodlinesMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyMainState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyStoneburnerState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyImperialEdictState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyOverthrowState;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TurnKind {
    PlayerTurnBegin,
    AgentTurn {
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
pub enum CombatRewardRank {
    First,
    Second,
    Third,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Player {
    RegularPlayer(RegularPlayer),
    CommanderPlayer(CommanderPlayer),
}

impl Player {
    pub fn core(&self) -> &PlayerCore {
        match self {
            Self::RegularPlayer(player) => &player.core,
            Self::CommanderPlayer(player) => &player.core,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RegularPlayer {
    pub core: PlayerCore,

    pub available_agents: u8,

    pub troops_in_supply: u8,
    pub troops_in_garrison: u8,
    pub troops_in_conflict: u8,

    pub extra_strength: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommanderPlayer {
    pub core: PlayerCore,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerCore {
    pub leader: Leader,
    pub extra_vp: u8,
    pub high_council: bool,
    pub sword_master: bool,

    pub spice: u8,
    pub water: u8,
    pub solari: u8,

    pub imperium_deck: Vec<Imperium>,
    pub imperium_hand: Vec<Imperium>,
    pub imperium_sink: Vec<Imperium>,
    pub intrigue_hand: Vec<Intrigue>,
    pub in_play: Vec<Imperium>,
    pub discard: Vec<Imperium>,
    pub personal_imperium_row: Vec<Imperium>,

    pub persuasion: u8,
    pub persuasion_spent: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FactionState {
    metadata: &'static FactionMetadata,
    influence_track: [u8; 4],
    pub alliance_token: Option<PlayerSeat>,
}

impl FactionState {
    pub const fn metadata(&self) -> &'static FactionMetadata {
        self.metadata
    }

    pub fn influence(&self, seat: PlayerSeat) -> Result<u8, PlayerNotFound> {
        self.influence_track.get(seat as usize).copied().ok_or(PlayerNotFound { seat })
    }

    pub(crate) fn can_adjust_influence(&self, seat: PlayerSeat, amount: NonZeroI8) -> bool {
        self.influence(seat).is_ok_and(|current| {
            if amount.get() < 0 {
                current >= amount.get().unsigned_abs()
            } else {
                current < MAX_INFLUENCE
            }
        })
    }

    pub(crate) fn adjust_influence(&mut self, seat: PlayerSeat, amount: NonZeroI8) -> Result<Box<[Effect]>, EffectResolveFailed> {
        let influence = self
            .influence_track
            .get_mut(seat as usize)
            .expect("no influence track entry for the requested seat");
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocationState {
    metadata: &'static LocationMetadata,
    pub tokens: LocationTokens,
    pub extra_spice: u8,
    pub controller: Option<PlayerSeat>,
}

impl LocationState {
    pub const fn metadata(&self) -> &'static LocationMetadata {
        self.metadata
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocationToken {
    Agent(PlayerSeat),
    TheVoice(PlayerSeat),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct LocationTokens {
    bits: u16,
}

impl LocationTokens {
    const AGENT_MASK: u16 = (1 << PlayerSeat::BY_INDEX.len()) - 1;
    const THE_VOICE_MASK: u16 = Self::AGENT_MASK << PlayerSeat::BY_INDEX.len();

    pub const fn new() -> Self {
        Self { bits: 0 }
    }

    pub const fn contains(&self, token: LocationToken) -> bool {
        self.bits & Self::mask(token) != 0
    }

    pub(crate) const fn contains_enemy_agent(&self, seat: PlayerSeat) -> bool {
        self.bits & Self::AGENT_MASK & !Self::mask(LocationToken::Agent(seat)) != 0
    }

    pub(crate) const fn contains_the_voice(&self) -> bool {
        self.bits & Self::THE_VOICE_MASK != 0
    }

    pub const fn insert(&mut self, token: LocationToken) -> bool {
        let was_present = self.contains(token);
        self.bits |= Self::mask(token);
        !was_present
    }

    pub const fn remove(&mut self, token: LocationToken) -> bool {
        let was_present = self.contains(token);
        self.bits &= !Self::mask(token);
        was_present
    }

    #[inline]
    pub const fn iter(&self) -> LocationTokenIter {
        LocationTokenIter { remaining: self.bits }
    }

    const fn mask(token: LocationToken) -> u16 {
        let (seat, offset) = match token {
            LocationToken::Agent(seat) => (seat, 0),
            LocationToken::TheVoice(seat) => (seat, PlayerSeat::BY_INDEX.len()),
        };
        1 << (offset + seat as usize)
    }
}

impl fmt::Debug for LocationTokens {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_set().entries(self.iter()).finish()
    }
}

pub struct LocationTokenIter {
    remaining: u16,
}

const impl Iterator for LocationTokenIter {
    type Item = LocationToken;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }

        let bit = self.remaining.trailing_zeros() as usize;
        self.remaining &= self.remaining - 1;

        let seats = PlayerSeat::BY_INDEX;
        if bit < seats.len() {
            Some(LocationToken::Agent(seats[bit]))
        } else {
            Some(LocationToken::TheVoice(seats[bit - seats.len()]))
        }
    }
}
