use crate::game::{
    effect::ComplexEffect,
    info::{PlayerSeat, PublicInfo},
};

use super::World;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    pub info: PublicInfo,
    pub world: World,
    pub turn: Turn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub player: PlayerSeat,
    pub step: TurnStep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnStep {
    TurnStart,
    ResolveEffects { pending: Vec<ComplexEffect> },
    AcquireImperium,
    PlayCombatIntrigue,
}
