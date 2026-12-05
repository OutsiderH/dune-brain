use std::fmt;

use crate::game::contents::card_like::{Conflict, Imperium, Intrigue};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublicInfo {
    pub core: CoreInfo,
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
pub struct CoreInfo {
    pub round: u8,
    pub phase: Option<Phase>,
    pub first_player_token: PlayerSeat,
    pub revealed_conflict: Option<Conflict>,

    pub imperium_row: [Imperium; 5],
    pub imperium_deck: Vec<Imperium>,
    pub intrigue_deck: Vec<Intrigue>,

    pub factions: [Faction; 4],
    pub locations: Vec<Location>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BaseBoardInfo {
    DuneImperium(DuneImperiumInfo),
    DuneImperiumUprising(DuneImperiumUprisingInfo),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DuneImperiumInfo;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Phase {
    RoundStart = 1,
    PlayerTurns,
    Combat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PlayerSeat {
    Player1 = 1,
    Player2,
    Player3,
    Player4,
    SixPlayers1,
    SixPlayers2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Faction {
    pub influence_track: [u8; 4],
    pub alliance_token: Option<PlayerSeat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Location {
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
        LocationTokenIter {
            remaining: self.bits,
        }
    }

    const fn mask(token: LocationToken) -> u16 {
        let (seat, offset) = match token {
            LocationToken::Agent(seat) => (seat, 0),
            LocationToken::TheVoice(seat) => (seat, Self::SEATS.len()),
        };
        let seat_index = seat as usize - PlayerSeat::Player1 as usize;
        1 << (offset + seat_index)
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
