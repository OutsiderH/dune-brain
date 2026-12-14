// ! this file is AI-generated

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

use super::card_like::{CardEffect, SOURCE_RELEASE_ORDER, effect_list, source_variant, write_enum};
use super::location::load;

const DATA_PATH: &str = "data/faction.toml";
const TRANSLATION_PATH: &str = "data/translation/en_us.toml";

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Faction {
    BeneGesserit = 1,
    Emperor = 2,
    Fremen = 3,
    SpacingGuild = 4,
}

impl Faction {
    pub(super) fn id(&self) -> u16 {
        *self as u16
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Factions {
    faction: Vec<FactionEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FactionEntry {
    id: u16,
    source: String,
    display_name: String,
    influence_rewards: [Vec<CardEffect>; 6],
}

#[derive(Deserialize)]
struct Translations {
    faction: BTreeMap<String, String>,
}

pub(super) fn generate_factions() {
    let data = load::<Factions>(DATA_PATH);
    let translations = load::<Translations>(TRANSLATION_PATH).faction;
    let factions = [
        Faction::BeneGesserit,
        Faction::Emperor,
        Faction::Fremen,
        Faction::SpacingGuild,
    ];
    assert_eq!(data.faction.len(), factions.len(), "{DATA_PATH}: expected four factions");

    let mut entries = Vec::with_capacity(factions.len());
    let mut metadata =
        String::from("impl Faction {\n    pub(crate) fn metadata(self) -> &'static FactionMetadata {\n        match self {\n");
    for (entry, faction) in data.faction.iter().zip(factions) {
        let FactionEntry {
            id,
            source,
            display_name,
            influence_rewards,
        } = entry;
        assert_eq!(*id, faction.id(), "{DATA_PATH}: faction IDs must be consecutive from 1");
        assert!(
            SOURCE_RELEASE_ORDER.contains(&source.as_str()),
            "{DATA_PATH}: unknown source {source:?} for faction ID {id}"
        );
        assert!(
            translations.contains_key(display_name),
            "{DATA_PATH}: missing translation for {id}: {display_name}"
        );
        assert_eq!(
            source_variant(display_name),
            format!("{faction:?}"),
            "{DATA_PATH}: unexpected faction for ID {id}"
        );
        writeln!(metadata, "            Self::Id{id} => {{").unwrap();
        writeln!(metadata, "                static METADATA: std::sync::LazyLock<FactionMetadata> = std::sync::LazyLock::new(|| FactionMetadata {{").unwrap();
        writeln!(metadata, "                source: Source::{},", source_variant(source)).unwrap();
        writeln!(metadata, "                display_name: {display_name:?},").unwrap();
        writeln!(metadata, "                influence_rewards: [").unwrap();
        for rewards in influence_rewards {
            writeln!(metadata, "                    {},", effect_list(rewards)).unwrap();
        }
        metadata.push_str("                ],\n                });\n                &METADATA\n            },\n");
        entries.push((*id, format!("Id{id}")));
    }
    metadata.push_str("        }\n    }\n}\n");

    let mut output = String::new();
    write_enum(&mut output, "Faction", &entries).unwrap_or_else(|error| panic!("{DATA_PATH}: {error}"));
    output.push_str(&metadata);
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("faction.rs");
    fs::write(&path, output).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}
