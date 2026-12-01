// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Variants, `variants/<id>.json` (README, "Variants"): which state a reader can derive for one, and what a
//! project says of its variants that their schema cannot catch.

use crate::project::{each, states};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

/// What a reader can tell of a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Open, and the reader derives its state.
    Open,
    /// Open, and its changes do not apply to its base state, for these reasons: a target that is not there, a base
    /// that has no state. The reader derives no figures for it and keeps it as it is.
    Broken(Vec<String>),
    /// Open, or of a status the reader does not know, and the reader cannot derive its state, for this reason: a
    /// change it does not know or of an app whose documents it does not have, a base whose state it cannot derive.
    Unknown(String),
    /// Adopted: its changes are in the building document, and it is kept as the record of what was chosen.
    Adopted,
    /// Dropped: kept, never applied.
    Dropped,
}

/// The path of the variant `id` under `Daten/`.
pub fn path_of(id: &str) -> String {
    format!("variants/{id}.json")
}

/// The ids of the items in `value`, at any depth.
fn ids_in(value: &Value) -> HashSet<String> {
    let mut ids = HashSet::new();
    each(value, &mut |v| {
        if let Some(id) = v.get("id").and_then(Value::as_str) {
            ids.insert(id.to_string());
        }
    });
    ids
}

/// The building document whose id is `id`.
fn building<'a>(documents: &'a BTreeMap<String, Value>, id: &str) -> Option<&'a Value> {
    let buildings = documents.iter().filter(|(path, _)| path.starts_with("buildings/"));
    buildings.map(|(_, doc)| doc).find(|doc| doc["id"].as_str() == Some(id))
}

/// The roadmap holding the step `id`, with its path.
fn roadmap_with_step<'a>(documents: &'a BTreeMap<String, Value>, id: &str) -> Option<(&'a str, &'a Value)> {
    let roadmaps = documents.iter().filter(|(path, _)| path.starts_with("roadmaps/"));
    let has = |doc: &Value| doc["steps"].as_array().into_iter().flatten().any(|step| step["id"].as_str() == Some(id));
    roadmaps.map(|(path, doc)| (path.as_str(), doc)).find(|(_, doc)| has(doc))
}

/// Why one change does not apply.
enum Fails {
    /// It names an item that is not in the state it applies to.
    Missing(String),
    /// The reader does not apply this kind of change.
    Unknown(String),
}

