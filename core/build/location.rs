// ! this file is AI-generated

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

use super::card_like::AgentIcon;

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
    entry_costs: Vec<EntryCost>,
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
struct EntryCost {
    #[serde(flatten)]
    effect: CostEffect,
    condition: Option<EntryCostCondition>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum CostEffect {
    Free,
    SpendSpice { amount: NonZeroU8 },
    SpendWater { amount: NonZeroU8 },
    SpendSolari { amount: NonZeroU8 },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EntryCostCondition {
    AnyPlayerHasSwordmaster,
    NoPlayerHasSwordmaster,
    ConspiratorHasSwordmaster,
    NoConspiratorHasSwordmaster,
}

#[derive(Deserialize)]
struct Translations {
    location: BTreeMap<String, String>,
}

pub(super) fn generate_locations() {
    let locations = load::<Locations>(DATA_PATH).location;
    let translations = load::<Translations>(TRANSLATION_PATH).location;
    let mut previous_key = None::<(String, String)>;
    let mut output = format!("// Generated from {DATA_PATH} by build.rs.\n\npub static LOCATIONS: &[LocationMetadata] = &[\n");
    for (index, location) in locations.into_iter().enumerate() {
        let Location {
            id,
            source,
            display_name,
            agent_icon,
            required_influence,
            entry_costs,
        } = location;
        assert_eq!(
            usize::from(id),
            index + 1,
            "{DATA_PATH}: location IDs must be consecutive from 1"
        );
        let key = (source, display_name);
        assert!(
            previous_key.as_ref().is_none_or(|previous| previous < &key),
            "{DATA_PATH}: locations must be ordered by source and display_name (ID {id})"
        );
        let (source, display_name) = &key;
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
        writeln!(output, "        entry_costs: &[").unwrap();
        for EntryCost { effect, condition } in entry_costs {
            let effect = match effect {
                CostEffect::Free => String::new(),
                CostEffect::SpendSpice { amount } => format!("SimpleEffect::SpendSpice {{ amount: {amount} }}"),
                CostEffect::SpendWater { amount } => format!("SimpleEffect::SpendWater {{ amount: {amount} }}"),
                CostEffect::SpendSolari { amount } => format!("SimpleEffect::SpendSolari {{ amount: {amount} }}"),
            };
            let effect = if effect.is_empty() {
                effect
            } else {
                format!("Effect::Simple(crate::game::effect::{effect})")
            };
            let condition = condition.map_or_else(String::new, |condition| format!("EntryCostCondition::{condition:?}"));
            writeln!(
                output,
                "            EntryCost {{ effect: {}, condition: {} }},",
                option(&effect),
                option(&condition)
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
