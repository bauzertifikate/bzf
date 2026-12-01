// SPDX-License-Identifier: Apache-2.0 OR MIT
//! What a building document says against itself about the facts of 0.4 that its schema cannot catch: evidence, layer
//! ids, stated spaces and classifications (common.json `evidence`, `layer`, `classification`; building.json `space`).

use crate::schemas::settled;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The schemes of DIN 277, which a space holds in `use` and never as a classification.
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

/// What the building documents among `documents` say against themselves about their facts: an evidence entry pointing
/// at a value its item does not have, a layer id given twice or the id of something else, a `within` that names no
/// drawn or bounded space of the same storey, a space's DIN 277 use written as a classification, and a use profile of
/// DIN/TS 18599-10 without the edition its number is from. A document holding conflicts is judged as the apps read it, each conflict settled by its first value.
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
                if c["scheme"].as_str() == Some(DIN_18599_10) {
                    let at = if at.is_empty() { "the building" } else { at };
                    found.push(format!(
                        "{path}: the use profile at {at} names no edition (de:din18599-10:<edition>): the editions \
                         number the profiles differently, so its number {} cannot be read",
                        c["value"]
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
                let mut schemes = list(space, "classifications").filter_map(|c| c["scheme"].as_str());
                if schemes.any(|s| s == DIN_277 || s.starts_with("de:din277:")) {
                    found.push(format!(
                        "{path}: space {id} has a DIN 277 classification: a space's DIN 277 use is its `use`"
                    ));
                }
            }
        }
    }
    found
}

/// What a reader should know of the facts of the building documents among `documents`, without it being an error: a
/// space with neither outline, seed nor area, which no reader can place and a calculation leaves out (valid since
/// 0.1), and a received file that evidence or a declaration names but `received.json` does not list.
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
        let mut named: Vec<String> = Vec::new();
        objects(&doc, &mut String::new(), &mut |_, item| {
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
