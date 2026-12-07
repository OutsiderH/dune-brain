use crate::{analysis::world::World, game::info::PublicInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

impl Condition {
    pub fn evaluate(self, public: &PublicInfo, _world: &World) -> bool {
        match self {
            Self::AnyPlayerHasSwordmaster => public.core.players().any(|player| player.sword_master),
            Self::ConspiratorHasSwordmaster => todo!("Track the conspirator and their Swordmaster ownership"),
        }
    }
}
