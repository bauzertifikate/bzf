// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The files a result record names beside it (result.json `files`), and the way back into a source model among them:
//! the tables of values per item, `bauteilwerte.json` (item-values.json; README, "Values back into the source
//! model").

use crate::canonical::{hash, sha256};
use crate::project::{Tree, ids};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

/// Whether a file beside a result record is a table of values per item by its name: `bauteilwerte.json`, or
/// `bauteilwerte.<name>.json` where one result has several.
pub fn is_table(name: &str) -> bool {
    let middle = name.strip_prefix("bauteilwerte").and_then(|rest| rest.strip_suffix(".json"));
    middle.is_some_and(|m| m.is_empty() || (m.len() > 1 && m.starts_with('.') && !m.contains('/')))
}

/// The folder of the result record at `record`, with its `/`.
pub fn folder(record: &str) -> &str {
    record.strip_suffix("ergebnis.json").unwrap_or(record)
}

/// The files the record at `record` names (`files`), each with its path in the project and the hash named.
pub fn named<'a>(record: &'a str, doc: &'a Value) -> Vec<(String, &'a str)> {
    let files = doc["files"].as_object().into_iter().flatten();
    files.filter_map(|(name, hash)| Some((format!("{}{name}", folder(record)), hash.as_str()?))).collect()
}

/// The hash a file is named by in `files`: of its canonical JSON where its name ends in `.json`, of its octets
/// otherwise (HASHES.md). None where a `.json` file is not JSON.
pub fn hash_of(path: &str, bytes: &[u8]) -> Option<String> {
    if path.ends_with(".json") {
        serde_json::from_slice(bytes).ok().map(|doc: Value| hash(&doc))
    } else {
        Some(sha256(bytes))
    }
}

/// Where the files a record names are not the ones its program wrote with it: not there, or with another hash.
pub fn not_as_named(tree: &Tree, record: &str, doc: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for (path, named) in named(record, doc) {
        match tree.get(&path).map(|bytes| hash_of(&path, bytes)) {
            None => found.push(format!("{record}: names {path} beside it, which is not there")),
            Some(None) => found.push(format!("{path}: not JSON")),
            Some(Some(hash)) if hash != named => found.push(format!(
                "{path}: has another hash than its result record names, so it is not the file written with that result"
            )),
            Some(_) => {}
        }
    }
    found
}

/// Where a result record's `stage` is not that of the plan state it names (`planState`), or that plan state is not here.
pub fn not_its_stage(record: &Value, documents: &BTreeMap<String, Value>) -> Vec<String> {
    let Some(plan) = record["planState"].as_str() else { return Vec::new() };
    match documents.get(&format!("plans/{plan}.json")) {
        None => vec![format!("its plan state {plan} is not here")],
        Some(state) if !record["stage"].is_null() && state["stage"] != record["stage"] => {
            vec![format!("its stage is {}, its plan state's {}", record["stage"], state["stage"])]
        }
        Some(_) => Vec::new(),
    }
}

/// The item of a building document with the id `id`.
fn item<'a>(documents: &'a BTreeMap<String, Value>, id: &str) -> Option<&'a Value> {
    fn find<'a>(value: &'a Value, id: &str) -> Option<&'a Value> {
        match value {
            Value::Object(map) if map.get("id").and_then(Value::as_str) == Some(id) => Some(value),
            Value::Object(map) => map.values().find_map(|v| find(v, id)),
            Value::Array(items) => items.iter().find_map(|v| find(v, id)),
            _ => None,
        }
    }
    documents.iter().filter(|(path, _)| path.starts_with("buildings/")).find_map(|(_, doc)| find(doc, id))
}

