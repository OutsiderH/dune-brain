use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::{env, fs, path::PathBuf};

use serde::Deserialize;

const DATA_DIR: &str = "data/card_like";

const DECKS: &[(&str, &str, &str, &str)] = &[
    ("leader", "Leader", "LeaderSource", "build_for"),
    (
        "imperium",
        "Imperium",
        "ImperiumSource",
        "build_imperium_for",
    ),
    ("reserve", "Reserve", "ReserveSource", "build_for"),
    ("starter", "Starter", "StarterSource", "build_for"),
    (
        "tleilaxu",
        "Tleilaxu",
        "ImperiumSource",
        "build_tleilaxu_for",
    ),
    ("intrigue", "Intrigue", "IntrigueSource", "build_for"),
    (
        "twisted_intrigue",
        "TwistedIntrigue",
        "PiterDeVriesTwistedIntrigueSource",
        "build_for",
    ),
    ("conflict", "Conflict", "ConflictSource", "build_for"),
    ("tech", "Tech", "TechSource", "build_for"),
    ("contract", "Contract", "ContractSource", "build_for"),
    (
        "commander_skill",
        "CommanderSkill",
        "CommanderSkillSource",
        "build_for",
    ),
    ("conspiracy", "Conspiracy", "ConspiracySource", "build_for"),
    ("raid", "Raid", "RaidSource", "build_for"),
    (
        "imperial_edict",
        "ImperialEdict",
        "ImperialEdictSource",
        "build_for",
    ),
    (
        "navigation",
        "SteersmanYrkoonNavigation",
        "SteersmanYrkoonNavigationSource",
        "build_for",
    ),
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    id: u16,
    display_name: Option<String>,
    source: String,
    #[serde(default = "one_copy")]
    copies: u16,
}

fn one_copy() -> u16 {
    1
}

fn main() {
    let mut catalog = BTreeMap::new();
    for &(category, ..) in DECKS {
        let path = format!("{DATA_DIR}/{category}.toml");
        println!("cargo:rerun-if-changed={path}");
        let input = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let tables: BTreeMap<String, Vec<Card>> =
            toml::from_str(&input).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert!(
            tables.len() == 1 && tables.contains_key(category),
            "{path}: expected only the {category} table"
        );
        catalog.extend(tables);
    }
    let generated = generate(&catalog).unwrap_or_else(|error| panic!("{DATA_DIR}: {error}"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(output.join("card_like.rs"), generated).expect("write generated card_like.rs");
}

fn generate(catalog: &BTreeMap<String, Vec<Card>>) -> Result<String, String> {
    let mut card_enums = BTreeMap::<_, Vec<_>>::new();
    let mut source_enums = BTreeMap::<_, BTreeSet<_>>::new();
    let mut decks = Vec::new();
    for &(category, card_enum, source_enum, method) in DECKS {
        let variant_prefix = match category {
            "imperium" => "IdImperium",
            "tleilaxu" => "IdTleilaxu",
            "intrigue" => "IdIntrigue",
            "twisted_intrigue" => "IdTwisted",
            _ => "Id",
        };
        let cards = catalog
            .get(category)
            .ok_or_else(|| format!("missing category {category}"))?;
        let mut by_source = BTreeMap::<_, Vec<_>>::new();
        for card in cards {
            let context = format!("{category} ID {}", card.id);
            let source = source_variant(&card.source)
                .ok_or_else(|| format!("{context}: invalid dotted source path"))?;
            if card
                .display_name
                .as_ref()
                .is_some_and(|name| name.trim().is_empty())
            {
                return Err(format!("{context}: omit an empty display_name"));
            }
            if card.copies == 0 {
                return Err(format!("{context}: copies must be positive"));
            }
            let variant = format!("{variant_prefix}{}", card.id);
            by_source
                .entry((&card.source, source.clone()))
                .or_default()
                .push((variant.clone(), card.copies));
            source_enums
                .entry(source_enum)
                .or_default()
                .insert((&card.source, source));
            card_enums
                .entry(card_enum)
                .or_default()
                .push((card.id, variant));
        }
        if cards.is_empty() {
            return Err(format!("{category}: expected at least one entry"));
        }
        decks.push((card_enum, source_enum, method, by_source));
    }

    let mut output = format!("// Generated from {DATA_DIR}/*.toml by build.rs.\n\n");
    for (name, mut entries) in card_enums {
        entries.sort_unstable_by_key(|(id, _)| *id);
        let repr = if name == "SteersmanYrkoonNavigation" {
            "u8"
        } else {
            "u16"
        };
        write_enum(&mut output, name, repr, entries)?;
    }
    for (name, sources) in &source_enums {
        let entries = (1..).zip(sources.iter().map(|(_, variant)| variant.clone()));
        write_enum(&mut output, name, "u8", entries)?;
    }

    for (card, source, method, by_source) in decks {
        writeln!(output, "impl {source} {{").unwrap();
        writeln!(
            output,
            "    pub const fn {method}(self) -> &'static [{card}] {{"
        )
        .unwrap();
        writeln!(output, "        match self {{").unwrap();
        let has_empty_sources = by_source.len() < source_enums[source].len();
        for ((_, variant), entries) in by_source {
            writeln!(output, "            Self::{variant} => &[").unwrap();
            for (entry, copies) in entries {
                for _ in 0..copies {
                    writeln!(output, "                {card}::{entry},").unwrap();
                }
            }
            writeln!(output, "            ],").unwrap();
        }
        if has_empty_sources {
            writeln!(output, "            _ => &[],").unwrap();
        }
        writeln!(output, "        }}\n    }}\n}}\n").unwrap();
    }
    Ok(output)
}

fn write_enum(
    output: &mut String,
    name: &str,
    repr: &str,
    entries: impl IntoIterator<Item = (u16, String)>,
) -> Result<(), String> {
    writeln!(
        output,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]"
    )
    .unwrap();
    writeln!(output, "#[repr({repr})]\npub enum {name} {{").unwrap();
    let mut ids = BTreeSet::new();
    let mut variants = BTreeSet::new();
    for (id, variant) in entries {
        if id == 0 || (repr == "u8" && id > u16::from(u8::MAX)) || !ids.insert(id) {
            return Err(format!(
                "{name}::{variant}: invalid or duplicate {repr} ID {id}"
            ));
        }
        if variant == "Self" || !variants.insert(variant.clone()) {
            return Err(format!("{name}: invalid or duplicate variant {variant}"));
        }
        writeln!(output, "    {variant} = {id},").unwrap();
    }
    writeln!(output, "}}\n").unwrap();
    Ok(())
}

fn source_variant(path: &str) -> Option<String> {
    let prefix = path.strip_prefix("promo.");
    let mut variant = String::new();
    for segment in prefix.unwrap_or(path).split('.') {
        if segment == "promo" {
            return None;
        }
        variant.push_str(&pascal_case(segment)?);
    }
    if prefix.is_some() {
        variant.push_str("Promo");
    }
    Some(variant)
}

fn pascal_case(key: &str) -> Option<String> {
    let mut variant = String::new();
    let mut words = key.split('_');
    if !words
        .clone()
        .next()?
        .as_bytes()
        .first()?
        .is_ascii_lowercase()
    {
        return None;
    }
    for word in &mut words {
        let mut letters = word.chars();
        let first = letters.next()?;
        if !word
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            return None;
        }
        variant.push(first.to_ascii_uppercase());
        variant.extend(letters);
    }
    Some(variant)
}
