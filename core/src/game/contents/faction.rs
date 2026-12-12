use super::Source;
use crate::game::engine::effect::{ComplexEffect, Effect};

pub(crate) const MAX_INFLUENCE: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct FactionMetadata {
    pub(crate) source: Source,
    pub(crate) display_name: &'static str,
    pub(crate) influence_rewards: [&'static [Effect]; MAX_INFLUENCE as usize],
}

include!(concat!(env!("OUT_DIR"), "/faction.rs"));
