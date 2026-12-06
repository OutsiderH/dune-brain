use std::cmp::Ordering;

use crate::err::StandingTie;

pub mod contents;
pub mod effect;
pub mod engine;
pub mod info;
pub mod position;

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
pub enum Faction {
    Emperor = 1,
    SpacingGuild,
    BeneGesserit,
    Fremen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandingOrder {
    Ahead = 1,
    Behind,
}

#[derive(Debug, Clone, Copy)]
pub struct EndgameStanding {
    pub victory_points: u8,
    pub forced_tie_break: bool,
    pub unspent_spice: u8,
    pub unspent_solari: u8,
    pub unspent_water: u8,
    pub troops_in_garrison: u8,
    pub reveal_order: u8,
}

impl EndgameStanding {
    pub fn standing_cmp(&self, other: &Self) -> Result<StandingOrder, StandingTie> {
        let ordering = self
            .victory_points
            .cmp(&other.victory_points)
            .then_with(|| self.forced_tie_break.cmp(&other.forced_tie_break))
            .then_with(|| self.unspent_spice.cmp(&other.unspent_spice))
            .then_with(|| self.unspent_solari.cmp(&other.unspent_solari))
            .then_with(|| self.unspent_water.cmp(&other.unspent_water))
            .then_with(|| self.troops_in_garrison.cmp(&other.troops_in_garrison))
            .then_with(|| self.reveal_order.cmp(&other.reveal_order));

        match ordering {
            Ordering::Greater => Ok(StandingOrder::Ahead),
            Ordering::Less => Ok(StandingOrder::Behind),
            Ordering::Equal => Err(StandingTie),
        }
    }
}
