use std::{error::Error, fmt};

use crate::game::{PlayerSeat, engine::Action};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlayerNotFound {
    pub(crate) seat: PlayerSeat,
}

impl fmt::Display for PlayerNotFound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no player at seat {:?}", self.seat)
    }
}

impl Error for PlayerNotFound {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EffectResolveFailed {
    pub(crate) msg: &'static str,
}

impl fmt::Display for EffectResolveFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for EffectResolveFailed {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IllegalAction {
    pub(crate) action: Action,
}

impl fmt::Display for IllegalAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "action {:?} is not legal in the current game state", self.action)
    }
}

impl Error for IllegalAction {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StandingTie;

impl fmt::Display for StandingTie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("endgame standings are tied")
    }
}

impl Error for StandingTie {}
