use std::collections::BTreeSet;

use crate::game::contents::card_like::*;

pub mod card_like;

pub struct SetupInfo {
    base_board: BaseBoard,
    expansion_components: BTreeSet<ExpansionComponent>,
    leader_sources: BTreeSet<LeaderSource>,
    imperium_sources: BTreeSet<ImperiumSource>,
    reserve_sources: BTreeSet<ReserveSource>,
    starter_sources: BTreeSet<StarterSource>,
    intrigue_sources: BTreeSet<IntrigueSource>,
    conflict_sources: BTreeSet<ConflictSource>,
    tech_sources: BTreeSet<TechSource>,
    contract_sources: BTreeSet<ContractSource>,
    commander_skill_sources: BTreeSet<CommanderSkillSource>,
    conspiracy_sources: BTreeSet<ConspiracySource>,
    raid_sources: BTreeSet<RaidSource>,
    imperial_edict_sources: BTreeSet<ImperialEdictSource>,
    steersman_yrkoon_navigation_sources: BTreeSet<SteersmanYrkoonNavigationSource>,
    piter_de_vries_twisted_intrigue_sources: BTreeSet<PiterDeVriesTwistedIntrigueSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum BaseBoard {
    DuneImperium = 1,
    DuneImperiumUprising,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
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