/// Applies `change` to the ids of a state: what it removes leaves, what it adds comes in. `ops` are the kinds of change
/// the reader applies to the building document, `apps` the apps whose own changes it applies.
fn apply(ids: &mut HashSet<String>, change: &Value, ops: &[&str], apps: &[&str]) -> Result<(), Fails> {
    let named = |key: &str| change[key].as_str().unwrap_or_default().to_string();
    let op = change["op"].as_str().unwrap_or_default();
    match op {
        "app" => match change["app"].as_str() {
            Some(app) if apps.contains(&app) && change["change"].is_object() => Ok(()),
            app => Err(Fails::Unknown(format!("a change of the app {}", app.unwrap_or("not named")))),
        },
        _ if !ops.contains(&op) => Err(Fails::Unknown(format!("a change of the op \"{op}\""))),
        "set" if !ids.contains(&named("target")) => Err(Fails::Missing(format!(
            "it sets {} of {}, which is not in its base state",
            change["field"],
            named("target")
        ))),
        "remove" if !ids.remove(&named("target")) => {
            Err(Fails::Missing(format!("it removes {}, which is not in its base state", named("target"))))
        }
        "add" if !ids.contains(&named("into")) => {
            Err(Fails::Missing(format!("it adds into {}, which is not in its base state", named("into"))))
        }
        "add" => {
            let added = ids_in(&change["item"]);
            let mut held: Vec<&String> = added.intersection(ids).collect();
            held.sort();
            if let Some(held) = held.first() {
                return Err(Fails::Missing(format!("it adds {held}, which its base state already holds")));
            }
            ids.extend(added);
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The ids of a variant's base state, or why it has none a reader can tell.
fn base(
    variant: &Value,
    documents: &BTreeMap<String, Value>,
    ops: &[&str],
    apps: &[&str],
    seen: &mut Vec<String>,
) -> Result<HashSet<String>, State> {
    let broken = |reason: String| State::Broken(vec![reason]);
    let of = variant["building"].as_str().unwrap_or_default();
    let Some(doc) = building(documents, of) else { return Err(broken(format!("its building {of} is not here"))) };
    let mut ids = ids_in(doc);
    let Some(base) = variant["base"].as_str() else { return Ok(ids) };
    if let Some(other) = documents.get(&path_of(base)) {
        if other["building"].as_str() != Some(of) {
            return Err(broken(format!("its base {base} is a variant of another building")));
        }
        return match derive(base, documents, ops, apps, seen) {
            (State::Open, Some(after)) => Ok(after),
            // An adopted variant's changes are in the building already.
            (State::Adopted, _) => Ok(ids),
            (State::Dropped, _) => Err(broken(format!("its base {base} is dropped"))),
            (State::Unknown(why), _) => Err(State::Unknown(format!("its base {base}: {why}"))),
            _ => Err(broken(format!("its base {base} is broken"))),
        };
    }
    let Some((_, roadmap)) = roadmap_with_step(documents, base) else {
        return Err(broken(format!("its base {base} is no roadmap step or variant here")));
    };
    if roadmap["building"].as_str() != Some(of) {
        return Err(broken(format!("its base {base} is a step of another building's roadmap")));
    }
    let steps = roadmap["steps"].as_array().map(Vec::as_slice).unwrap_or_default();
    let step = steps.iter().find(|step| step["id"].as_str() == Some(base)).unwrap_or(&Value::Null);
    match step.get("status").map_or(Some("planned"), Value::as_str) {
        // A done step's changes are in the building already.
        Some("done") => return Ok(ids),
        Some("declined") => return Err(broken(format!("its base {base} is a declined step"))),
        _ => {}
    }
    let known = states(roadmap, ops, apps).into_iter().any(|(state, known)| state == base && known);
    if !known {
        return Err(State::Unknown(format!("the state after its base step {base} cannot be derived")));
    }
    // The changes of every planned step up to the base, in order.
    for step in steps {
        if step.get("status").is_none_or(|s| s.as_str() == Some("planned")) {
            let changes = step["measures"].as_array().into_iter().flatten().flat_map(|m| m["changes"].as_array());
            for change in changes.flatten() {
                let _ = apply(&mut ids, change, ops, apps);
            }
        }
        if step["id"].as_str() == Some(base) {
            break;
        }
    }
    Ok(ids)
}

/// A variant's state, and the ids of its items where it is open.
fn derive(
    id: &str,
    documents: &BTreeMap<String, Value>,
    ops: &[&str],
    apps: &[&str],
    seen: &mut Vec<String>,
) -> (State, Option<HashSet<String>>) {
    let Some(variant) = documents.get(&path_of(id)) else {
        return (State::Broken(vec![format!("{id} is no variant here")]), None);
    };
    match variant.get("status").map_or(Some("open"), Value::as_str) {
        Some("open") => {}
        Some("adopted") => return (State::Adopted, None),
        Some("dropped") => return (State::Dropped, None),
        status => return (State::Unknown(format!("its status {}", status.unwrap_or("is no text"))), None),
    }
    if seen.iter().any(|s| s == id) {
        return (State::Broken(vec!["its base leads back to itself".into()]), None);
    }
    seen.push(id.to_string());
    let base = base(variant, documents, ops, apps, seen);
    seen.pop();
    let mut ids = match base {
        Ok(ids) => ids,
        Err(state) => return (state, None),
    };
    let before = ids.clone();
    let (mut broken, mut unknown) = (Vec::new(), None);
    for change in variant["changes"].as_array().into_iter().flatten() {
        match apply(&mut ids, change, ops, apps) {
            Ok(()) => {}
            Err(Fails::Missing(why)) => broken.push(why),
            // A change of an app's documents leaves the building's items as they are, so the later changes can still
            // be told; after a change of an op the reader does not know, it cannot tell which items there are.
            Err(Fails::Unknown(why)) if change["op"] == "app" => unknown = unknown.or(Some(why)),
            Err(Fails::Unknown(why)) => return (State::Unknown(unknown.unwrap_or(why)), None),
        }
    }
    for item in variant["affects"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if !before.contains(item) && !ids.contains(item) {
            broken.push(format!("it affects {item}, which is not in its base state"));
        }
    }
    broken.extend(dangling(variant, documents, &ids));
    match (broken.is_empty(), unknown) {
        (false, _) => (State::Broken(broken), None),
        (true, Some(why)) => (State::Unknown(why), None),
        (true, None) => (State::Open, Some(ids)),
    }
}

/// The references by `of` and `host` that the state `ids` of `variant` leaves without their item: a component or
/// element `of` a slab the variant removed, an opening whose `host` it removed. Each makes the variant broken, never an
/// error, and nothing is removed along with it. The references are the building's, with what the variant's own changes
/// add and set.
fn dangling(variant: &Value, documents: &BTreeMap<String, Value>, ids: &HashSet<String>) -> Vec<String> {
    let mut refs: BTreeMap<(String, &'static str), String> = BTreeMap::new();
    let collect = |value: &Value, refs: &mut BTreeMap<(String, &'static str), String>| {
        each(value, &mut |v| {
            let Some(id) = v.get("id").and_then(Value::as_str) else { return };
            for field in ["of", "host"] {
                if let Some(target) = v.get(field).and_then(Value::as_str) {
                    refs.insert((id.to_string(), field), target.to_string());
                }
            }
        });
    };
    if let Some(doc) = building(documents, variant["building"].as_str().unwrap_or_default()) {
        collect(doc, &mut refs);
    }
    for change in variant["changes"].as_array().into_iter().flatten() {
        match change["op"].as_str() {
            Some("add") => collect(&change["item"], &mut refs),
            Some("set") => {
                let (target, field) = (change["target"].as_str().unwrap_or_default(), change["field"].as_str());
                for known in ["of", "host"].into_iter().filter(|f| field == Some(*f)) {
                    match change["value"].as_str() {
                        Some(value) => refs.insert((target.to_string(), known), value.to_string()),
                        None => refs.remove(&(target.to_string(), known)),
                    };
                }
            }
            _ => {}
        }
    }
    (refs.into_iter())
        .filter(|((item, _), target)| ids.contains(item) && !ids.contains(target))
        .map(|((item, field), target)| format!("{item} names {target} in `{field}`, which is not in its state"))
        .collect()
}

/// What a reader can tell of the variant `id` of a project (README, "Variants"). `ops` are the kinds of change it
/// applies to the building document (`project::BUILDING_OPS`), `apps` the apps whose own changes (op `app`) it
/// applies, those whose documents it has. Whether a variant is broken is never stored: it is told from the variant,
/// its base and the building as they are now.
pub fn state(id: &str, documents: &BTreeMap<String, Value>, ops: &[&str], apps: &[&str]) -> State {
    derive(id, documents, ops, apps, &mut Vec::new()).0
}

/// The variants of a project by their ids, in the order of their paths.
pub fn variants(documents: &BTreeMap<String, Value>) -> Vec<(&str, &str, &Value)> {
    let found = documents.iter().filter_map(|(path, doc)| {
        let id = path.strip_prefix("variants/")?.strip_suffix(".json")?;
        Some((path.as_str(), id, doc))
    });
    found.collect()
}

/// What breaks a rule among a project's variants: one that names a building the project does not have, a base that is
/// no roadmap step or variant of the project, or one of another building, a base that leads back to the variant, a
/// and a document whose id is not its file's name. A broken variant is no error: a change of the building may break it
/// (a target gone, an item it adds now in the building because another variant was adopted), and a reader says so.
pub fn errors(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (path, id, variant) in variants(documents) {
        if variant["id"].as_str().is_some_and(|own| own != id) {
            found.push(format!("{path}: its id is {}, not that of its file", variant["id"]));
        }
        let of = variant["building"].as_str();
        if let Some(of) = of.filter(|of| building(documents, of).is_none()) {
            found.push(format!("{path}: its building {of} is no building of the project"));
        }
        if let Some(base) = variant["base"].as_str() {
            match (documents.get(&path_of(base)), roadmap_with_step(documents, base)) {
                (Some(other), _) if other["building"].as_str() != of => {
                    found.push(format!("{path}: its base {base} is a variant of another building"));
                }
                (Some(_), _) => {}
                (None, Some((_, roadmap))) if roadmap["building"].as_str() != of => {
                    found.push(format!("{path}: its base {base} is a step of another building's roadmap"));
                }
                (None, Some(_)) => {}
                (None, None) => {
                    found.push(format!("{path}: its base {base} is no roadmap step or variant of the project"))
                }
            }
        }
        // Along the bases: back to this variant is a cycle.
        let mut next = variant["base"].as_str();
        let mut seen = HashSet::new();
        while let Some(base) = next.filter(|base| seen.insert(base.to_string())) {
            if base == id {
                found.push(format!("{path}: its base leads back to itself"));
                break;
            }
            next = documents.get(&path_of(base)).and_then(|doc| doc["base"].as_str());
        }
    }
    found
}

/// What a reader should know of a project's variants: for each, whether it is open, broken (and why), adopted,
/// dropped, or of a state this reader cannot derive. `ops` and `apps` as for [`state`].
pub fn notes(documents: &BTreeMap<String, Value>, ops: &[&str], apps: &[&str]) -> Vec<String> {
    let told = |(path, id, _): (&str, &str, &Value)| match state(id, documents, ops, apps) {
        State::Open => format!("{path}: open"),
        State::Broken(why) => format!("{path}: broken, so no figures are derived for it: {}", why.join("; ")),
        State::Unknown(why) => format!("{path}: its state cannot be derived by this program: {why}"),
        State::Adopted => format!("{path}: adopted, kept as the record of what was chosen"),
        State::Dropped => format!("{path}: dropped, never applied"),
    };
    variants(documents).into_iter().map(told).collect()
}

/// Where a result's figures for a variant's state do not name what that state rests on among their inputs: the
/// variant, every variant it rests on through `base`, and the roadmap of a step one of them rests on. Without them, a
/// change to one of these would leave the result current.
pub fn not_among_inputs(result: &Value, documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for figures in result["figures"].as_array().into_iter().flatten() {
        let Some(state) = figures["state"].as_str().filter(|s| documents.contains_key(&path_of(s))) else { continue };
        let mut needed = Vec::new();
        let mut next = Some(state);
        let mut seen = HashSet::new();
        while let Some(id) = next.filter(|id| seen.insert(id.to_string())) {
            match documents.get(&path_of(id)) {
                Some(variant) => {
                    needed.push(path_of(id));
                    next = variant["base"].as_str();
                }
                None => {
                    needed.extend(roadmap_with_step(documents, id).map(|(path, _)| path.to_string()));
                    next = None;
                }
            }
        }
        for path in needed.iter().filter(|path| result["inputs"].get(path.as_str()).is_none()) {
            found.push(format!("figures for the variant {state}, and {path} is not among its inputs"));
        }
    }
    found
}
