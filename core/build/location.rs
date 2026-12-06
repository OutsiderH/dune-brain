// ! this file is AI-generated

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

use super::card_like::{AgentIcon, SOURCE_RELEASE_ORDER, source_variant, write_enum};

const DATA_PATH: &str = "data/location.toml";
const TRANSLATION_PATH: &str = "data/translation/en_us.toml";

#[derive(Deserialize)]
struct Locations {
    location: Vec<Location>,
}

#[derive(Deserialize)]
pub(super) struct Location {
    id: u16,
    pub(super) source: String,
    display_name: String,
    agent_icon: AgentIcon,
    required_influence: Option<InfluenceRequirement>,
    entry_options: Vec<EntryOption>,
}

#[derive(Deserialize)]
struct EntryOption {
    #[serde(default)]
    costs: Vec<CostEffect>,
    #[serde(default)]
    costs_override: Vec<EntryCostsOverride>,
    #[serde(default, rename = "rewards")]
    _rewards: [(); 0],
}

#[derive(Deserialize)]
struct InfluenceRequirement {
    faction: Faction,
    amount: NonZeroU8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Faction {
    Emperor,
    SpacingGuild,
    BeneGesserit,
    Fremen,
}

#[derive(Deserialize)]
struct EntryCostsOverride {
    condition: Condition,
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
enum Condition {
    AnyPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
}

#[derive(Deserialize)]
struct Translations {
    location: BTreeMap<String, String>,
}

pub(super) fn load_locations() -> Vec<Location> {
    load::<Locations>(DATA_PATH).location
}

pub(super) fn generate_locations(locations: &[Location]) {
    let translations = load::<Translations>(TRANSLATION_PATH).location;
    let mut entries = Vec::with_capacity(locations.len());
    let mut previous_key = None;
    let mut metadata = String::from(
        "impl Location {\n    pub const fn metadata(self) -> &'static LocationMetadata {\n        match self {\n",
    );
    for (index, location) in locations.iter().enumerate() {
        let id = location.id;
        let source = &location.source;
        let display_name = &location.display_name;
        let agent_icon = &location.agent_icon;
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
        assert!(
            translations.contains_key(display_name),
            "{DATA_PATH}: missing translation for {id}: {display_name}"
        );
        entries.push((id, format!("Id{id}")));
        writeln!(metadata, "            Self::Id{id} => const {{ &LocationMetadata {{").unwrap();
        writeln!(metadata, "                source: Source::{},", source_variant(source)).unwrap();
        writeln!(metadata, "                display_name: {display_name:?},").unwrap();
        writeln!(metadata, "                agent_icon: AgentIcon::{agent_icon:?},").unwrap();
        let influence = location.required_influence.as_ref().map_or_else(
            || "None".into(),
            |InfluenceRequirement { faction, amount }| {
                format!("Some(InfluenceRequirement {{ faction: Faction::{faction:?}, amount: {amount} }})")
            },
        );
        writeln!(metadata, "                required_influence: {influence},").unwrap();
        writeln!(metadata, "                entry_options: &[").unwrap();
        for option in &location.entry_options {
            let costs = cost_list(&option.costs);
            writeln!(metadata, "                    EntryOption {{").unwrap();
            writeln!(metadata, "                        costs: {costs},").unwrap();
            writeln!(metadata, "                        costs_override: &[").unwrap();
            for EntryCostsOverride { condition, costs } in &option.costs_override {
                let costs = cost_list(costs);
                writeln!(
                    metadata,
                    "                            EntryCostsOverride {{ condition: Condition::{condition:?}, costs: {costs} }},"
                )
                .unwrap();
            }
            writeln!(
                metadata,
                "                        ],\n                        rewards: &[],\n                    }},"
            )
            .unwrap();
        }
        writeln!(metadata, "                ],\n            }} }},").unwrap();
        previous_key = Some(key);
    }
    writeln!(metadata, "        }}\n    }}\n}}").unwrap();

    let mut output = String::new();
    write_enum(&mut output, "Location", &entries).unwrap_or_else(|error| panic!("{DATA_PATH}: {error}"));
    output.push_str(&metadata);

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
