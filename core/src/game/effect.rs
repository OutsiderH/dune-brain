use crate::{analysis::position::Position, game::engine::Condition};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Effect<'a> {
    Simple(SimpleEffect),
    Complex(ComplexEffect<'a>),
}

impl Effect<'_> {
    pub fn can_resolve(&self, position: &Position<'_>) -> bool {
        let _ = position;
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
pub enum ComplexEffect<'a> {
    DrawImperium,
    TrashImperium,
    ResolveAll(&'a [Effect<'a>]),
    ChooseOne(&'a [Effect<'a>]),
    May {
        cost: Option<Box<Effect<'a>>>,
        to: Box<Effect<'a>>,
    },
    When {
        condition: Condition,
        effect: &'a [Effect<'a>],
    },
    Override {
        before: &'a [Effect<'a>],
        condition: Condition,
        after: &'a [Effect<'a>],
    },
}
