use crate::{
    analysis::{AllocSpanHandle, PlayerSeat},
    game::contents::card_like::{Conflict, Imperium, Intrigue},
};

const MAX_POSSIBLE_LOCATIONS: usize = 22; // TODO: placeholder, not determined yet

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CoreObservation {
    round: u8,
    phase: Option<Phase>,
    current_conflict: Option<Conflict>,
    first_player_token: PlayerSeat,
    imperium_row: [Imperium; 5],
    imperium_deck_delta: Option<AllocSpanHandle<Imperium>>,
    intrigue_deck_delta: Option<AllocSpanHandle<Intrigue>>,
    factions: [Faction; 4],
    locations: [Location; MAX_POSSIBLE_LOCATIONS],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum Phase {
    RoundStart = 1,
    PlayerTurns,
    Combat,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Faction {
    influence_track: [u8; 4],
    alliance_token: Option<PlayerSeat>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Location {
    tokens: LocationTokens,
    extra_spice: u8,
    controller: Option<PlayerSeat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct LocationTokens {
    bits: u16,
}
impl LocationTokens {
    pub fn exists(self: &LocationTokens, flag: LocationTokensFlag) -> bool {
        self.bits & flag as u16 != 0
    }
    pub fn not_exists(self: &LocationTokens, flag: LocationTokensFlag) -> bool {
        self.bits & (flag as u16 ^ 0xFFF) != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub(crate) enum LocationTokensFlag {
    Player1 = 1 << 0,
    Player2 = 1 << 1,
    Player3 = 1 << 2,
    Player4 = 1 << 3,
    SixPlayers1 = 1 << 4,
    SixPlayers2 = 1 << 5,
    Player1TheVoice = 1 << 6,
    Player2TheVoice = 1 << 7,
    Player3TheVoice = 1 << 8,
    Player4TheVoice = 1 << 9,
    SixPlayers1TheVoice = 1 << 10,
    SixPlayers2TheVoice = 1 << 11,
}
