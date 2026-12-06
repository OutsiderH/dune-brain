use crate::{
    analysis::position::Position,
    err::PlayerNotFound,
    game::{
        contents::card_like::{Imperium, Intrigue},
        effect::ComplexEffect,
        info::BaseBoardInfo,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

impl Condition {
    pub fn matches(self, position: &Position<'_>) -> bool {
        match self {
            Self::AnyPlayerHasSwordmaster => match &position.public.base_board {
                BaseBoardInfo::DuneImperium(board) => board.players().any(|player| player.sword_master),
                BaseBoardInfo::DuneImperiumUprising(_) => todo!("Track Swordmaster ownership in Uprising"),
            },
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move<'a> {
    PlayIntrigue(Intrigue),
    SendAgent {
        card: Imperium,
        from_location_index: Option<usize>,
        location_index: usize,
        entry_option: usize,
        gather_intelligence_from: Option<usize>,
    },
    Reveal,
    Resolve {
        effect: &'a ComplexEffect<'a>,
    },
    AcquireImperium(Imperium),
}

pub fn legal_moves<'a>(position: &'a Position<'a>) -> Result<Vec<Move<'a>>, PlayerNotFound> {
    let _ = position;
    todo!()
}
