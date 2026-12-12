pub(crate) mod card_like;
pub(crate) mod faction;
pub(crate) mod location;

pub(crate) struct Setup {
    base_game: BaseGame,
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
pub(crate) enum BaseGame {
    DuneImperium,
    DuneImperiumUprising,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub(crate) enum ExpansionComponent {
    RiseOfIxMain,
    ImmortalityMain,
    ImmortalityFamilyAtomic,
    UprisingChoamModule,
    UprisingSixPlayers,
    BloodlinesMain,
    BloodlinesIxianEmbassy,
    ConspiracyMain,
    ConspiracyStoneburner,
    ConspiracyImperialEdict,
    ConspiracyOverthrow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Source {
    Imperium,
    PromoImperium,
    RiseOfIx,
    PromoRiseOfIx,
    Immortality,
    PromoImmortality,
    Uprising,
    UprisingChoam,
    UprisingChoamRiseOfIx,
    UprisingImmortality,
    UprisingSixPlayers,
    PromoUprising,
    Bloodlines,
    BloodlinesChoam,
    BloodlinesTech,
    BloodlinesTechChoam,
    PromoBloodlines,
    Conspiracy,
    ConspiracyImperialEdict,
    ConspiracyOverthrow,
}
