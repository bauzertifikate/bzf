// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Variants, `variants/<id>.json` (README, "Variants"): what a reader can tell of each, by the format's derivation of
//! states (`bzf-states`), and what a project says of its variants that their schema cannot catch.

use crate::schemas::{SOURCES, Schemas};
use bzf_states::{Closed, Error, Knowledge, Reader};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

/// What a reader can tell of a variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Open, and the reader derives its state.
    Open,
    /// Open, and it has no state: a change does not apply to its base state, its base has no state, or a document it
    /// rests on is not valid. The reader derives no figures for it and keeps it as it is.
    Broken(Vec<String>),
    /// Open, or of a status the reader does not know, and the reader cannot derive its state, for this reason: a
    /// change it does not know, of an app whose documents it does not have, or one that leaves a value or member its
    /// edition does not name; a base whose state it cannot derive; a document of another major version.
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

/// What this program knows of the building document: the schemas of its edition.
pub fn knowledge() -> Knowledge {
    let schema = |name: &str| -> Value {
        let text = SOURCES.iter().find(|(n, _)| *n == name).expect("a built-in schema").1;
        serde_json::from_str(text).expect("a built-in schema is JSON")
    };
    Knowledge::new(schema("building"), schema("common"))
}

/// The rules of the building document this program checks on a state's building at `path`, with the project's other
/// `documents`: its schema, and what it says against itself or the project ([`crate::project::inconsistent`]). Each
/// breach one line.
pub fn rules<'a>(
    schemas: &'a Schemas,
    documents: &'a BTreeMap<String, Value>,
    path: String,
) -> impl Fn(&Value) -> Vec<String> + 'a {
    move |doc: &Value| {
        let mut found: Vec<String> =
            schemas.errors("building", doc).into_iter().map(|e| format!("{path}: {e}")).collect();
        let mut documents = documents.clone();
        documents.insert(path.clone(), doc.clone());
        found.extend(crate::project::inconsistent(&documents).into_iter().filter(|e| e.starts_with(path.as_str())));
        found
    }
}

/// What a reader can tell of the variant `id` of a project (README, "Variants"): the format's derivation
/// (`bzf_states::derive`) with this program's edition and rules. `apps` are the apps whose own changes (op `app`) the
/// reader applies, those whose documents it has: a state holding a change of another app is unknown to it. Whether a
/// variant is broken is never stored: it is told from the variant, its base and the building as they are now.
pub fn state(id: &str, documents: &BTreeMap<String, Value>, apps: &[&str], schemas: &Schemas) -> State {
    let Some(variant) = documents.get(&path_of(id)) else {
        return State::Broken(vec![format!("{id} is no variant here")]);
    };
    let of = variant["building"].as_str().unwrap_or_default();
    let path = format!("buildings/{of}.json");
    if building(documents, of).is_none() || !documents.contains_key(&path) {
        return State::Broken(vec![format!("its building {of} is not here")]);
    }
    let knows = knowledge();
    let reader = Reader::new(Some(&knows), rules(schemas, documents, path));
    let own = path_of(id);
    // Where a reason lies in another document than the variant's own, the note says where.
    let told = |text: String, at: Option<&bzf_states::Place>| match at {
        Some(at) if at.document != own => format!("{text} (in {at})"),
        _ => text,
    };
    match bzf_states::derive(of, documents, &bzf_states::State::Variant(id.to_string()), &reader) {
        Ok(derived) => match derived.app.iter().find(|change| !apps.contains(&change.app.as_str())) {
            Some(change) => State::Unknown(told(format!("a change of the app {}", change.app), Some(&change.at))),
            None => State::Open,
        },
        Err(Error::Broken { at, why }) => State::Broken(vec![told(why.to_string(), at.as_deref())]),
        Err(Error::Unknown { at, why }) => State::Unknown(told(why.to_string(), at.as_deref())),
        Err(Error::Closed { status: Closed::Adopted, .. }) => State::Adopted,
        Err(Error::Closed { .. }) => State::Dropped,
    }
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
/// no roadmap step or variant of the project, or one of another building, a base that leads back to the variant, and a
/// document whose id is not its file's name. A broken variant is no error: a change of the building may break it (a
/// target gone, an item it adds now in the building because another variant was adopted), and a reader says so.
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
/// dropped, or of a state this reader cannot derive. `apps` as for [`state`].
pub fn notes(documents: &BTreeMap<String, Value>, apps: &[&str], schemas: &Schemas) -> Vec<String> {
    let told = |(path, id, _): (&str, &str, &Value)| match state(id, documents, apps, schemas) {
        State::Open => format!("{path}: open"),
        State::Broken(why) => format!("{path}: broken, so no figures are derived for it: {}", why.join("; ")),
        State::Unknown(why) => format!("{path}: its state cannot be derived by this program: {why}"),
        State::Adopted => format!("{path}: adopted, kept as the record of what was chosen"),
        State::Dropped => format!("{path}: dropped, never applied"),
    };
    variants(documents).into_iter().map(told).collect()
}

/// Where a result's figures for a variant's state do not name what that state rests on among their inputs: the
/// documents its derivation reads (`bzf_states::Derived::read`): the variant, every variant it rests on through `base`
/// up to an adopted one, whose base it does not read, and the roadmap of a step one of them rests on. Without them, a
/// change to one of these would leave the result current. A state that cannot be derived asks for nothing here.
pub fn not_among_inputs(result: &Value, documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for figures in result["figures"].as_array().into_iter().flatten() {
        let Some(state) = figures["state"].as_str() else { continue };
        let Some(variant) = documents.get(&path_of(state)) else { continue };
        let of = variant["building"].as_str().unwrap_or_default();
        let asked = bzf_states::State::Variant(state.to_string());
        let Ok(derived) = bzf_states::derive(of, documents, &asked, &Reader::plain()) else { continue };
        let needed = derived.read.iter().filter(|path| path.starts_with("variants/") || path.starts_with("roadmaps/"));
        for path in needed.filter(|path| result["inputs"].get(path.as_str()).is_none()) {
            found.push(format!("figures for the variant {state}, and {path} is not among its inputs"));
        }
    }
    found
}
