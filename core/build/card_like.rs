// ! this file is AI-generated

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::num::{NonZeroI8, NonZeroU8};
use std::{env, fs, path::PathBuf};

use super::faction::Faction;
use serde::Deserialize;

const DATA_DIR: &str = "data/card_like";

pub(super) const SOURCE_RELEASE_ORDER: &[&str] = &[
    "imperium",
    "promo.imperium",
    "rise_of_ix",
    "promo.rise_of_ix",
    "immortality",
    "promo.immortality",
    "uprising",
    "uprising.choam",
    "uprising.choam.rise_of_ix",
    "uprising.immortality",
    "uprising.six_players",
    "promo.uprising",
    "bloodlines",
    "bloodlines.choam",
    "bloodlines.tech",
    "bloodlines.tech.choam",
    "promo.bloodlines",
    "conspiracy",
    "conspiracy.imperial_edict",
    "conspiracy.overthrow",
];

struct DeckSpec {
    category: &'static str,
    card_enum: &'static str,
    variant_prefix: &'static str,
}

impl DeckSpec {
    const fn new(category: &'static str, card_enum: &'static str) -> Self {
        Self {
            category,
            card_enum,
            variant_prefix: "Id",
        }
    }
}

const DECKS: &[DeckSpec] = &[
    DeckSpec::new("leader", "Leader"),
    DeckSpec {
        variant_prefix: "IdStarter",
        ..DeckSpec::new("starter", "Imperium")
    },
    DeckSpec {
        variant_prefix: "IdReserve",
        ..DeckSpec::new("reserve", "Imperium")
    },
    DeckSpec {
        variant_prefix: "IdImperium",
        ..DeckSpec::new("imperium", "Imperium")
    },
    DeckSpec {
        variant_prefix: "IdTleilaxu",
        ..DeckSpec::new("tleilaxu", "Imperium")
    },
    DeckSpec {
        variant_prefix: "IdIntrigue",
        ..DeckSpec::new("intrigue", "Intrigue")
    },
    DeckSpec {
        variant_prefix: "IdTwisted",
        ..DeckSpec::new("twisted_intrigue", "Intrigue")
    },
    DeckSpec::new("conflict", "Conflict"),
    DeckSpec::new("tech", "Tech"),
    DeckSpec::new("contract", "Contract"),
    DeckSpec::new("commander_skill", "CommanderSkill"),
    DeckSpec::new("conspiracy", "Conspiracy"),
    DeckSpec::new("raid", "Raid"),
    DeckSpec::new("imperial_edict", "ImperialEdict"),
    DeckSpec::new("navigation", "SteersmanYrkoonNavigation"),
];

