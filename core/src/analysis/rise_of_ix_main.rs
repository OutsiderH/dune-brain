use crate::game::contents::cards::Tech;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RiseOfIxMainObservation {
    shipping_track: [u8; 4],
    top_techs: [Tech; 3],
    remaining_techs: [u8; 3],
}
