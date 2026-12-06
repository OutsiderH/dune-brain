use crate::{analysis::position::Position, game::engine::Condition};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect {
    Simple(SimpleEffect),
    Complex(ComplexEffect),
}

impl Effect {
    pub fn can_resolve(&self, position: &Position) -> bool {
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
    ResolveAll(Vec<Effect>),
    ChooseOne(Vec<Effect>),
    May { cost: Option<Box<Effect>>, to: Box<Effect> },
    When { condition: Condition, effect: Box<Effect> },
}
