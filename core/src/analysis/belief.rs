use crate::err::PlayerNotFound;
use crate::game::{PlayerSeat, contents::card_like::Imperium};

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Belief {
    pub(crate) core: CoreBelief,
    pub(crate) uprising_six_players: Option<UprisingSixPlayersBelief>,
    // TODO feat(p0): intrigue belief
}

impl Belief {
    pub(crate) fn player(&self, seat: PlayerSeat) -> Result<&CoreZoneBelief, PlayerNotFound> {
        let player = match seat {
            PlayerSeat::Player1 | PlayerSeat::Player2 | PlayerSeat::Player3 | PlayerSeat::Player4 => {
                self.core.players.get(seat as usize)
            }
            PlayerSeat::SixPlayersMuadDib => self.uprising_six_players.as_ref().map(|info| &info.commanders[0]),
            PlayerSeat::SixPlayersShaddam => self.uprising_six_players.as_ref().map(|info| &info.commanders[1]),
        };
        player.ok_or(PlayerNotFound { seat })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CoreBelief {
    players: Vec<CoreZoneBelief>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct UprisingSixPlayersBelief {
    commanders: [CoreZoneBelief; 2],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CoreZoneBelief {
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
