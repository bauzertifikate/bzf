// SPDX-License-Identifier: Apache-2.0 OR MIT
//! What a document says against itself about shapes and references that its schema cannot catch, and what a reader
//! should know of it: the rules edition 0.6 added (README, "Checking").

use crate::schemas::settled;
use bzf_solids::component::{section, simple};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

/// The building documents among `documents` as the apps read them, each with its path.
fn buildings(documents: &BTreeMap<String, Value>) -> impl Iterator<Item = (&String, Value)> {
    documents.iter().filter(|(path, _)| path.starts_with("buildings/")).map(|(path, doc)| (path, settled(doc.clone())))
}

/// A ring's corners; none where one of them is no pair of integers.
fn ring(value: &Value) -> Option<Vec<[i64; 2]>> {
    value.as_array()?.iter().map(|p| Some([p.get(0)?.as_i64()?, p.get(1)?.as_i64()?])).collect()
}

/// A plate's thickness against its construction's layers may differ by rounding to whole millimetres.
const ROUNDING: f64 = 0.5 + 1e-6;

/// What each reference field may name: the lists of the building its items are in.
const TYPES: [(&str, &[&str]); 14] = [
    ("construction", &["constructions"]),
    ("frontConstruction", &["constructions"]),
    ("cheekConstruction", &["constructions"]),
    ("roofConstruction", &["constructions"]),
    ("floor", &["constructions"]),
    ("elements", &["elements"]),
    ("between", &["walls"]),
    ("host", &["walls", "roofs"]),
    ("of", &["walls", "slabs", "roofs", "components"]),
    ("within", &["spaces"]),
    ("on", &["roofs", "roofSlopes", "walls"]),
    ("location", &["spaces", "storeys"]),
    ("feeds", &["systems"]),
    ("serves", &["parts", "storeys", "spaces"]),
];

/// Every item of `value` that has an id, by it: the name of the list it is in.
fn lists<'a>(value: &'a Value, name: &'a str, found: &mut HashMap<&'a str, &'a str>) {
    match value {
        Value::Object(map) => {
            if let Some(id) = map.get("id").and_then(Value::as_str) {
                found.entry(id).or_insert(name);
            }
            map.iter().for_each(|(key, member)| lists(member, key, found));
        }
        Value::Array(items) => items.iter().for_each(|item| lists(item, name, found)),
        _ => {}
    }
}

/// The references of a building that name an item of another kind: a wall's `construction` that is a storey. One that
/// names nothing is another matter (a state is broken by it), and is not told here.
fn mistyped(path: &str, value: &Value, item: Option<&str>, held: &HashMap<&str, &str>, found: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            let item = map.get("id").and_then(Value::as_str).or(item);
            for (field, allowed) in TYPES {
                let named = match map.get(field) {
                    Some(Value::String(id)) => vec![id.as_str()],
                    Some(Value::Array(ids)) => ids.iter().filter_map(Value::as_str).collect(),
                    _ => Vec::new(),
                };
                for id in named {
                    if let Some(list) = held.get(id).filter(|list| !allowed.contains(list)) {
                        found.push(format!(
                            "{path}: {} names {id} in `{field}`, which is one of the {list}, not of the {}",
                            item.unwrap_or("the building"),
                            allowed.join(" or ")
                        ));
                    }
                }
            }
            map.values().for_each(|member| mistyped(path, member, item, held, found));
        }
        Value::Array(items) => items.iter().for_each(|member| mistyped(path, member, item, held, found)),
        _ => {}
    }
}

/// What is wrong with an opening's `outline`: no simple ring counter-clockwise, or one that does not fill its box.
fn outline(opening: &Value) -> Option<&'static str> {
    let given = opening.get("outline")?;
    // What is no ring of points at all is the schema's to refuse.
    let ring = ring(given)?;
    if !simple(&ring) {
        return Some("is no simple ring");
    }
    let twice: i128 = (0..ring.len())
        .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
        .map(|(a, b)| i128::from(a[0]) * i128::from(b[1]) - i128::from(b[0]) * i128::from(a[1]))
        .sum();
    if twice < 0 {
        return Some("runs clockwise");
    }
    let bound = |axis: usize| (ring.iter().map(|p| p[axis]).min(), ring.iter().map(|p| p[axis]).max());
    let fills = bound(0) == (Some(0), opening["width"].as_i64()) && bound(1) == (Some(0), opening["height"].as_i64());
    (!fills).then_some("does not touch the four sides of its `width` and `height`")
}

