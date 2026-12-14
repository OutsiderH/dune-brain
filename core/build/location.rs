// ! this file is AI-generated

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

use super::card_like::{AgentIcon, CardEffect, SOURCE_RELEASE_ORDER, effect_list as card_effect_list, source_variant, write_enum};
use super::faction::Faction;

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
    #[serde(default)]
    combat_icon: bool,
    #[serde(default)]
    maker: bool,
    required_influence: Option<InfluenceRequirement>,
    #[serde(default)]
    limit_once_per_game: bool,
    entry_options: Vec<EntryOption>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryOption {
    costs: Option<Vec<LocationEffect>>,
    #[serde(default)]
    rewards: Vec<CardEffect>,
}

#[derive(Deserialize)]
struct InfluenceRequirement {
    faction: Faction,
    amount: NonZeroU8,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum LocationEffect {
    GainSolari { amount: NonZeroU8 },
    GainSpice { amount: NonZeroU8 },
    GainWater { amount: NonZeroU8 },
    Override {
        before: Vec<LocationEffect>,
        condition: Condition,
        after: Vec<LocationEffect>,
    },
    SpendSolari { amount: NonZeroU8 },
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Condition {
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
    let mut entries = Vec::with_capacity(locations.len());
    let mut previous_key = None;
    let mut metadata = String::from(
        "impl Location {\n    pub(crate) fn metadata(self) -> &'static LocationMetadata {\n        match self {\n",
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
        assert!(
            !location.entry_options.is_empty(),
            "{DATA_PATH}: entry_options must contain at least one option for {display_name} (ID {id})"
        );
        entries.push((id, format!("Id{id}")));
        writeln!(metadata, "            Self::Id{id} => {{").unwrap();
        writeln!(metadata, "                static METADATA: std::sync::LazyLock<LocationMetadata> = std::sync::LazyLock::new(|| LocationMetadata {{").unwrap();
        writeln!(metadata, "                source: Source::{},", source_variant(source)).unwrap();
        writeln!(metadata, "                display_name: {display_name:?},").unwrap();
        writeln!(metadata, "                agent_icon: AgentIcon::{agent_icon:?},").unwrap();
        writeln!(metadata, "                combat_icon: {},", location.combat_icon).unwrap();
        writeln!(metadata, "                maker: {},", location.maker).unwrap();
        let influence = location.required_influence.as_ref().map_or_else(
            || "None".into(),
            |InfluenceRequirement { faction, amount }| {
                format!("Some(InfluenceRequirement {{ faction: Faction::{faction:?}, amount: {amount} }})")
            },
        );
        writeln!(metadata, "                required_influence: {influence},").unwrap();
        writeln!(metadata, "                limit_once_per_game: {},", location.limit_once_per_game).unwrap();
        writeln!(metadata, "                entry_options: Box::new([").unwrap();
        for option in &location.entry_options {
            let costs = option.costs.as_deref().map_or_else(|| "None".into(), |costs| {
                format!("Some({})", effect_list(costs))
            });
            let rewards = card_effect_list(&option.rewards);
            writeln!(metadata, "                    EntryOption {{").unwrap();
            writeln!(metadata, "                        costs: {costs},").unwrap();
            writeln!(metadata, "                        rewards: {rewards},\n                    }},").unwrap();
        }
        writeln!(metadata, "                ]),\n                }});\n                &METADATA\n            }},").unwrap();
        previous_key = Some(key);
    }
    writeln!(metadata, "        }}\n    }}\n}}").unwrap();

    let mut output = String::new();
    write_enum(&mut output, "Location", &entries).unwrap_or_else(|error| panic!("{DATA_PATH}: {error}"));
    output.push_str(&metadata);

    let path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("location.rs");
    fs::write(&path, output).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

fn effect_list(effects: &[LocationEffect]) -> String {
    let mut output = String::from("Box::new([");
    for effect in effects {
        let (variant, amount) = match effect {
            LocationEffect::GainSolari { amount } => ("GainSolari", amount),
            LocationEffect::GainSpice { amount } => ("GainSpice", amount),
            LocationEffect::GainWater { amount } => ("GainWater", amount),
            LocationEffect::Override { before, condition, after } => {
                let before = effect_list(before);
                let after = effect_list(after);
                write!(
                    output,
                    "Effect::Complex(ComplexEffect::Override {{ before: {before}, condition: Condition::{condition:?}, after: {after} }}), "
                )
                .unwrap();
                continue;
            }
            LocationEffect::SpendSolari { amount } => {
                write!(output, "Effect::Complex(ComplexEffect::SpendSolari {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}), ").unwrap();
                continue;
            }
            LocationEffect::SpendSpice { amount } => {
                write!(output, "Effect::Complex(ComplexEffect::SpendSpice {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}), ").unwrap();
                continue;
            }
            LocationEffect::SpendWater { amount } => {
                write!(output, "Effect::Complex(ComplexEffect::SpendWater {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}), ").unwrap();
                continue;
            }
        };
        write!(
            output,
            "Effect::{variant} {{ amount: unsafe {{ std::num::NonZeroU8::new_unchecked({amount}) }} }}, "
        )
        .unwrap();
    }
    output.push_str("])");
    output
}

pub(super) fn load<T: serde::de::DeserializeOwned>(path: &str) -> T {
    println!("cargo:rerun-if-changed={path}");
    let input = fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    toml::from_str(&input).unwrap_or_else(|error| panic!("{path}: {error}"))
}