/// What a table of values per item says against its result record and the project: errors (a plan state that is not
/// here or names no model, a model, stage, revision or state that is not its record's or its plan state's, a key on
/// two element rows, the rows of an item that holds several keys without saying how each got its amounts, a `varies`
/// that is not on a material row or that no other row carries; while the result is current, an item, construction or
/// component that is not in the project, and for the state `current` a key that is not its item's or construction's,
/// or not the source type's of a component a type row names, or an item's key on none of its rows) and notes (rows of
/// items the model never had, a newer plan state of the same model). `current` is whether its result is current.
pub fn check_table(
    table: &Value,
    record: &Value,
    documents: &BTreeMap<String, Value>,
    current: bool,
) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut notes) = (Vec::new(), Vec::new());
    let same_model = |a: &Value, b: &Value| a["scheme"] == b["scheme"] && a["project"] == b["project"];
    if let Some(plan) = table["planState"].as_str() {
        match documents.get(&format!("plans/{plan}.json")) {
            None => errors.push(format!("its plan state {plan} is not here")),
            Some(state) if state.get("model").is_none() => {
                errors.push(format!("its plan state {plan} names no model, so its keys are of no known model"));
            }
            Some(state) if !same_model(&state["model"], &table["model"]) => {
                errors.push(format!("its model is not the model of its plan state {plan}"));
            }
            Some(_) => {}
        }
        let plans = documents.iter().filter(|(path, _)| path.starts_with("plans/"));
        for (path, later) in plans.filter(|(_, doc)| doc["previous"].as_str() == Some(plan)) {
            if same_model(&later["model"], &table["model"]) {
                notes.push(format!("a newer plan state of its model is here ({path}): its keys are those of {plan}"));
            }
        }
    }
    for key in ["stage", "revision"] {
        let (own, records) = (&table[key], &record[key]);
        if !own.is_null() && !records.is_null() && own != records {
            errors.push(format!("its {key} is {own}, its result's {records}"));
        }
    }
    let state = table["state"].as_str().unwrap_or("current");
    if !record["figures"].as_array().into_iter().flatten().any(|f| f["state"].as_str() == Some(state)) {
        errors.push(format!("it is for the state {state}, for which its result has no figures"));
    }
    // The keys can be compared with the building only where it is the one the table was written from.
    let as_built = current && state == "current";

    let held = ids(documents.values());
    let rows: Vec<&Value> = table["rows"].as_array().into_iter().flatten().collect();
    let keys_of = |row: &Value| -> Vec<String> {
        row["keys"].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect()
    };
    // The ids of an item, a construction or a component in `source` (its own) or `sourceType` (its type's).
    let source_ids = |id: &str, field: &str| -> Vec<String> {
        let ids = item(documents, id).and_then(|item| item[field]["ids"].as_array());
        ids.into_iter().flatten().filter_map(Value::as_str).map(String::from).collect()
    };
    let mut keyed: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_item: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    let mut unmapped = 0;
    for row in &rows {
        let kind = row["row"].as_str().unwrap_or_default();
        let keys = keys_of(row);
        // Ours that the row is for, each with where it holds the row's keys: an item's or a construction's own
        // source, or the source type of the components a type row names.
        let components = row["components"].as_array().into_iter().flatten().filter_map(Value::as_str);
        let ours: Vec<(&str, &str)> = match kind {
            "element" => row["item"].as_str().map(|id| (id, "source")).into_iter().collect(),
            "type" => (row["construction"].as_str().map(|id| (id, "source")).into_iter())
                .chain(components.map(|id| (id, "sourceType")))
                .collect(),
            _ => Vec::new(),
        };
        for (id, _) in ours.iter().filter(|(id, _)| current && !held.contains(*id)) {
            errors.push(format!("a row ({kind}) names {id}, which is not in the project"));
        }
        for (id, field) in ours.iter().filter(|_| as_built) {
            let own = source_ids(id, field);
            let what = if *field == "source" { "its source ids" } else { "its source type's ids" };
            for key in keys.iter().filter(|key| !own.contains(key)) {
                errors.push(format!("a row ({kind}) of {id} has the key {key}, which is none of {what}"));
            }
        }
        if kind != "material" {
            let varies = row["values"].as_object().into_iter().flatten().filter(|(_, v)| v["varies"] == true);
            for (name, _) in varies {
                errors.push(format!("a row ({kind}) says {name} varies, which only a material row says"));
            }
        }
        if kind != "element" {
            continue;
        }
        if keys.is_empty() {
            unmapped += 1;
        }
        for key in keys {
            *keyed.entry(key).or_default() += 1;
        }
        if let Some(item) = row["item"].as_str() {
            by_item.entry(item).or_default().push(row);
        }
    }
    errors.extend(
        keyed
            .into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(key, _)| format!("the key {key} is on more than one element row")),
    );
    for (item, rows) in &by_item {
        let shares: Vec<&Value> = rows.iter().map(|row| &row["share"]).collect();
        if rows.len() > 1 && shares.iter().any(|s| s.is_null() || *s == "whole") {
            errors.push(format!(
                "the {} element rows of {item} do not each say how they got their amounts (own, byVolume): its amounts \
                 would count more than once",
                rows.len()
            ));
        }
        if as_built && !shares.contains(&&Value::from("whole")) {
            let on_rows: Vec<String> = rows.iter().flat_map(|row| keys_of(row)).collect();
            for key in source_ids(item, "source").iter().filter(|key| !on_rows.contains(key)) {
                errors.push(format!("{item} has the key {key}, which none of its rows carries"));
            }
        }
    }
    let carried: HashSet<&str> = (rows.iter())
        .filter(|row| row["row"] == "type" || row["row"] == "element")
        .flat_map(|row| row["values"].as_object().into_iter().flatten().map(|(name, _)| name.as_str()))
        .collect();
    for row in rows.iter().filter(|row| row["row"] == "material") {
        let varies = row["values"].as_object().into_iter().flatten().filter(|(_, v)| v["varies"] == true);
        for (name, _) in varies.filter(|(name, _)| !carried.contains(name.as_str())) {
            errors.push(format!(
                "the material {} says {name} varies, and no type or element row carries it",
                row["name"]
            ));
        }
    }
    if unmapped > 0 {
        let rows = if unmapped == 1 { "element row is of an item" } else { "element rows are of items" };
        notes.push(format!("{unmapped} {rows} the model never had: listed, and not written into it"));
    }
    (errors, notes)
}
