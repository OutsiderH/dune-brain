use std::fmt;

use crate::err::PlayerNotFound;
use crate::game::{
    Faction, Phase, PlayerSeat,
    contents::{
        card_like::{Conflict, Imperium, Intrigue, Leader},
        location::LocationMetadata,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublicInfo {
    pub base: BaseInfo,
    pub base_board: BaseBoardInfo,
    pub tech_board: Option<TechBoardInfo>,
    pub immortality_main: Option<ImmortalityMainInfo>,
    pub immortality_family_atomic: Option<ImmortalityFamilyAtomicInfo>,
    pub uprising_choam_module: Option<UprisingChoamModuleInfo>,
    pub uprising_six_players: Option<UprisingSixPlayersInfo>,
    pub bloodlines_main: Option<BloodlinesMainInfo>,
    pub conspiracy_main: Option<ConspiracyMainInfo>,
    pub conspiracy_stoneburner: Option<ConspiracyStoneburnerInfo>,
    pub conspiracy_imperial_edict: Option<ConspiracyImperialEdictInfo>,
    pub conspiracy_overthrow: Option<ConspiracyOverthrowInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BaseInfo {
    pub round: u8,
    pub phase: Option<Phase>,
    pub first_player_token: PlayerSeat,
    pub revealed_conflict: Option<Conflict>,

    pub imperium_row: [Imperium; 5],
    pub unrevealed_imperium: Vec<Imperium>,
    pub unrevealed_intrigue: Vec<Intrigue>,

    factions: [FactionInfo; 4],
    locations: Vec<LocationInfo>,
}

impl BaseInfo {
    pub fn faction(&self, faction: Faction) -> &FactionInfo {
        &self.factions[faction as usize - Faction::Emperor as usize]
    }

    pub fn locations(&self) -> impl Iterator<Item = &LocationInfo> {
        self.locations.iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BaseBoardInfo {
    DuneImperium(DuneImperiumInfo),
    DuneImperiumUprising(DuneImperiumUprisingInfo),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumInfo {
    players: [Option<DuneImperiumPlayer>; 4],
    pub mentat_ownership: Option<PlayerSeat>,

    pub remaining_foldspace: u8,
    pub remaining_arrakis_liaison: u8,
    pub remaining_the_spice_must_flow: u8,
}

impl DuneImperiumInfo {
    pub fn player(&self, seat: PlayerSeat) -> Result<&DuneImperiumPlayer, PlayerNotFound> {
        self.players
            .get(seat_index(seat))
            .and_then(Option::as_ref)
            .ok_or(PlayerNotFound { seat })
    }

    pub fn players(&self) -> impl Iterator<Item = &DuneImperiumPlayer> {
        self.players.iter().flatten()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumUprisingInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TechBoardInfo {
    RiseOfIxMain(RiseOfIxMainInfo),
    BloodlinesIxianEmbassy(BloodlinesIxianEmbassyInfo),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RiseOfIxMainInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BloodlinesIxianEmbassyInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImmortalityMainInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImmortalityFamilyAtomicInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UprisingChoamModuleInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UprisingSixPlayersInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BloodlinesMainInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyMainInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyStoneburnerInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyImperialEdictInfo;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConspiracyOverthrowInfo;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HiddenInfo {
    players: [Option<PlayerHiddenInfo>; 4],
    commanders: Option<[PlayerHiddenInfo; 2]>,
    pub imperium_deck: Vec<Imperium>,
    pub intrigue_deck: Vec<Intrigue>,
}

impl HiddenInfo {
    pub fn player(&self, seat: PlayerSeat) -> Result<&PlayerHiddenInfo, PlayerNotFound> {
        let player = match seat {
            PlayerSeat::Player1 => self.players[0].as_ref(),
            PlayerSeat::Player2 => self.players[1].as_ref(),
            PlayerSeat::Player3 => self.players[2].as_ref(),
            PlayerSeat::Player4 => self.players[3].as_ref(),
            PlayerSeat::SixPlayers1 => self.commanders.as_ref().map(|commanders| &commanders[0]),
            PlayerSeat::SixPlayers2 => self.commanders.as_ref().map(|commanders| &commanders[1]),
        };
        player.ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerHiddenInfo {
    pub imperium_deck: Vec<Imperium>,
    pub imperium_hand: Vec<Imperium>,
    pub imperium_sink: Vec<Imperium>,
    pub intrigue_hand: Vec<Intrigue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FactionInfo {
    influence_track: [u8; 4],
    pub alliance_token: Option<PlayerSeat>,
}

impl FactionInfo {
    pub fn influence(&self, seat: PlayerSeat) -> Result<u8, PlayerNotFound> {
        self.influence_track
            .get(seat_index(seat))
            .copied()
            .ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocationInfo {
    pub metadata: &'static LocationMetadata,
    pub tokens: LocationTokens,
    pub extra_spice: u8,
    pub controller: Option<PlayerSeat>,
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
    const SEATS: [PlayerSeat; 6] = [
        PlayerSeat::Player1,
        PlayerSeat::Player2,
        PlayerSeat::Player3,
        PlayerSeat::Player4,
        PlayerSeat::SixPlayers1,
        PlayerSeat::SixPlayers2,
    ];

    pub const fn new() -> Self {
        Self { bits: 0 }
    }

    pub const fn contains(&self, token: LocationToken) -> bool {
        self.bits & Self::mask(token) != 0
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
            LocationToken::TheVoice(seat) => (seat, Self::SEATS.len()),
        };
        1 << (offset + seat_index(seat))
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

        let seats = LocationTokens::SEATS;
        if bit < seats.len() {
            Some(LocationToken::Agent(seats[bit]))
        } else {
            Some(LocationToken::TheVoice(seats[bit - seats.len()]))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumPlayer {
    pub leader: Leader,
    pub extra_vp: u8,
    pub high_council: bool,
    pub sword_master: bool,
    pub available_agents: u8,

    pub spice: u8,
    pub water: u8,
    pub solari: u8,

    pub troops_in_supply: u8,
    pub troops_in_garrison: u8,
    pub troops_in_conflict: u8,

    pub deck_count: u8,
    pub hand_count: u8,
    pub in_play: Vec<Imperium>,
    pub discard: Vec<Imperium>,
    pub personal_imperium_row: Vec<Imperium>,

    pub persuasion: u8,
    pub persuasion_spent: u8,
    pub extra_strength: u8,
}

const fn seat_index(seat: PlayerSeat) -> usize {
    seat as usize - PlayerSeat::Player1 as usize
}
