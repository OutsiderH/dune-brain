// ! this file is AI-generated

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

use super::card_like::{AgentIcon, SOURCE_RELEASE_ORDER};

const DATA_PATH: &str = "data/location.toml";
const TRANSLATION_PATH: &str = "data/translation/en_us.toml";

#[derive(Deserialize)]
struct Locations {
    location: Vec<Location>,
}

#[derive(Deserialize)]
struct Location {
    id: u16,
    source: String,
    display_name: String,
    agent_icon: AgentIcon,
    required_influence: Option<InfluenceRequirement>,
    #[serde(default)]
    entry_costs: Vec<CostEffect>,
    #[serde(default)]
    entry_cost_overrides: Vec<EntryCostOverride>,
}

#[derive(Deserialize)]
struct InfluenceRequirement {
    faction: InfluenceFaction,
    amount: NonZeroU8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum InfluenceFaction {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
    GreatHouses,
    FringeWorlds,
}

#[derive(Deserialize)]
struct EntryCostOverride {
    condition: EntryCostCondition,
    costs: Vec<CostEffect>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum CostEffect {
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
    SpendSolari { amount: NonZeroU8 },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EntryCostCondition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

#[derive(Deserialize)]
struct Translations {
    location: BTreeMap<String, String>,
}

pub(super) fn generate_locations() {
    let locations = load::<Locations>(DATA_PATH).location;
    let translations = load::<Translations>(TRANSLATION_PATH).location;
    let mut previous_key = None;
    let mut output =
        format!("// Generated from {DATA_PATH} by build.rs.\n\npub static LOCATIONS: &[LocationMetadata] = &[\n");
    for (index, location) in locations.into_iter().enumerate() {
        let Location {
            id,
            source,
            display_name,
            agent_icon,
            required_influence,
            entry_costs,
            entry_cost_overrides,
        } = location;
        assert_eq!(
            usize::from(id),
            index + 1,
            "{DATA_PATH}: location IDs must be consecutive from 1"
        );
        let source_rank = SOURCE_RELEASE_ORDER
            .iter()
            .position(|&candidate| candidate == source)
            .unwrap_or_else(|| panic!("{DATA_PATH}: missing release order for source {source:?} (ID {id})"));
        let key = (source_rank, display_name);
        assert!(
            previous_key.as_ref().is_none_or(|previous| previous < &key),
            "{DATA_PATH}: locations must be ordered by source release order and display_name (ID {id})"
        );
        let (_, display_name) = &key;
        assert!(
            translations.contains_key(display_name),
            "{DATA_PATH}: missing translation for {id}: {display_name}"
        );
        writeln!(output, "    LocationMetadata {{").unwrap();
        writeln!(output, "        id: {id},").unwrap();
        writeln!(output, "        source: {source:?},").unwrap();
        writeln!(output, "        display_name: {display_name:?},").unwrap();
        writeln!(output, "        agent_icon: AgentIcon::{agent_icon:?},").unwrap();
        let influence = required_influence.map_or_else(String::new, |InfluenceRequirement { faction, amount }| {
            format!("InfluenceRequirement {{ faction: InfluenceFaction::{faction:?}, amount: {amount} }}")
        });
        writeln!(output, "        required_influence: {},", option(&influence)).unwrap();
        let default_costs = cost_list(&entry_costs);
        writeln!(output, "        default_entry_costs: {default_costs},").unwrap();
        writeln!(output, "        entry_cost_overrides: &[").unwrap();
        for EntryCostOverride { condition, costs } in entry_cost_overrides {
            let costs = cost_list(&costs);
            writeln!(
                output,
                "            EntryCostOverride {{ condition: EntryCostCondition::{condition:?}, costs: {costs} }},"
            )
            .unwrap();
        }
        writeln!(output, "        ],\n    }},").unwrap();
        previous_key = Some(key);
    }
    writeln!(output, "];").unwrap();

    let path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("location.rs");
    fs::write(&path, output).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

fn cost_list(costs: &[CostEffect]) -> String {
    let mut output = String::from("&[");
    for effect in costs {
        let (variant, amount) = match effect {
            CostEffect::SpendSpice { amount } => ("SpendSpice", amount),
            CostEffect::SpendWater { amount } => ("SpendWater", amount),
            CostEffect::SpendSolari { amount } => ("SpendSolari", amount),
        };
        write!(output, "Effect::Simple(SimpleEffect::{variant} {{ amount: {amount} }}), ").unwrap();
    }
    output.push(']');
    output
}

fn load<T: serde::de::DeserializeOwned>(path: &str) -> T {
    println!("cargo:rerun-if-changed={path}");
    let input = fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    toml::from_str(&input).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn option(expression: &str) -> String {
    if expression.is_empty() {
        "None".into()
    } else {
        format!("Some({expression})")
    }
}
