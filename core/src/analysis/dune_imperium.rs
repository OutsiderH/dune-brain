use crate::{
    analysis::{AllocSpanHandle, ImperiumBelief, IntrigueBelief, PlayerSeat},
    game::contents::card_like::{Imperium, Leader},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumObservation {
    players: [Option<AllocSpanHandle<Player>>; 4],
    remaining_foldspace: u8,
    remaining_arrakis_liaison: u8,
    remaining_the_spice_must_flow: u8,
    mentat_ownership: Option<PlayerSeat>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Player {
    leader: Leader,
    extra_vp: u8,
    high_council: bool,
    sword_master: bool,
    spice: u8,
    water: u8,
    solari: u8,
    troops_in_supply: u8,
    troops_in_garrison: u8,
    troops_in_conflict: u8,
    deck: AllocSpanHandle<Imperium>,
    hand: Option<AllocSpanHandle<Imperium>>,
    in_play: Option<AllocSpanHandle<Imperium>>,
    discard: Option<AllocSpanHandle<Imperium>>,
    imperium_belief: AllocSpanHandle<ImperiumBelief>,
    intrigue_belief: AllocSpanHandle<IntrigueBelief>,
    personal_imperium_row: Option<AllocSpanHandle<Imperium>>,
    persuasion: u8,
    persuasion_spent: u8,
    extra_strength: u8,
}
