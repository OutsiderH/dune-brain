use std::cmp::Ordering;

pub mod contents;
pub mod info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StandingOrder {
    Ahead,
    Behind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StandingTie;

#[derive(Debug, Clone, Copy)]
pub(crate) struct EndgameStanding {
    pub(crate) victory_points: u8,
    pub(crate) forced_tie_break: bool,
    pub(crate) unspent_spice: u8,
    pub(crate) unspent_solari: u8,
    pub(crate) unspent_water: u8,
    pub(crate) troops_in_garrison: u8,
    pub(crate) reveal_order: u8,
}

impl EndgameStanding {
    pub(crate) fn standing_cmp(&self, other: &Self) -> Result<StandingOrder, StandingTie> {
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
