use std::{marker::PhantomData, num::NonZeroU32};

pub mod mcts;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Observation {
    base_board: ObservationSectionHandle<BaseBoardObservation>,
    rise_of_ix_main: Option<ObservationSectionHandle<RiseOfIxMainObservation>>,
    immortality_main: Option<ObservationSectionHandle<ImmortalityMainObservation>>,
    immortality_family_atomic: Option<ObservationSectionHandle<ImmortalityFamilyAtomicObservation>>,
    uprising_choam_module: Option<ObservationSectionHandle<UprisingChoamModuleObservation>>,
    uprising_six_players: Option<ObservationSectionHandle<UprisingSixPlayersObservation>>,
    bloodlines_main: Option<ObservationSectionHandle<BloodlinesMainObservation>>,
    bloodlines_ixian_embassy: Option<ObservationSectionHandle<BloodlinesIxianEmbassyObservation>>,
    conspiracy_main: Option<ObservationSectionHandle<ConspiracyMainObservation>>,
    conspiracy_stoneburner: Option<ObservationSectionHandle<ConspiracyStoneburnerObservation>>,
    conspiracy_imperial_edict: Option<ObservationSectionHandle<ConspiracyImperialEdictObservation>>,
    conspiracy_overthrow: Option<ObservationSectionHandle<ConspiracyOverthrowObservation>>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BaseBoardObservation {
    DuneImperium(DuneImperiumObservation),
    DuneImperiumUprising(DuneImperiumUprisingObservation),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct DuneImperiumUprisingObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RiseOfIxMainObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ImmortalityMainObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ImmortalityFamilyAtomicObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct UprisingChoamModuleObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct UprisingSixPlayersObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct BloodlinesMainObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct BloodlinesIxianEmbassyObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyMainObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyStoneburnerObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyImperialEdictObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ConspiracyOverthrowObservation {}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub(crate) struct ObservationSectionHandle<T> {
    handle: NonZeroU32,
    phantom: PhantomData<T>,
}

impl<T> ObservationSectionHandle<T> {
    pub(crate) fn get(self: &ObservationSectionHandle<T>) {
        todo!()
    }
}