/// What the building documents among `documents` say against themselves about shapes and references: a roof plate
/// whose thickness is not its layers', stated surfaces beside a geometry of the same part, an opening's outline that
/// is no simple ring or does not fill its box, holes that do not lie apart within their space, and a
/// reference to an item of another kind.
pub fn contradictions(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (path, doc) in buildings(documents) {
        let mut held = HashMap::new();
        lists(&doc, "", &mut held);
        mistyped(path, &doc, None, &held, &mut found);

        let thickness = |id: &str| -> Option<f64> {
            let layers = list(&doc, "constructions").find(|c| c["id"].as_str() == Some(id))?["layers"].as_array()?;
            let sum: Option<f64> = layers.iter().map(|layer| layer["thickness"].as_f64()).sum();
            sum.filter(|_| !layers.is_empty()).map(|metres| metres * 1000.0)
        };
        for part in list(&doc, "parts") {
            for roof in list(part, "roofs") {
                let own = roof["plate"]["thickness"].as_f64().filter(|t| *t > 0.0);
                let layers = roof["construction"].as_str().and_then(thickness);
                if let (Some(own), Some(layers)) = (own, layers)
                    && (own - layers).abs() > ROUNDING
                {
                    found.push(format!(
                        "{path}: roof plate {} is {own} mm thick and its construction's layers are {layers:.1} mm",
                        roof["id"]
                    ));
                }
            }

            if part["surfaces"].as_array().is_some_and(|surfaces| !surfaces.is_empty()) {
                let has = |holder: &Value, keys: &[&str]| keys.iter().any(|key| list(holder, key).next().is_some());
                let drawn = |storey: &Value| {
                    has(storey, &["walls", "slabs"])
                        || list(storey, "spaces").any(|s| s.get("outline").is_some() || s.get("seed").is_some())
                };
                if part.get("roof").is_some()
                    || has(part, &["roofs", "roofOpenings", "dormers"])
                    || list(part, "storeys").any(drawn)
                {
                    found.push(format!(
                        "{path}: part {} has stated surfaces beside its geometry: a part has the one or the other",
                        part["id"]
                    ));
                }
            }

            let storeys = || list(part, "storeys");
            let openings = (storeys().flat_map(|s| list(s, "openings")))
                .chain(list(part, "roofOpenings"))
                .chain(list(part, "dormers").flat_map(|d| list(d, "openings")));
            for opening in openings {
                if let Some(wrong) = outline(opening) {
                    found.push(format!("{path}: the outline of opening {} {wrong}", opening["id"]));
                }
            }
            for space in storeys().flat_map(|s| list(s, "spaces")) {
                let Some(outer) = ring(&space["outline"]) else { continue };
                let holes: Vec<_> = list(space, "holes").filter_map(ring).collect();
                let wrong = if holes.is_empty() {
                    continue;
                } else if !simple(&outer) {
                    "has holes, and its outline is no simple ring"
                } else if !holes.iter().all(|hole| simple(hole)) {
                    "has a hole that is no simple ring"
                } else if !section(&outer, &holes) {
                    "has holes that do not lie inside its outline, apart from it and from each other"
                } else {
                    continue;
                };
                found.push(format!("{path}: space {} {wrong}", space["id"]));
            }
        }
    }
    found
}

/// Where a result record does not say which building its figures are for, or says something else than its inputs, or
/// has two sets of figures for one state.
pub fn not_one_building(result: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let inputs = result["inputs"].as_object().into_iter().flatten().map(|(path, _)| path.as_str());
    let of: Vec<&str> = inputs.filter_map(|p| p.strip_prefix("buildings/")?.strip_suffix(".json")).collect();
    match result["building"].as_str() {
        Some(named) if !of.is_empty() && !of.contains(&named) => {
            found.push(format!("its figures are for the building {named}, which is not among its inputs"));
        }
        None if of.len() > 1 => {
            found.push(format!("{} buildings are among its inputs, and it names none as its `building`", of.len()));
        }
        _ => {}
    }
    let mut times: BTreeMap<&str, usize> = BTreeMap::new();
    for state in list(result, "figures").filter_map(|figures| figures["state"].as_str()) {
        *times.entry(state).or_default() += 1;
    }
    for (state, n) in times.into_iter().filter(|(_, n)| *n > 1) {
        found.push(format!("it has figures for the state {state} {n} times"));
    }
    found
}

