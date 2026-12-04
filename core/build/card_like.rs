// ! this file is AI-generated

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

const DATA_DIR: &str = "data/card_like";

const SOURCE_RELEASE_ORDER: &[&str] = &[
    "imperium",
    "promo.imperium",
    "rise_of_ix",
    "promo.rise_of_ix",
    "immortality",
    "promo.immortality",
    "uprising",
    "uprising.choam",
    "uprising.choam.rise_of_ix",
    "uprising.six_players.muad_dib",
    "uprising.six_players.shaddam",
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
}

pub(super) fn generate_card_like() {
    let generated = generate().unwrap_or_else(|error| panic!("{error}"));
    let output =
        PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR")).join("card_like.rs");
    fs::write(&output, generated).unwrap_or_else(|error| panic!("{}: {error}", output.display()));
}

fn load_deck(category: &str) -> Result<Vec<Card>, String> {
    let path = format!("{DATA_DIR}/{category}.toml");
    println!("cargo:rerun-if-changed={path}");
    let input = fs::read_to_string(&path).map_err(|error| format!("{path}: {error}"))?;
    let mut tables: BTreeMap<String, Vec<Card>> =
        toml::from_str(&input).map_err(|error| format!("{path}: {error}"))?;
    let expected_table = || format!("{path}: expected only the {category} table");
    let cards = tables.remove(category).ok_or_else(expected_table)?;
    if !tables.is_empty() {
        return Err(expected_table());
    }
    if cards.is_empty() {
        return Err(format!("{path}: expected at least one entry"));
    }

    Ok(cards)
}

fn generate() -> Result<String, String> {
    let mut decks_by_enum = BTreeMap::new();
    for spec in DECKS {
        decks_by_enum
            .entry(spec.card_enum)
            .or_insert_with(Vec::new)
            .push((spec, load_deck(spec.category)?));
    }

    let mut card_enums = BTreeMap::new();
    let mut sources = BTreeSet::new();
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
            for Card { id, source } in cards {
                sources.insert(source);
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
                entries.push((discriminant, format!("{}{id}", spec.variant_prefix)));
            }
        }
        card_enums.insert(name, entries);
    }

    let ordered_sources: Vec<_> = SOURCE_RELEASE_ORDER
        .iter()
        .copied()
        .filter(|path| sources.remove(*path))
        .map(source_variant)
        .collect();
    if !sources.is_empty() {
        let unordered = sources.into_iter().collect::<Vec<_>>().join(", ");
        return Err(format!("Source release order is missing: {unordered}"));
    }
    card_enums.insert("Source", (1..).zip(ordered_sources).collect());

    let mut output = format!("// Generated from {DATA_DIR}/*.toml by build.rs.\n\n");
    for (name, mut entries) in card_enums {
        entries.sort_unstable_by_key(|(id, _)| *id);
        write_enum(&mut output, name, &entries)?;
    }
    Ok(output)
}

fn write_enum(output: &mut String, name: &str, entries: &[(u16, String)]) -> Result<(), String> {
    let repr = if entries
        .last()
        .is_some_and(|(id, _)| *id > u16::from(u8::MAX))
    {
        "u16"
    } else {
        "u8"
    };
    writeln!(output, "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]").unwrap();
    writeln!(output, "#[repr({repr})]\npub enum {name} {{").unwrap();
    let mut variants = BTreeSet::new();
    let mut previous_id = None::<u16>;
    for &(id, ref variant) in entries {
        if id == 0 || previous_id == Some(id) {
            return Err(format!(
                "{name}::{variant}: invalid or duplicate {repr} ID {id}"
            ));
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

fn source_variant(path: &str) -> String {
    let mut variant = String::new();
    for word in path.split([
        '.', '_',
    ]) {
        let mut letters = word.chars();
        let first = letters
            .next()
            .expect("source path segments must not be empty");
        variant.push(first.to_ascii_uppercase());
        variant.extend(letters);
    }
    variant
}
