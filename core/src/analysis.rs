use crate::game::contents::card_like::{Imperium, Intrigue};

pub mod position;

#[derive(Debug, Clone, PartialEq)]
pub struct Belief {
    players: [Option<PlayerBelief>; 4],
    commanders: Option<[PlayerBelief; 2]>,
    pub known_intrigue_deck_top: Vec<Intrigue>,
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
