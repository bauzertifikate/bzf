// SPDX-License-Identifier: Apache-2.0 OR MIT
//! What a building document says against itself about the facts of 0.4 that its schema cannot catch: evidence, layer
//! ids, stated spaces and classifications (common.json `evidence`, `layer`, `classification`; building.json `space`),
//! and the facts a balance by zones takes from systems and openings (building.json `system`, `opening`).

use crate::schemas::settled;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The scheme of DIN 277, whose group a space holds as a classification (until 0.5 in `use`).
const DIN_277: &str = "de:din277";

/// Calls `f` with every object in `value`, at any depth, and its JSON Pointer.
fn objects<'a>(value: &'a Value, pointer: &mut String, f: &mut impl FnMut(&str, &'a Value)) {
    match value {
        Value::Object(map) => {
            f(pointer, value);
            for (key, item) in map {
                let len = pointer.len();
                pointer.push('/');
                pointer.push_str(&key.replace('~', "~0").replace('/', "~1"));
                objects(item, pointer, f);
                pointer.truncate(len);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let len = pointer.len();
                pointer.push_str(&format!("/{i}"));
                objects(item, pointer, f);
                pointer.truncate(len);
            }
        }
        _ => {}
    }
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

/// The scheme of DIN/TS 18599-10's use profiles, whose numbers mean something only with their edition.
const DIN_18599_10: &str = "de:din18599-10";

/// The kinds of system building.json lists (`$defs/system/properties/kind`). A system of a newer kind is not judged.
pub const KINDS: [&str; 22] = [
    "boiler",
    "heatPump",
    "districtHeatingStation",
    "electricHeater",
    "stove",
    "chp",
    "solarThermal",
    "photovoltaic",
    "battery",
    "thermalStorage",
    "distribution",
    "emitters",
    "ventilationUnit",
    "coolingUnit",
    "chargingPoint",
    "meter",
    "automation",
    "lighting",
    "lift",
    "escalator",
    "tank",
    "hallHeater",
];

/// Where a fact of 0.4 of one kind of system is read: the field, the systems it is read on (by kind, and whether their
/// `services` must include `cooling`), and those systems in words.
const ONE_KIND: [(&str, &[(&str, bool)], &str); 30] = [
    ("lightDistribution", &[("lighting", false)], "a lighting system's"),
    ("lightingControl", &[("lighting", false)], "a lighting system's"),
    ("heatingCoil", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("coolingCoil", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("humidification", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("humidityRequirement", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("airflowControl", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("variableAirflow", &[("ventilationUnit", false)], "a ventilation unit's"),
    ("coolingOutput", &[("heatPump", true)], "a heat pump's that serves cooling"),
    (
        "compressor",
        &[("coolingUnit", false), ("heatPump", true)],
        "a cooling unit's or a heat pump's that serves cooling",
    ),
    (
        "compressorControl",
        &[("coolingUnit", false), ("heatPump", true)],
        "a cooling unit's or a heat pump's that serves cooling",
    ),
    (
        "condenser",
        &[("coolingUnit", false), ("heatPump", true)],
        "a cooling unit's or a heat pump's that serves cooling",
    ),
    (
        "chilledWaterTemperature",
        &[("coolingUnit", false), ("heatPump", true), ("distribution", true), ("emitters", true)],
        "a cooling unit's, or a heat pump's, distribution's or emitters' that serve cooling",
    ),
    ("balancing", &[("distribution", false)], "a distribution's"),
    ("pumpControl", &[("distribution", false)], "a distribution's"),
    ("circulation", &[("distribution", false)], "a distribution's"),
    ("roomTemperatureControl", &[("emitters", false)], "emitters'"),
    ("radiatorPlacement", &[("emitters", false)], "emitters'"),
    ("sharing", GENERATORS, "a heat generator's"),
    ("switchingOrder", GENERATORS, "a heat generator's"),
    ("condensing", HALL_HEATER, "a hall heater's"),
    ("modulating", HALL_HEATER, "a hall heater's"),
    ("fan", HALL_HEATER, "a hall heater's"),
    ("radiationFactor", HALL_HEATER, "a hall heater's"),
    ("airCirculation", HALL_HEATER_OR_EMITTERS, "a hall heater's or emitters'"),
    ("outlet", HALL_HEATER_OR_EMITTERS, "a hall heater's or emitters'"),
    ("lowOutlet", HALL_HEATER_OR_EMITTERS, "a hall heater's or emitters'"),
    ("grade", HALL_HEATER_OR_EMITTERS, "a hall heater's or emitters'"),
    ("motor", &[("emitters", false)], "emitters'"),
    ("wallDistance", &[("emitters", false)], "emitters'"),
];

/// A hall heater, on which its own facts are read.
const HALL_HEATER: &[(&str, bool)] = &[("hallHeater", false)];

/// A hall heater or the emitters in a hall, on which the facts of their air or their radiant execution are read.
const HALL_HEATER_OR_EMITTERS: &[(&str, bool)] = &[("hallHeater", false), ("emitters", false)];

/// The radiant hall heaters' types.
const RADIATORS: &[&str] = &["darkRadiator", "luminousRadiator", "luminousIndirect"];

/// The types of hall heaters and of emitters the format lists (building.json `type`): a type outside these is a newer
/// one, never judged.
const TYPES: [(&str, &[&str]); 2] = [
    ("hallHeater", &["warmAir", "darkRadiator", "luminousRadiator", "luminousIndirect"]),
    ("emitters", &["radiators", "underfloor", "wallOrCeiling", "air", "fanCoil", "airHeater", "ceilingRadiantPanel"]),
];

/// Where a fact of a hall heater or of emitters in a hall is read by type within its kind: the field, the kind and its
/// types, and those systems in words.
const ONE_TYPE: [(&str, &[(&str, &[&str])], &str); 8] = [
    ("fan", &[("hallHeater", &["warmAir"])], "a warm-air heater's"),
    (
        "airCirculation",
        &[("hallHeater", &["warmAir"]), ("emitters", &["airHeater"])],
        "a warm-air heater's or air heaters'",
    ),
    ("outlet", &[("hallHeater", &["warmAir"]), ("emitters", &["airHeater"])], "a warm-air heater's or air heaters'"),
    ("lowOutlet", &[("hallHeater", &["warmAir"]), ("emitters", &["airHeater"])], "a warm-air heater's or air heaters'"),
    (
        "grade",
        &[("hallHeater", RADIATORS), ("emitters", &["ceilingRadiantPanel"])],
        "a dark or luminous radiator's or ceiling radiant panels'",
    ),
    ("radiationFactor", &[("hallHeater", RADIATORS)], "a dark or luminous radiator's"),
    ("motor", &[("emitters", &["airHeater"])], "air heaters'"),
    ("wallDistance", &[("emitters", &["ceilingRadiantPanel"])], "ceiling radiant panels'"),
];

/// The heat generators, on which the facts of a plant's load sharing are read.
const GENERATORS: &[(&str, bool)] = &[
    ("boiler", false),
    ("heatPump", false),
    ("districtHeatingStation", false),
    ("electricHeater", false),
    ("stove", false),
    ("chp", false),
];

/// The scheme of the rows of Tabelle 2 of the Bek. 2020 (BAnz AT 04.12.2020 B1), a construction's by its name.
const BEK_2020: &str = "de:bek2020";

/// The names of the rows of Tabelle 2 of the Bek. 2020 for opaque constructions (common.json
/// `construction.classifications`).
pub const BEK_2020_ROWS: [&str; 22] = [
    "dach_massiv",
    "dach_holz",
    "decke_massiv",
    "decke_holzbalken",
    "wand_zweischalig_ohne_daemmung",
    "wand_zweischalig_mit_daemmung",
    "wand_vollziegel_bis_20cm",
    "wand_vollziegel_20_30cm",
    "wand_vollziegel_ueber_30cm",
    "wand_hochlochziegel",
    "wand_sonstige_massiv_bis_20cm",
    "wand_sonstige_ueber_20cm",
    "wand_holz_gedaemmt",
    "wand_fachwerk_lehm",
    "wand_fachwerk_ziegel",
    "wand_holz_sonstige",
    "kellerdecke_stahlbeton",
    "kellerdecke_holzbalken",
    "kellerdecke_ziegel",
    "boden_stahlbeton",
    "boden_ziegel_holz",
    "boden_holz_hohlraum",
];

/// What a system holds of the facts of 0.4 that no method reads on it: a fact of one kind of system on a system of
/// another listed kind, or one that needs `cooling` among the services of one that has it not; a fact of a hall heater
/// or of emitters in a hall on one of a listed type it is not read on (a dark radiator's fan). A note, never an error:
/// a later edition may read a fact on more kinds, and a building is never refused over a misplaced optional fact.
fn system_notes(path: &str, system: &Value, found: &mut Vec<String>) {
    let id = &system["id"];
    let Some(kind) = system["kind"].as_str().filter(|kind| KINDS.contains(kind)) else { return };
    let cools = list(system, "services").any(|service| service == "cooling");
    let mut misplaced = Vec::new();
    for (field, on, whose) in ONE_KIND {
        if system.get(field).is_some() && !on.iter().any(|(k, cooling)| *k == kind && (!cooling || cools)) {
            misplaced.push(field);
            found.push(format!(
                "{path}: system {id} is of kind {kind} and has `{field}`, which is {whose}: no method reads it here"
            ));
        }
    }
    // By type: a listed type of its kind only, a newer or absent type never judged.
    let Some(ty) = system["type"].as_str() else { return };
    let listed = TYPES.iter().any(|(k, types)| *k == kind && types.contains(&ty));
    for (field, on, whose) in ONE_TYPE {
        if !listed || misplaced.contains(&field) || system.get(field).is_none() {
            continue;
        }
        if !on.iter().any(|(k, types)| *k == kind && types.contains(&ty)) {
            found.push(format!(
                "{path}: system {id} is of type {ty} and has `{field}`, which is {whose}: no method reads it here"
            ));
        }
    }
}

/// What an exhaust unit says against itself: a supply air's coil, humidifier, humidity or variable flow, where it has
/// no supply air. Known values only: a newer value is never an error.
fn exhaust_contradictions(path: &str, system: &Value, found: &mut Vec<String>) {
    if system["kind"] != "ventilationUnit" || system["type"] != "exhaust" {
        return;
    }
    let supply = [
        ("heatingCoil", &[json!(true)][..]),
        ("coolingCoil", &[json!(true)][..]),
        ("humidification", &[json!("steam"), json!("evaporative"), json!("evaporativeControlled")][..]),
        ("humidityRequirement", &[json!("withTolerance"), json!("withoutTolerance")][..]),
        ("variableAirflow", &[json!(true)][..]),
    ];
    for (field, values) in supply {
        if values.contains(&system[field]) {
            found.push(format!(
                "{path}: system {} is an exhaust unit and has `{field}` {}: an exhaust unit has no supply air",
                system["id"], system[field]
            ));
        }
    }
}

/// What the building documents among `documents` say against themselves about their facts: an evidence entry pointing
/// at a value its item does not have, a layer id given twice or the id of something else, a `within` that names no
/// drawn or bounded space of the same storey, a space's DIN 277 group and an older `use` that differ, a use profile of
/// DIN/TS 18599-10 without the edition its number is from, a shading control on a shading nothing moves or light
/// redirected by no shading, and a supply air's coil, humidifier, humidity or variable flow on an exhaust unit. A
/// document holding conflicts is judged as the apps read it, each conflict settled by its first value.
pub fn contradictions(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (path, doc) in documents.iter().filter(|(path, _)| path.starts_with("buildings/")) {
        let doc = settled(doc.clone());

        // Each evidence entry proves values its own item holds.
        let mut layers: HashMap<&str, usize> = HashMap::new();
        let mut others: HashSet<&str> = HashSet::new();
        objects(&doc, &mut String::new(), &mut |at, item| {
            // Every id but a layer's, which the list of layers below counts.
            if !at.contains("/layers/") || at.rsplit_once("/layers/").is_some_and(|(_, rest)| rest.contains('/')) {
                others.extend(item["id"].as_str());
            }
            for c in list(item, "classifications") {
                let at = if at.is_empty() { "the building" } else { at };
                if c["scheme"].as_str() == Some(DIN_18599_10) {
                    found.push(format!(
                        "{path}: the use profile at {at} names no edition (de:din18599-10:<edition>): the editions \
                         number the profiles differently, so its number {} cannot be read",
                        c["value"]
                    ));
                }
            }
            // A shading's control needs something movable to control, and light is redirected only by blinds.
            if let Some(shading @ ("none" | "overhang")) = item["shading"].as_str() {
                if let Some(control) = item.get("shadingControl") {
                    found.push(format!(
                        "{path}: the opening at {at} has the shading control {control} on the shading {shading:?}, \
                         which nothing moves"
                    ));
                }
                if shading == "none" && item["lightRedirecting"] == true {
                    found.push(format!(
                        "{path}: the opening at {at} redirects light by its blinds and has the shading \"none\""
                    ));
                }
            }
            for entry in list(item, "evidence") {
                for field in list(entry, "fields").filter_map(Value::as_str) {
                    if item.pointer(field).is_none() {
                        let at = if at.is_empty() { "the building" } else { at };
                        found.push(format!("{path}: the evidence at {at} names {field}, which its item does not have"));
                    }
                }
            }
            for layer in list(item, "layers") {
                if let Some(id) = layer["id"].as_str() {
                    *layers.entry(id).or_default() += 1;
                }
            }
        });
        let mut twice: Vec<&&str> = layers.iter().filter(|(_, n)| **n > 1).map(|(id, _)| id).collect();
        twice.sort();
        for id in twice {
            found.push(format!("{path}: the layer id {id} is given to more than one layer"));
        }
        let mut taken: Vec<&&str> = layers.keys().filter(|id| others.contains(**id)).collect();
        taken.sort();
        for id in taken {
            found.push(format!("{path}: the layer id {id} is the id of something else in the building"));
        }

        for storey in list(&doc, "parts").flat_map(|part| list(part, "storeys")) {
            let spaces: Vec<&Value> = list(storey, "spaces").collect();
            let placed = |space: &Value| space.get("outline").is_some() || space.get("seed").is_some();
            for space in &spaces {
                let id = &space["id"];
                if let Some(within) = space.get("within") {
                    match spaces.iter().find(|other| &other["id"] == within) {
                        None => found
                            .push(format!("{path}: space {id} lies within {within}, which is no space of its storey")),
                        Some(other) if !placed(other) => found.push(format!(
                            "{path}: space {id} lies within {within}, which is a stated space: it lies within a drawn \
                             or bounded one"
                        )),
                        Some(_) => {}
                    }
                }
                let din_277 =
                    |c: &&Value| c["scheme"].as_str().is_some_and(|s| s == DIN_277 || s.starts_with("de:din277:"));
                let group = list(space, "classifications").find(din_277).map(|c| &c["value"]);
                if let (Some(group), Some(older)) = (group, space.get("use"))
                    && group != older
                {
                    found.push(format!(
                        "{path}: space {id} is {group} by its DIN 277 classification and {older} by its older `use`"
                    ));
                }
            }
        }
        for system in list(&doc, "systems") {
            exhaust_contradictions(path, system, &mut found);
        }
    }
    found
}

/// What a reader should know of the facts of the building documents among `documents`, without it being an error: a
/// space with neither outline, seed nor area, which no reader can place and a calculation leaves out (valid since
/// 0.1), a received file that evidence or a declaration names but `received.json` does not list, a fact of one kind
/// of system on a system that no method reads it on, and a row of Tabelle 2 of the Bek. 2020 the table does not have
/// (a newer one is kept, never an error).
pub fn notes(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    let received: HashSet<&str> = (documents.get("received.json").into_iter())
        .flat_map(|doc| list(doc, "files"))
        .filter_map(|file| file["sha256"].as_str())
        .collect();
    for (path, doc) in documents.iter().filter(|(path, _)| path.starts_with("buildings/")) {
        let doc = settled(doc.clone());
        for storey in list(&doc, "parts").flat_map(|part| list(part, "storeys")) {
            for space in list(storey, "spaces") {
                let placed = ["outline", "seed", "area"].iter().any(|key| space.get(key).is_some());
                if !placed {
                    found.push(format!(
                        "{path}: space {} has neither outline, seed nor area: no reader can place it, and a calculation \
                         leaves it out",
                        space["id"]
                    ));
                }
            }
        }
        for system in list(&doc, "systems") {
            system_notes(path, system, &mut found);
        }
        let mut named: Vec<String> = Vec::new();
        objects(&doc, &mut String::new(), &mut |at, item| {
            for c in list(item, "classifications").filter(|c| c["scheme"] == BEK_2020) {
                if !c["value"].as_str().is_some_and(|row| BEK_2020_ROWS.contains(&row)) {
                    let at = if at.is_empty() { "the building" } else { at };
                    found.push(format!(
                        "{path}: the classification at {at} names {} of de:bek2020, which is no row of Tabelle 2 the \
                         format lists: no method reads it",
                        c["value"]
                    ));
                }
            }
            let entries = list(item, "evidence").chain(list(item, "declarations"));
            named.extend(entries.filter_map(|entry| entry["file"].as_str()).map(String::from));
        });
        named.sort();
        named.dedup();
        for file in named.iter().filter(|file| !received.contains(file.as_str())) {
            found.push(format!("{path}: names the received file {file}, which received.json does not list"));
        }
    }
    found
}
