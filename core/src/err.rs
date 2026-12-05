use std::{error::Error, fmt};

use crate::game::info::PlayerSeat;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerNotFound {
    pub seat: PlayerSeat,
}

impl fmt::Display for PlayerNotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no player at seat {:?}", self.seat)
    }
}

impl Error for PlayerNotFound {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandingTie;

impl fmt::Display for StandingTie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("endgame standings are tied")
    }
}

impl Error for StandingTie {}
