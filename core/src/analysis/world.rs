use crate::err::PlayerNotFound;
use crate::game::{
    PlayerSeat,
    contents::card_like::{Imperium, Intrigue},
};

// TODO: refactor(p3): uniform Info + World as one struct
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct World {
    pub core: CoreWorld,
    pub uprising_six_players: Option<UprisingSixPlayersWorld>,
}

impl World {
    pub fn player(&self, seat: PlayerSeat) -> Result<&WorldPlayer, PlayerNotFound> {
        let player = match seat {
            PlayerSeat::Player1 => self.core.players[0].as_ref(),
            PlayerSeat::Player2 => self.core.players[1].as_ref(),
            PlayerSeat::Player3 => self.core.players[2].as_ref(),
            PlayerSeat::Player4 => self.core.players[3].as_ref(),
            PlayerSeat::SixPlayers1 => self.uprising_six_players.as_ref().map(|info| &info.commanders[0]),
            PlayerSeat::SixPlayers2 => self.uprising_six_players.as_ref().map(|info| &info.commanders[1]),
        };
        player.ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoreWorld {
    players: [Option<WorldPlayer>; 4],
    pub imperium_deck: Vec<Imperium>,
    pub intrigue_deck: Vec<Intrigue>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UprisingSixPlayersWorld {
    commanders: [WorldPlayer; 2],
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldPlayer {
    pub imperium_deck: Vec<Imperium>,
    pub imperium_hand: Vec<Imperium>,
    pub imperium_sink: Vec<Imperium>,
    pub intrigue_hand: Vec<Intrigue>,
}
