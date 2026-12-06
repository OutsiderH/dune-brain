use crate::err::PlayerNotFound;
use crate::game::{
    PlayerSeat,
    contents::card_like::{Imperium, Intrigue},
};

// TODO: add intrigue belief
#[derive(Debug, Clone, PartialEq)]
pub struct Belief {
    players: [Option<PlayerBelief>; 4],
    commanders: Option<[PlayerBelief; 2]>,
    pub known_intrigue_deck_top: Vec<Intrigue>,
}

impl Belief {
    pub fn player(&self, seat: PlayerSeat) -> Result<&PlayerBelief, PlayerNotFound> {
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

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerBelief {
    known_imperium_deck_top: Vec<Imperium>,
    unknown_imperium_deck_count: u8,
    unknown_imperium_hand_count: u8,
    unknown_imperium_sink_count: u8,
    imperium_groups: Vec<ImperiumBeliefGroup>,
}

#[derive(Debug, Clone, PartialEq)]
struct ImperiumBeliefGroup {
    cards: Vec<Imperium>,
    allocation_weights: Vec<f32>,
}
