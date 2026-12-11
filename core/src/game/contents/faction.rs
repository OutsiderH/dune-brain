use super::Source;
use crate::game::engine::effect::{ComplexEffect, Effect, SimpleEffect};

pub(crate) const MAX_INFLUENCE: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FactionMetadata {
    pub source: Source,
    pub display_name: &'static str,
    pub influence_rewards: [&'static [Effect]; MAX_INFLUENCE as usize],
}

include!(concat!(env!("OUT_DIR"), "/faction.rs"));
