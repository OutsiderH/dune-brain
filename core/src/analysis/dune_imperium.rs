use crate::analysis::PlayerSeat;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumObservation {
    players: [Player; 4],
    arrakis_liaison_remaining: u8,
    the_spice_must_flow_remaining: u8,
    mentat_ownership: Option<PlayerSeat>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Player {}
