use crate::{
    err::PlayerNotFound,
    game::{
        PlayerSeat,
        contents::card_like::{Imperium, Intrigue},
    },
};

pub mod position;

#[derive(Debug, Clone, PartialEq)]
pub struct Belief {
    pub players: [Option<PlayerBelief>; 4],
    pub commanders: Option<[PlayerBelief; 2]>,
}

impl Belief {
    pub fn player(&self, seat: PlayerSeat) -> Result<&PlayerBelief, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 => self.players[0].as_ref(),
            PlayerSeat::Player2 => self.players[1].as_ref(),
            PlayerSeat::Player3 => self.players[2].as_ref(),
            PlayerSeat::Player4 => self.players[3].as_ref(),
            PlayerSeat::SixPlayers1 => self.commanders.as_ref().map(|commanders| &commanders[0]),
            PlayerSeat::SixPlayers2 => self.commanders.as_ref().map(|commanders| &commanders[1]),
        }
        .ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerBelief {
    pub imperium: ImperiumBelief,
    pub intrigue: IntrigueBelief,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct World {
    pub players: [Option<PlayerWorld>; 4],
    pub commanders: Option<[PlayerWorld; 2]>,
    pub intrigue_deck: Vec<Intrigue>,
}

impl World {
    pub fn player(&self, seat: PlayerSeat) -> Result<&PlayerWorld, PlayerNotFound> {
        match seat {
            PlayerSeat::Player1 => self.players[0].as_ref(),
            PlayerSeat::Player2 => self.players[1].as_ref(),
            PlayerSeat::Player3 => self.players[2].as_ref(),
            PlayerSeat::Player4 => self.players[3].as_ref(),
            PlayerSeat::SixPlayers1 => self.commanders.as_ref().map(|commanders| &commanders[0]),
            PlayerSeat::SixPlayers2 => self.commanders.as_ref().map(|commanders| &commanders[1]),
        }
        .ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerWorld {
    pub imperium_deck: Vec<Imperium>,
    pub imperium_hand: Vec<Imperium>,
    pub imperium_sink: Vec<Imperium>,
    pub intrigue_hand: Vec<Intrigue>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImperiumBelief {
    known_deck_top: Vec<Imperium>,
    unknown_deck_count: u8,
    unknown_hand_count: u8,
    unknown_sink_count: u8,
    groups: Vec<BeliefGroup<Imperium>>,
}

// TODO: fix(0): groups can and need to share in multiple players
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IntrigueBelief {
    known_deck_top: Vec<Intrigue>,
    unknown_hand_count: u8,
    groups: Vec<BeliefGroup<Intrigue>>,
}

#[derive(Debug, Clone, PartialEq)]
struct BeliefGroup<T> {
    entities: Vec<T>,
    allocation_weights: Vec<f32>,
}
