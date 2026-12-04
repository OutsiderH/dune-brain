use crate::game::contents::card_like::Source;

pub mod card_like;

pub struct SetupInfo {
    base_board: BaseBoard,
    expansion_components: Vec<ExpansionComponent>,
    commander_skill_sources: Vec<Source>,
    conflict_sources: Vec<Source>,
    conspiracy_sources: Vec<Source>,
    contract_sources: Vec<Source>,
    imperial_edict_sources: Vec<Source>,
    imperium_sources: Vec<Source>,
    intrigue_sources: Vec<Source>,
    leader_sources: Vec<Source>,
    navigation_sources: Vec<Source>,
    raid_sources: Vec<Source>,
    reserve_sources: Vec<Source>,
    starter_sources: Vec<Source>,
    tech_sources: Vec<Source>,
    tleilaxu_sources: Vec<Source>,
    twisted_intrigue_sources: Vec<Source>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BaseBoard {
    DuneImperium = 1,
    DuneImperiumUprising,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExpansionComponent {
    RiseOfIxMain = 1,
    ImmortalityMain,
    ImmortalityFamilyAtomic,
    UprisingChoamModule,
    UprisingSixPlayers,
    BloodlinesMain,
    BloodlinesIxianEmbassy,
    ConspiracyMain,
    ConspiracyStoneburner,
    ConspiracyImperialEdict,
    ConspiracyEightSixSwordmaster,
    ConspiracyOverthrow,
}