#[derive(Deserialize)]
struct Card {
    id: u16,
    source: String,
    #[serde(default)]
    kind: Vec<IntrigueKind>,
    #[serde(default)]
    factions: Vec<Faction>,
    #[serde(default)]
    agent_icons: Vec<AgentIcon>,
    #[serde(default)]
    placement_rules: Vec<Placement>,
    cost: Option<NonZeroU8>,
    cost_type: Option<CostType>,
    #[serde(default)]
    acquire_effects: Vec<CardEffect>,
    #[serde(default)]
    agent_effects: Vec<CardEffect>,
    #[serde(default)]
    reveal_effects: Vec<CardEffect>,
    #[serde(default)]
    signet_ring: Vec<CardEffect>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum CardEffect {
    AcquireFoldspace,
    AdjustAnyInfluence {
        amount: NonZeroI8,
    },
    AdjustAnyInfluenceBehindOpponent {
        amount: NonZeroU8,
    },
    AdjustInfluence {
        amount: NonZeroI8,
        faction: Faction,
    },
    ChooseOne {
        options: Vec<CardEffect>,
    },
    DeployTroops {
        maximum: Option<NonZeroU8>,
    },
    DiscardImperium {
        amount: NonZeroU8,
    },
    DiscountSpiceMustFlow {
        amount: NonZeroU8,
    },
    DrawImperium,
    DrawIntrigue,
    FactionImperiumToHand {
        zone: PersonalZone,
        faction: Faction,
    },
    ForEachOpponent {
        effect: Vec<CardEffect>,
    },
    GainHighCouncilSeat,
    GainPersuasion {
        amount: NonZeroU8,
    },
    GainPersuasionPerFactionInPlay {
        amount: NonZeroU8,
        faction: Faction,
    },
    GainSolari {
        amount: NonZeroU8,
    },
    GainSpice {
        amount: NonZeroU8,
    },
    GainStrength {
        amount: NonZeroU8,
    },
    GainSwordmaster,
    GainVictoryPoints {
        amount: NonZeroU8,
    },
    GainWater {
        amount: NonZeroU8,
    },
    LoseTroops {
        amount: NonZeroU8,
        zone: CombatUnitZone,
    },
    MakePersonalImperiumRow,
    May {
        cost: Option<Box<CardEffect>>,
        to: Vec<CardEffect>,
    },
    Override {
        before: Vec<CardEffect>,
        condition: CardCondition,
        after: Vec<CardEffect>,
    },
    RecruitAndDeployTroops {
        amount: NonZeroU8,
    },
    RecruitTroops {
        amount: NonZeroU8,
    },
    ResolveAll {
        effects: Vec<CardEffect>,
    },
    RetreatTroops {
        maximum: Option<NonZeroU8>,
    },
    SignetRing,
    SpendSolari {
        amount: NonZeroU8,
    },
    SpendSpice {
        amount: NonZeroU8,
    },
    SpendWater {
        amount: NonZeroU8,
    },
    StealIntrigue,
    TakeMentat,
    TheVoice,
    TrashImperium,
    TrashSelf,
    When {
        condition: CardCondition,
        effect: Vec<CardEffect>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PersonalZone {
    Deck,
    Discard,
    Hand,
    InPlay,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum CombatUnitZone {
    Conflict,
    Garrison,
    Supply,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum CardCondition {
    Alliance { faction: Faction },
    AnotherFactionInPlay { faction: Faction },
    HasAnyAlliance,
    InfluenceAtLeast { faction: Faction, amount: NonZeroU8 },
}

fn condition_code(condition: &CardCondition) -> String {
    match condition {
        CardCondition::Alliance { faction } => format!("Condition::Alliance {{ faction: crate::game::Faction::{faction:?} }}"),
        CardCondition::AnotherFactionInPlay { faction } => {
            format!("Condition::AnotherFactionInPlay {{ faction: crate::game::Faction::{faction:?} }}")
        }
        CardCondition::HasAnyAlliance => "Condition::HasAnyAlliance".into(),
        CardCondition::InfluenceAtLeast { faction, amount } => {
            format!(
                "Condition::InfluenceAtLeast {{ faction: crate::game::Faction::{faction:?}, amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}"
            )
        }
    }
}

pub(super) fn effect_list(effects: &[CardEffect]) -> String {
    format!("Box::new([{}])", effects.iter().map(effect_code).collect::<Vec<_>>().join(", "))
}

fn effect_code(effect: &CardEffect) -> String {
    use CardEffect::*;
    let with_amount = |variant: &str, amount: &NonZeroU8| {
        format!("{variant} {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}")
    };
    let simple = match effect {
        AcquireFoldspace => "AcquireFoldspace".into(),
        DiscountSpiceMustFlow { amount } => {
            let effect = with_amount("DiscountSpiceMustFlow", amount);
            return format!("Effect::{effect}");
        }
        GainHighCouncilSeat => "GainHighCouncilSeat".into(),
        GainPersuasion { amount } => with_amount("GainPersuasion", amount),
        GainPersuasionPerFactionInPlay { amount, faction } => {
            format!(
                "GainPersuasionPerFactionInPlay {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }}, faction: crate::game::Faction::{faction:?} }}"
            )
        }
        GainSolari { amount } => with_amount("GainSolari", amount),
        GainSpice { amount } => with_amount("GainSpice", amount),
        GainStrength { amount } => with_amount("GainStrength", amount),
        GainSwordmaster => "GainSwordmaster".into(),
        GainVictoryPoints { amount } => with_amount("GainVictoryPoints", amount),
        GainWater { amount } => with_amount("GainWater", amount),
        StealIntrigue => "StealIntrigue".into(),
        TakeMentat => "TakeMentat".into(),
        _ => {
            let complex = match effect {
                AdjustInfluence { amount, faction } => {
                    format!(
                        "AdjustInfluence {{ amount: unsafe {{ std::num::NonZeroI8::new_unchecked({amount}) }}, faction: crate::game::Faction::{faction:?} }}"
                    )
                }
                AdjustAnyInfluence { amount } => {
                    format!("AdjustAnyInfluence {{ amount: unsafe {{ std::num::NonZeroI8::new_unchecked({amount}) }} }}")
                }
                AdjustAnyInfluenceBehindOpponent { amount } => with_amount("AdjustAnyInfluenceBehindOpponent", amount),
                ChooseOne { options } => {
                    format!("Selectional(SelectionalEffect::ChooseOne {{ options: {} }})", effect_list(options))
                }
                DeployTroops { maximum } | RetreatTroops { maximum } => {
                    let variant = if matches!(effect, DeployTroops { .. }) {
                        "DeployTroops"
                    } else {
                        "RetreatTroops"
                    };
                    let maximum = maximum.map_or("None".into(), |amount| {
                        format!("Some(unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }})")
                    });
                    format!("Selectional(SelectionalEffect::{variant} {{ maximum: {maximum} }})")
                }
                DiscardImperium { amount } => format!("Selectional(SelectionalEffect::DiscardImperium {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }})"),
                DrawImperium => "DrawImperium".into(),
                DrawIntrigue => "DrawIntrigue".into(),
                FactionImperiumToHand { zone, faction } => {
                    format!("Selectional(SelectionalEffect::FactionImperiumToHand {{ zone: PersonalZone::{zone:?}, faction: crate::game::Faction::{faction:?} }})")
                }
                ForEachOpponent { effect } => format!("ForEachOpponent {{ effect: {} }}", effect_list(effect)),
                MakePersonalImperiumRow => "Selectional(SelectionalEffect::MakePersonalImperiumRow)".into(),
                May { cost, to } => {
                    let cost = cost
                        .as_deref()
                        .map_or("None".into(), |cost| format!("Some(Box::new({}))", effect_code(cost)));
                    format!("May {{ cost: {cost}, to: {} }}", effect_list(to))
                }
                Override { before, condition, after } => format!(
                    "Override {{ before: {}, condition: {}, after: {} }}",
                    effect_list(before),
                    condition_code(condition),
                    effect_list(after),
                ),
                RecruitAndDeployTroops { amount } => with_amount("RecruitAndDeployTroops", amount),
                LoseTroops { amount, zone } => {
                    format!("LoseTroops {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }}, zone: CombatUnitZone::{zone:?} }}")
                }
                RecruitTroops { amount } => with_amount("RecruitTroops", amount),
                ResolveAll { effects } => format!("ResolveAll {{ effects: {} }}", effect_list(effects)),
                SignetRing => "SignetRing".into(),
                SpendSolari { amount } => with_amount("SpendSolari", amount),
                SpendSpice { amount } => with_amount("SpendSpice", amount),
                SpendWater { amount } => with_amount("SpendWater", amount),
                TheVoice => "Selectional(SelectionalEffect::TheVoice)".into(),
                TrashImperium => "Selectional(SelectionalEffect::TrashImperium)".into(),
                TrashSelf => "TrashSelf".into(),
                When { condition, effect } => {
                    format!("When {{ condition: {}, effect: {} }}", condition_code(condition), effect_list(effect))
                }
                _ => unreachable!(),
            };
            return format!("Effect::Complex(ComplexEffect::{complex})");
        }
    };
    format!("Effect::{simple}")
}

#[derive(Deserialize)]
struct Placement {
    condition: Option<super::location::Condition>,
    #[serde(flatten)]
    modifier: PlacementRule,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum PlacementRule {
    AddAgentIcons { icons: Vec<AgentIcon> },
    IgnoreAgentIcons,
    IgnoreEnemyAgents,
    IgnoreSelfAgents,
    IgnoreInfluenceRequirement,
    MoveBoardAgent,
    DoubleFactionLocationBaseInfluenceGain,
    DoubleMakerLocationBaseSpiceProduction,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum CostType {
    Persuasion,
    Specimens,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum AgentIcon {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
    Landsraad,
    City,
    SpiceTrade,
    EmperorInfiltration,
    SpacingGuildInfiltration,
    BeneGesseritInfiltration,
    FremenInfiltration,
    LandsraadInfiltration,
    CityInfiltration,
    SpiceTradeInfiltration,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum IntrigueKind {
    Plot,
    Combat,
    CombatWin,
    Endgame,
}

pub(super) fn generate_card_like() {
    let generated = generate().unwrap_or_else(|error| panic!("{error}"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("card_like.rs");
    fs::write(&output, generated).unwrap_or_else(|error| panic!("{}: {error}", output.display()));
}

fn load_deck(category: &str) -> Result<Box<[Card]>, String> {
    let path = format!("{DATA_DIR}/{category}.toml");
    println!("cargo:rerun-if-changed={path}");
    let input = fs::read_to_string(&path).map_err(|error| format!("{path}: {error}"))?;
    let value: toml::Value = toml::from_str(&input).map_err(|error| format!("{path}: {error}"))?;
    reject_empty_arrays(&value, &path)?;
    let mut tables: BTreeMap<String, Vec<Card>> = toml::from_str(&input).map_err(|error| format!("{path}: {error}"))?;
    let expected_table = || format!("{path}: expected only the {category} table");
    let cards = tables.remove(category).ok_or_else(expected_table)?;
    if !tables.is_empty() {
        return Err(expected_table());
    }
    if cards.is_empty() {
        return Err(format!("{path}: expected at least one entry"));
    }

    Ok(cards.into_boxed_slice())
}

fn reject_empty_arrays(value: &toml::Value, path: &str) -> Result<(), String> {
    match value {
        toml::Value::Array(values) => {
            if values.is_empty() {
                return Err(format!("{path}: empty arrays are not allowed"));
            }
            for value in values {
                reject_empty_arrays(value, path)?;
            }
        }
        toml::Value::Table(values) => {
            for value in values.values() {
                reject_empty_arrays(value, path)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn generate() -> Result<String, String> {
    let mut sources = BTreeSet::new();
    let mut decks_by_enum = BTreeMap::new();
    for spec in DECKS {
        decks_by_enum
            .entry(spec.card_enum)
            .or_insert_with(Vec::new)
            .push((spec, load_deck(spec.category)?));
    }

    let mut card_enums = BTreeMap::new();
    let mut intrigue_metadata = BTreeMap::new();
    let mut imperium_metadata = BTreeMap::new();
    let mut leader_metadata = BTreeMap::new();
    for (name, decks) in decks_by_enum {
        let max_id = decks
            .iter()
            .flat_map(|(_, cards)| cards.iter().map(|card| usize::from(card.id)))
            .max()
            .unwrap_or(0);
        let mut stride = 1;
        while stride <= max_id {
            stride *= 10;
        }

        let mut entries = Vec::new();
        for (index, (spec, cards)) in decks.into_iter().enumerate() {
            for Card {
                id,
                source,
                kind,
                agent_icons,
                placement_rules,
                cost,
                cost_type,
                factions,
                acquire_effects,
                agent_effects,
                reveal_effects,
                signet_ring,
            } in cards
            {
                sources.insert(source.clone());
                let discriminant = index
                    .checked_mul(stride)
                    .and_then(|offset| offset.checked_add(usize::from(id)))
                    .and_then(|value| u16::try_from(value).ok())
                    .filter(|_| id != 0)
                    .ok_or_else(|| {
                        format!(
                            "{DATA_DIR}/{}.toml: ID {id} is invalid for {name} with stride {stride}",
                            spec.category
                        )
                    })?;
                let variant = format!("{}{id}", spec.variant_prefix);
                match name {
                    "Intrigue" => {
                        if kind.is_empty() {
                            return Err(format!("{DATA_DIR}/{}.toml: ID {id} has no kind", spec.category));
                        }
                        intrigue_metadata.insert(discriminant, (variant.clone(), source, kind));
                    }
                    "Imperium" => {
                        let acquire_cost = match (cost, cost_type) {
                            (Some(amount), Some(cost_type)) => Some((cost_type, amount)),
                            (None, None) => None,
                            _ => {
                                return Err(format!(
                                    "{DATA_DIR}/{}.toml: ID {id} must specify cost and cost_type together",
                                    spec.category
                                ));
                            }
                        };
                        imperium_metadata.insert(
                            discriminant,
                            (
                                variant.clone(),
                                source,
                                agent_icons,
                                placement_rules,
                                acquire_cost,
                                factions,
                                acquire_effects,
                                agent_effects,
                                reveal_effects,
                            ),
                        );
                    }
                    "Leader" => {
                        leader_metadata.insert(discriminant, (variant.clone(), source, signet_ring));
                    }
                    _ => {}
                }
                entries.push((discriminant, variant));
            }
        }
        card_enums.insert(name, entries);
    }

    sources.retain(|source| !SOURCE_RELEASE_ORDER.contains(&source.as_str()));
    if !sources.is_empty() {
        let unordered = sources.into_iter().collect::<Vec<_>>().join(", ");
        return Err(format!("Source release order is missing: {unordered}"));
    }

    let mut output = String::new();
    for (name, mut entries) in card_enums {
        entries.sort_unstable_by_key(|(id, _)| *id);
        write_enum(&mut output, name, &entries)?;
    }
    writeln!(output, "impl Imperium {{").unwrap();
    writeln!(output, "    pub(crate) fn metadata(self) -> &'static ImperiumMetadata {{").unwrap();
    writeln!(output, "        match self {{").unwrap();
    for (variant, source, icons, placement_rules, cost, factions, acquire_effects, agent_effects, reveal_effects) in
        imperium_metadata.into_values()
    {
        let source = source_variant(&source);
        let icons = icons.iter().map(|icon| format!("AgentIcon::{icon:?}")).collect::<Vec<_>>();
        let cost = cost.map_or_else(
            || "None".into(),
            |(cost_type, amount)| format!("Some(AcquireCost::{cost_type:?}({amount}))"),
        );
        writeln!(output, "            Self::{variant} => {{").unwrap();
        writeln!(output, "                static METADATA: std::sync::LazyLock<ImperiumMetadata> = std::sync::LazyLock::new(|| ImperiumMetadata {{").unwrap();
        writeln!(output, "                source: Source::{source},").unwrap();
        let factions = factions
            .iter()
            .map(|faction| format!("Faction::{faction:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(output, "                factions: &[{factions}],").unwrap();
        writeln!(output, "                agent_icons: &[{}],", icons.join(", ")).unwrap();
        write!(output, "                placement_rules: &[").unwrap();
        for rule in placement_rules {
            let condition = rule
                .condition
                .map_or_else(|| "None".into(), |condition| format!("Some(Condition::{condition:?})"));
            let (phase, modifier) = match rule.modifier {
                PlacementRule::AddAgentIcons { icons } => {
                    let icons = icons.iter().map(|icon| format!("AgentIcon::{icon:?}")).collect::<Vec<_>>();
                    ("Pre", format!("AddAgentIcons(&[{}])", icons.join(", ")))
                }
                PlacementRule::IgnoreAgentIcons => ("Pre", "IgnoreAgentIcons".into()),
                PlacementRule::IgnoreEnemyAgents => ("Pre", "IgnoreEnemyAgents".into()),
                PlacementRule::IgnoreSelfAgents => ("Pre", "IgnoreSelfAgents".into()),
                PlacementRule::IgnoreInfluenceRequirement => ("Pre", "IgnoreInfluenceRequirement".into()),
                PlacementRule::MoveBoardAgent => ("Pre", "MoveBoardAgent".into()),
                PlacementRule::DoubleFactionLocationBaseInfluenceGain => {
                    ("Post", "DoubleFactionLocationBaseInfluenceGain".into())
                }
                PlacementRule::DoubleMakerLocationBaseSpiceProduction => {
                    ("Post", "DoubleMakerLocationBaseSpiceProduction".into())
                }
            };
            write!(
                output,
                "Placement {{ condition: {condition}, modifier: PlacementRule::{phase}({phase}PlacementRule::{modifier}) }}, "
            )
            .unwrap();
        }
        writeln!(output, "],").unwrap();
        writeln!(output, "                acquire_cost: {cost},").unwrap();
        for (name, effects) in [
            ("acquire_effects", acquire_effects),
            ("agent_effects", agent_effects),
            ("reveal_effects", reveal_effects),
        ] {
            writeln!(output, "                {name}: {},", effect_list(&effects)).unwrap();
        }
        writeln!(output, "                }});\n                &METADATA\n            }},").unwrap();
    }
    writeln!(output, "        }}\n    }}\n}}").unwrap();
    writeln!(output, "\nimpl Intrigue {{").unwrap();
    writeln!(output, "    pub(crate) const fn metadata(self) -> &'static IntrigueMetadata {{").unwrap();
    writeln!(output, "        match self {{").unwrap();
    for (variant, source, kinds) in intrigue_metadata.into_values() {
        let source = source_variant(&source);
        let kinds = kinds.iter().map(|kind| format!("IntrigueKind::{kind:?}")).collect::<Vec<_>>();
        writeln!(output, "            Self::{variant} => &IntrigueMetadata {{").unwrap();
        writeln!(output, "                source: Source::{source},").unwrap();
        writeln!(output, "                kind: &[{}],\n            }},", kinds.join(", ")).unwrap();
    }
    writeln!(output, "        }}\n    }}\n}}").unwrap();
    writeln!(output, "\nimpl Leader {{").unwrap();
    writeln!(output, "    pub(crate) fn metadata(self) -> &'static LeaderMetadata {{").unwrap();
    writeln!(output, "        match self {{").unwrap();
    for (variant, source, signet_ring) in leader_metadata.into_values() {
        let source = source_variant(&source);
        writeln!(output, "            Self::{variant} => {{").unwrap();
        writeln!(output, "                static METADATA: std::sync::LazyLock<LeaderMetadata> = std::sync::LazyLock::new(|| LeaderMetadata {{").unwrap();
        writeln!(output, "                source: Source::{source},").unwrap();
        writeln!(output, "                signet_ring: {},", effect_list(&signet_ring)).unwrap();
        writeln!(output, "                }});\n                &METADATA\n            }},").unwrap();
    }
    writeln!(output, "        }}\n    }}\n}}").unwrap();
    Ok(output)
}

pub(super) fn write_enum(output: &mut String, name: &str, entries: &[(u16, String)]) -> Result<(), String> {
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]").unwrap();
    writeln!(output, "pub(crate) enum {name} {{").unwrap();
    let mut variants = BTreeSet::new();
    let mut previous_id = None::<u16>;
    for &(id, ref variant) in entries {
        if id == 0 || previous_id == Some(id) {
            return Err(format!("{name}::{variant}: invalid or duplicate ID {id}"));
        }
        if variant == "Self" || !variants.insert(variant) {
            return Err(format!("{name}: invalid or duplicate variant {variant}"));
        }
        if previous_id.and_then(|previous| previous.checked_add(1)) == Some(id) {
            writeln!(output, "    {variant},").unwrap();
        } else {
            writeln!(output, "    {variant} = {id},").unwrap();
        }
        previous_id = Some(id);
    }
    writeln!(output, "}}\n").unwrap();
    Ok(())
}

pub(super) fn source_variant(path: &str) -> String {
    let mut variant = String::new();
    for word in path.split([
        '.', '_',
    ]) {
        let mut letters = word.chars();
        let first = letters.next().expect("source path segments must not be empty");
        variant.push(first.to_ascii_uppercase());
        variant.extend(letters);
    }
    variant
}
