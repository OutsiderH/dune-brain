use crate::{
    analysis::world::World,
    game::{engine::Condition, info::PublicInfo},
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    Simple(SimpleEffect),
    Complex(ComplexEffect),
}

impl Effect {
    pub fn can_resolve(&self, _public: &PublicInfo, _world: &World) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimpleEffect {
    GainSpice { amount: u8 },
    GainWater { amount: u8 },
    GainSolari { amount: u8 },
    SpendSpice { amount: u8 },
    SpendWater { amount: u8 },
    SpendSolari { amount: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComplexEffect {
    DrawImperium,
    TrashImperium,
    ResolveAll(&'static [Effect]),
    ChooseOne(&'static [Effect]),
    May {
        cost: Option<Box<Effect>>,
        to: Box<Effect>,
    },
    When {
        condition: Condition,
        effect: &'static [Effect],
    },
    Override {
        before: &'static [Effect],
        condition: Condition,
        after: &'static [Effect],
    },
}
