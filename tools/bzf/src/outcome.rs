// SPDX-License-Identifier: Apache-2.0 OR MIT
//! What a plan import's `outcome` says, held against the project (README, "Imports of a source model"): the items it
//! names are items of the project's imports or buildings, each where its state puts it, an orphaned item listed both
//! ways, and the keys of what is orphaned keys an earlier import of the same model held.

use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

/// Every item (an object with an id) of `v`, by id.
fn items<'a>(v: &'a Value, out: &mut BTreeMap<&'a str, &'a Value>) {
    match v {
        Value::Object(o) => {
            if let Some(id) = o.get("id").and_then(Value::as_str) {
                out.insert(id, v);
            }
            o.values().for_each(|x| items(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| items(x, out)),
        _ => {}
    }
}

fn strings(v: &Value) -> impl Iterator<Item = &str> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
}

/// The model a plan state is a version of: its kind and its own id.
fn model(state: &Value) -> Option<(&str, &str)> {
    Some((state["model"]["scheme"].as_str()?, state["model"]["project"].as_str()?))
}

/// The imports of the plan states before `state` (by `previous`) that are versions of the same model.
fn earlier<'a>(documents: &'a BTreeMap<String, Value>, state: &str) -> Vec<&'a Value> {
    let plan = |id: &str| documents.get(&format!("plans/{id}.json"));
    let Some(own) = plan(state).and_then(model) else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut at = plan(state).and_then(|s| s["previous"].as_str());
    while let Some(id) = at.filter(|id| seen.insert(id.to_string())) {
        let Some(p) = plan(id) else { break };
        if model(p) == Some(own) {
            let imports = documents.iter().filter(|(path, d)| path.starts_with("imports/") && d["planState"] == id);
            out.extend(imports.map(|(_, d)| d));
        }
        at = p["previous"].as_str();
    }
    out
}

/// What the outcomes say against the project: (errors, notes).
pub fn check(documents: &BTreeMap<String, Value>) -> (Vec<String>, Vec<String>) {
    let (mut errors, mut notes) = (Vec::new(), Vec::new());
    let mut known = BTreeMap::new();
    for (path, doc) in documents.iter().filter(|(p, _)| p.starts_with("imports/") || p.starts_with("buildings/")) {
        let _ = path;
        items(doc, &mut known);
    }
    for (path, doc) in documents.iter().filter(|(p, _)| p.starts_with("imports/")) {
        let Some(outcome) = doc.get("outcome") else { continue };
        let mut own = BTreeMap::new();
        items(&doc["buildings"], &mut own);
        let listed = outcome["items"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let orphaned = outcome["orphaned"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let mut named: Vec<&str> = Vec::new();
        for x in listed {
            named.extend(x["item"].as_str());
            named.extend(strings(&x["from"]));
            named.extend(strings(&x["candidates"]));
            let (Some(item), Some(state)) = (x["item"].as_str(), x["state"].as_str()) else { continue };
            match state {
                "live" | "conflict" | "excluded" if !own.contains_key(item) => errors
                    .push(format!("{path}: the outcome lists {item} as {state}, but the import holds no such item")),
                "orphaned" | "gone" if own.contains_key(item) => {
                    errors.push(format!("{path}: the outcome lists {item} as {state}, but the import still holds it"))
                }
                _ => {}
            }
            let kept = orphaned.iter().any(|o| o["item"].as_str() == Some(item));
            if state == "orphaned" && !kept {
                errors
                    .push(format!("{path}: the outcome lists {item} as orphaned, but keeps nothing of it (orphaned)"));
            }
        }
        for o in orphaned {
            named.extend(o["item"].as_str());
            named.extend(o["appliedTo"].as_str());
            let Some(item) = o["item"].as_str() else { continue };
            let settled = o["discarded"] == true || o["appliedTo"].is_string();
            let as_orphaned = listed.iter().any(|x| x["item"].as_str() == Some(item) && x["state"] == "orphaned");
            if !settled && !as_orphaned {
                errors.push(format!("{path}: the outcome keeps additions of {item}, but does not list it as orphaned"));
            }
        }
        for id in named {
            if !known.contains_key(id) {
                errors.push(format!("{path}: the outcome names {id}, which no import or building of the project has"));
            }
        }
        // What is orphaned is held by the keys an earlier import of the same model gave it.
        let before = earlier(documents, doc["planState"].as_str().unwrap_or_default());
        if before.is_empty() {
            if !orphaned.is_empty() {
                notes.push(format!(
                    "{path}: no earlier import of its model is here, so the keys of what it keeps as orphaned cannot be told"
                ));
            }
            continue;
        }
        let mut held: HashSet<&str> = HashSet::new();
        for d in &before {
            let mut all = BTreeMap::new();
            items(&d["buildings"], &mut all);
            for v in all.values() {
                held.extend(strings(&v["source"]["ids"]));
            }
        }
        for o in orphaned {
            for key in strings(&o["keys"]).filter(|k| !held.contains(k)) {
                errors.push(format!(
                    "{path}: the outcome keeps {} as orphaned by the key {key}, which no earlier import of its model held",
                    o["item"].as_str().unwrap_or("an item")
                ));
            }
        }
    }
    (errors, notes)
}
