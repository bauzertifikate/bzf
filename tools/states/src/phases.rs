// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Which items of a building count (README, "One state"): an item's `phase` says whether it stands and stays
//! (`existing`), stands and goes (`demolished`) or is to be built (`new`), and what a calculation counts follows from
//! it and from the moment it calculates for. One function, [`counted`], so that every program counts the same items.
//!
//! | `phase` | As it stands | As it stands, where nothing stands | After a step, a target or a variant |
//! |---|---|---|---|
//! | `existing` | counts | — | counts |
//! | `demolished` | counts | — | left out |
//! | `new` | left out | counts | counts |
//! | not stated | counts | — | counts |
//! | a newer value | left out | left out | left out |
//!
//! "Not stated" is a building document of schema version 1.4 or higher without the field. In one of 1.3 or lower an
//! absent phase is `new`, as those versions defined it.

use serde_json::Value;
use std::collections::{BTreeMap, HashMap, VecDeque};

/// The moment a calculation is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// The building as it stands.
    Standing,
    /// A state after its work is done: after a roadmap's step, its target, a variant's, or the building as it stands
    /// once the work under way is finished.
    After,
}

/// Why an item is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeftOut {
    /// It is to be built, and the building as it stands is asked for.
    BeingBuilt,
    /// It goes, and a state after the work is asked for.
    BeingRemoved,
    /// Its phase is a value this edition does not know.
    Unknown,
    /// The item it is in or part of (`host`, `of`, `within`, or the dormer that holds it), by its id, is left out.
    With(String),
}

/// A building with the items that count.
#[derive(Clone, Debug, PartialEq)]
pub struct Counted {
    /// The building document without the items left out.
    pub building: Value,
    /// The items left out by their ids, and why.
    pub left_out: BTreeMap<String, LeftOut>,
    /// The items that state no phase and are read as standing: a method lists them as its reading.
    pub unstated: Vec<String>,
}

/// An item's phase as the document's version reads it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Existing,
    Demolished,
    New,
    Unstated,
    Unknown,
}

/// The lists of items that have a phase, in a building, a part, a storey and a dormer.
const BUILDING: [&str; 1] = ["systems"];
const PART: [&str; 5] = ["roofs", "roofOpenings", "dormers", "components", "surfaces"];
const STOREY: [&str; 6] = ["walls", "spaces", "slabs", "openings", "elements", "components"];
const DORMER: [&str; 1] = ["openings"];

/// The fields by which an item says which other item it is in or part of, and goes with.
const WITH: [&str; 3] = ["host", "of", "within"];

/// Whether an absent phase means `new`: in a building document of schema version 1.0 to 1.3.
fn absent_is_new(building: &Value) -> bool {
    let minor = building["schema"].as_str().and_then(|s| s.strip_prefix("1.")).and_then(|m| m.parse::<u32>().ok());
    minor.is_some_and(|minor| minor < 4)
}

fn phase(item: &Value, absent_is_new: bool) -> Phase {
    match item.get("phase") {
        None if absent_is_new => Phase::New,
        None => Phase::Unstated,
        Some(phase) => match phase.as_str() {
            Some("existing") => Phase::Existing,
            Some("demolished") => Phase::Demolished,
            Some("new") => Phase::New,
            _ => Phase::Unknown,
        },
    }
}

/// Calls `f` with every list of `building` whose items have a phase.
fn lists(building: &mut Value, f: &mut impl FnMut(&mut Vec<Value>)) {
    fn of(holder: &mut Value, keys: &[&str], f: &mut impl FnMut(&mut Vec<Value>)) {
        for key in keys {
            if let Some(list) = holder.get_mut(*key).and_then(Value::as_array_mut) {
                f(list);
            }
        }
    }
    fn each<'v>(holder: &'v mut Value, key: &str) -> impl Iterator<Item = &'v mut Value> {
        holder.get_mut(key).and_then(Value::as_array_mut).into_iter().flatten()
    }
    of(building, &BUILDING, f);
    for part in each(building, "parts") {
        of(part, &PART, f);
        each(part, "dormers").for_each(|dormer| of(dormer, &DORMER, f));
        each(part, "storeys").for_each(|storey| of(storey, &STOREY, f));
    }
}

/// The ids of the items `item` is in or part of.
fn with(item: &Value) -> impl Iterator<Item = &str> {
    WITH.iter().filter_map(|field| item[*field].as_str())
}

/// `building` (the building as it stands, or a state [`crate::derive()`] gives) with the items that count at `when`. A
/// document holding conflicts is settled first.
pub fn counted(building: &Value, when: When) -> Counted {
    let mut building = building.clone();
    let legacy = absent_is_new(&building);
    let mut stands = false;
    let mut unstated = Vec::new();
    // What goes with an item, by the item's id.
    let mut dependents: HashMap<String, Vec<String>> = HashMap::new();
    lists(&mut building, &mut |list| {
        for item in list.iter() {
            let phase = phase(item, legacy);
            stands |= matches!(phase, Phase::Existing | Phase::Demolished | Phase::Unstated);
            let Some(id) = item["id"].as_str() else { continue };
            if phase == Phase::Unstated {
                unstated.push(id.to_string());
            }
            for of in with(item) {
                dependents.entry(of.to_string()).or_default().push(id.to_string());
            }
            // A dormer holds its openings.
            for held in DORMER.iter().filter_map(|key| item[*key].as_array()).flatten() {
                dependents.entry(id.to_string()).or_default().extend(held["id"].as_str().map(String::from));
            }
        }
    });
    let own = |item: &Value| match (phase(item, legacy), when) {
        (Phase::Unknown, _) => Some(LeftOut::Unknown),
        (Phase::New, When::Standing) if stands => Some(LeftOut::BeingBuilt),
        (Phase::Demolished, When::After) => Some(LeftOut::BeingRemoved),
        _ => None,
    };
    let mut left_out: BTreeMap<String, LeftOut> = BTreeMap::new();
    lists(&mut building, &mut |list| {
        for item in list.iter() {
            if let (Some(id), Some(why)) = (item["id"].as_str(), own(item)) {
                left_out.insert(id.to_string(), why);
            }
        }
    });
    // What is in or part of an item left out goes with it, as deep as it goes.
    let mut queue: VecDeque<String> = left_out.keys().cloned().collect();
    while let Some(gone) = queue.pop_front() {
        for id in dependents.remove(&gone).into_iter().flatten() {
            if !left_out.contains_key(&id) {
                left_out.insert(id.clone(), LeftOut::With(gone.clone()));
                queue.push_back(id);
            }
        }
    }
    lists(&mut building, &mut |list| {
        list.retain(|item| {
            let named = item["id"].as_str().is_some_and(|id| left_out.contains_key(id));
            !named && own(item).is_none() && !with(item).any(|id| left_out.contains_key(id))
        })
    });
    unstated.retain(|id| !left_out.contains_key(id));
    Counted { building, left_out, unstated }
}