/// Whether a line of [`bzf_states::Knowledge::unknown`] names a private member or value.
fn private(line: &str) -> bool {
    line.split('"').nth(1).is_some_and(bzf_states::private)
}

/// How many ids of `value` have an upper-case letter.
fn upper_case_ids(value: &Value) -> usize {
    match value {
        Value::Object(map) => {
            let own =
                map.get("id").and_then(Value::as_str).is_some_and(|id| id.bytes().any(|b| b.is_ascii_uppercase()));
            usize::from(own) + map.values().map(upper_case_ids).sum::<usize>()
        }
        Value::Array(list) => list.iter().map(upper_case_ids).sum(),
        _ => 0,
    }
}

/// How many items of `building` state no phase, and whether that reads as `new` (schema version 1.3 or lower).
fn unstated(building: &Value) -> (usize, bool) {
    let older = |doc: &Value| {
        let minor = doc["schema"].as_str().and_then(|s| s.strip_prefix("1.")).and_then(|m| m.parse::<u32>().ok());
        minor.is_some_and(|minor| minor < 4)
    };
    let mut newer = building.clone();
    newer["schema"] = "1.4".into();
    (bzf_states::counted(&newer, bzf_states::When::Standing).unstated.len(), older(building))
}

/// Whether only the items of `building` that state no phase make it stand, so that what is `new` in it is left out of the
/// building as it stands: likely a building in planning to which something was added without a phase.
fn stands_by_unstated(building: &Value) -> bool {
    let left_out = |schema: &str| {
        let mut read = building.clone();
        read["schema"] = schema.into();
        let counted = bzf_states::counted(&read, bzf_states::When::Standing);
        counted.left_out.values().any(|why| *why == bzf_states::LeftOut::BeingBuilt)
    };
    // As 1.3 reads it, an absent phase is `new`: where nothing is left out then, nothing states that it stands.
    left_out("1.4") && !left_out("1.3")
}

/// What a reader should know of the documents among `documents`, without it being an error: items that state no phase,
/// members and values this edition does not name and that are not written as private ones, and a change that names an
/// entry of a list by its place without saying what was there.
pub fn notes(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    let knows = crate::variant::knowledge();
    for (path, doc) in buildings(documents) {
        match unstated(&doc) {
            (0, _) => {}
            (n, false) => found.push(format!("{path}: {n} items state no `phase`: they are read as standing")),
            (n, true) => found.push(format!(
                "{path}: {n} items state no `phase`, which in a document of schema {} means `new`",
                doc["schema"].as_str().unwrap_or_default()
            )),
        }
        if !unstated(&doc).1 && stands_by_unstated(&doc) {
            found.push(format!(
                "{path}: only items without a `phase` make this building stand, and everything `new` is left out of it as \
                 it stands: in a building in planning, state `new` on them too"
            ));
        }
        match upper_case_ids(&doc) {
            0 => {}
            n => found.push(format!("{path}: {n} ids have upper-case letters: a writer writes ids in lower case")),
        }
        for line in knows.unknown(&doc).into_iter().filter(|line| !private(line)) {
            found.push(format!("{path}: {line} (a private name is written `<vendor>:<name>`)"));
        }
    }
    for (path, doc) in documents.iter().filter(|(p, _)| p.starts_with("roadmaps/") || p.starts_with("variants/")) {
        let measures = list(doc, "steps").flat_map(|step| list(step, "measures"));
        for change in measures.flat_map(|m| list(m, "changes")).chain(list(doc, "changes")) {
            let field = change["field"].as_str().unwrap_or_default();
            let by_place = field.starts_with('/')
                && field.split('/').skip(1).any(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()));
            if change["op"] == "set" && by_place && change.get("was").is_none() {
                found.push(format!(
                    "{path}: a change sets {field} of {} by its place in a list and does not say what `was` there: \
                     where the list changes meanwhile, it changes another entry",
                    change["target"]
                ));
            }
        }
    }
    found
}
