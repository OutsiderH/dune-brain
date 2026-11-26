use std::{marker::PhantomData, num::NonZeroU32};

pub(crate) mod bloodlines_ixian_embassy;
pub(crate) mod bloodlines_main;
pub(crate) mod conspiracy_imperial_edict;
pub(crate) mod conspiracy_main;
pub(crate) mod conspiracy_overthrow;
pub(crate) mod conspiracy_stoneburner;
pub(crate) mod core;
pub(crate) mod dune_imperium;
pub(crate) mod dune_imperium_uprising;
pub(crate) mod immortality_family_atomic;
pub(crate) mod immortality_main;
pub(crate) mod rise_of_ix_main;
pub(crate) mod uprising_choam_module;
pub(crate) mod uprising_six_players;

use bloodlines_ixian_embassy::BloodlinesIxianEmbassyObservation;
use bloodlines_main::BloodlinesMainObservation;
use conspiracy_imperial_edict::ConspiracyImperialEdictObservation;
use conspiracy_main::ConspiracyMainObservation;
use conspiracy_overthrow::ConspiracyOverthrowObservation;
use conspiracy_stoneburner::ConspiracyStoneburnerObservation;
use core::CoreObservation;
use dune_imperium::DuneImperiumObservation;
use dune_imperium_uprising::DuneImperiumUprisingObservation;
use immortality_family_atomic::ImmortalityFamilyAtomicObservation;
use immortality_main::ImmortalityMainObservation;
use rise_of_ix_main::RiseOfIxMainObservation;
use uprising_choam_module::UprisingChoamModuleObservation;
use uprising_six_players::UprisingSixPlayersObservation;

struct Tree {
    observations: Vec<Observation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Observation {
    core: AllocSingleHandle<CoreObservation>,
    base_board: AllocSingleHandle<BaseBoardObservation>,
    tech_board: Option<AllocSingleHandle<TechBoardObservation>>,
    immortality_main: Option<AllocSingleHandle<ImmortalityMainObservation>>,
    immortality_family_atomic: Option<AllocSingleHandle<ImmortalityFamilyAtomicObservation>>,
    uprising_choam_module: Option<AllocSingleHandle<UprisingChoamModuleObservation>>,
    bloodlines_main: Option<AllocSingleHandle<BloodlinesMainObservation>>,
    conspiracy_main: Option<AllocSingleHandle<ConspiracyMainObservation>>,
    conspiracy_stoneburner: Option<AllocSingleHandle<ConspiracyStoneburnerObservation>>,
    conspiracy_imperial_edict: Option<AllocSingleHandle<ConspiracyImperialEdictObservation>>,
    non_regular_players: Option<AllocSingleHandle<NonRegularPlayersObservation>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BaseBoardObservation {
    DuneImperium(DuneImperiumObservation),
    DuneImperiumUprising(DuneImperiumUprisingObservation),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum TechBoardObservation {
    RiseOfIx(RiseOfIxMainObservation),
    Bloodlines(BloodlinesIxianEmbassyObservation),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum NonRegularPlayersObservation {
    SixPlayers(UprisingSixPlayersObservation),
    Overthrow(ConspiracyOverthrowObservation),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum PlayerSeat {
    Player1 = 1,
    Player2,
    Player3,
    Player4,
    SixPlayers1,
    SixPlayers2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub(crate) struct AllocSingleHandle<T> {
    handle: NonZeroU32,
    phantom: PhantomData<T>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub(crate) struct AllocArrayHandle<T> {
    handle: NonZeroU32,
    phantom: PhantomData<T>,
}

impl<T> AllocSingleHandle<T> {
    pub(crate) fn get(self: &AllocSingleHandle<T>) {
        todo!()
    }
}
