use crate::game::engine::Condition;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Simple(SimpleEffect),
    Complex(ComplexEffect),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleEffect {
    GainSpice { amount: u8 },
    GainWater { amount: u8 },
    GainSolari { amount: u8 },
    SpendSpice { amount: u8 },
    SpendWater { amount: u8 },
    SpendSolari { amount: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComplexEffect {
    DrawImperium,
    TrashImperium,
    ResolveAll(Vec<Effect>),
    ChooseOne(Vec<Effect>),
    May { cost: Option<Box<Effect>>, to: Box<Effect> },
    When { condition: Condition, effect: Box<Effect> },
}
