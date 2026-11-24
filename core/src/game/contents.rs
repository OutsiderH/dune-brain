use std::collections::BTreeSet;

pub mod cards;

pub struct ContentsSet {
    base_board: BaseBoard,
    expansion_board: BTreeSet<ExpansionBoard>,
    leader_source: BTreeSet<LeaderSource>,
    imperium_source: BTreeSet<ImperiumSource>,
    intrigue_source: BTreeSet<IntrigueSource>,
    conflict_source: BTreeSet<ConflictSource>,
    tech_source: BTreeSet<TechSource>,
    contract_source: BTreeSet<ContractSource>,
    commander_skill_source: BTreeSet<CommanderSkillSource>,
    conspiracy_source: BTreeSet<ConspiracySource>,
    raid_source: BTreeSet<RaidSource>,
    imperial_edict_source: BTreeSet<ImperialEdictSource>,
    steersman_yrkoon_navigation_source: BTreeSet<SteersmanYrkoonNavigationSource>,
    piter_de_vries_twisted_intrigue_source: BTreeSet<PiterDeVriesTwistedIntrigueSource>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum BaseBoard {
    DuneImperium,
    DuneImperiumUprising,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ExpansionBoard {
    RiseOfIxChoamAndIx,
    ImmortalityBeneTleilax,
    ImmortalityResearchStation,
    UprisingChoamAndEmperor,
    UprisingSixPlayersFactions,
    BloodlinesIxianEmbassy,
    EightSixSwordmaster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum LeaderSource {
    Imperium,
    RiseOfIx,
    Uprising,
    UprisingChoam,
    Bloodlines,
    BloodlinesTech,
    Conspiracy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ImperiumSource {
    Imperium,
    RiseOfIx,
    Immortality,
    Uprising,
    UprisingChoam,
    UprisingSixPlayers,
    Bloodlines,
    BloodlinesChoam,
    BloodlinesTech,
    Conspiracy,
    ConspiracyOverthrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum IntrigueSource {
    Imperium,
    RiseOfIx,
    Immortality,
    Uprising,
    UprisingChoam,
    Bloodlines,
    BloodlinesChoam,
    BloodlinesTech,
    Conspiracy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ConflictSource {
    Imperium,
    RiseOfIx,
    Uprising,
    UprisingChoam,
    Bloodlines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum TechSource {
    RiseOfIx,
    BloodlinesChoam,
    BloodlinesTech,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ContractSource {
    UprisingChoam,
    UprisingChoamRiseOfIx,
    BloodlinesChoam,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum CommanderSkillSource {
    Bloodlines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ConspiracySource {
    Conspiracy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum RaidSource {
    Conspiracy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum ImperialEdictSource {
    ConspiracyImperialEdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum SteersmanYrkoonNavigationSource {
    Bloodlines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
#[repr(u8)]
pub enum PiterDeVriesTwistedIntrigueSource {
    Bloodlines,
}
