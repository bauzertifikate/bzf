// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The format's vectors of states (`vectors/states.json`), run by this library: a reader of this edition's schema that
//! checks no rule of the building document (the states marked `byRules` derive for it).

use bzf_states::{Derived, Error, Knowledge, Reader, State, derive};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

fn read(path: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    serde_json::from_str(&std::fs::read_to_string(root.join(path)).unwrap()).unwrap()
}

fn knowledge() -> Knowledge {
    Knowledge::new(read("schema/bzf/1/building.json"), read("schema/bzf/1/common.json"))
}

fn state(asked: &Value) -> State {
    match asked {
        Value::String(s) if s == "current" => State::Current,
        Value::Object(o) if o.contains_key("variant") => State::Variant(o["variant"].as_str().unwrap().into()),
        Value::Object(o) if o.contains_key("step") => State::Step(o["step"].as_str().unwrap().into()),
        Value::Object(o) if o.contains_key("target") => State::Target(o["target"].as_str().unwrap().into()),
        other => panic!("no state {other}"),
    }
}

fn verdict(result: &Result<Derived, Error>) -> &'static str {
    match result {
        Ok(_) => "derives",
        Err(Error::Broken { .. }) => "broken",
        Err(Error::Unknown { .. }) => "unknown",
        Err(Error::Closed { .. }) => "closed",
    }
}

/// Every variant case of the vectors, as a reader of this edition that checks no rule of the building document.
#[test]
fn every_state_of_the_vectors_is_as_they_say() {
    let vectors = read("vectors/states.json");
    let knows = knowledge();
    let reader = Reader::new(Some(&knows), |_| Vec::new());
    let mut checked = 0;
    for case in vectors["variants"]["cases"].as_array().unwrap() {
        let about = case["about"].as_str().unwrap();
        let building = case.get("building").unwrap_or(&vectors["variants"]["building"]);
        let id = building["id"].as_str().unwrap();
        let mut documents: BTreeMap<String, Value> =
            case["documents"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        documents.insert(format!("buildings/{id}.json"), building.clone());
        for asked in case["states"].as_array().unwrap() {
            let result = derive(id, &documents, &state(&asked["state"]), &reader);
            let expected = if asked["byRules"] == true { "derives" } else { asked["verdict"].as_str().unwrap() };
            assert_eq!(verdict(&result), expected, "{about}: {}: {result:?}", asked["state"]);
            if asked["byRules"] != true {
                check_details(about, asked, &result);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 74);
}

/// What a vector says beside its verdict: the place named, what the building holds, what the state rests on, the chain
/// applied, the apps.
pub fn check_details(about: &str, asked: &Value, result: &Result<Derived, Error>) {
    if let Some(at) = asked.get("at") {
        let place = match result {
            Err(Error::Broken { at, .. } | Error::Unknown { at, .. }) => at.as_deref().cloned(),
            _ => None,
        };
        let place = place.unwrap_or_else(|| panic!("{about}: no place in {result:?}"));
        let mut named = json!({"document": place.document});
        if let Some(step) = place.step {
            named["step"] = json!(step);
        }
        if let Some(measure) = place.measure {
            named["measure"] = json!(measure);
        }
        if let Some(change) = place.change {
            named["change"] = json!(change);
        }
        assert_eq!(&named, at, "{about}: {result:?}");
    }
    let Ok(derived) = result else { return };
    for pair in asked["holds"].as_array().into_iter().flatten() {
        let there = derived.building.pointer(pair[0].as_str().unwrap()).cloned().unwrap_or(Value::Null);
        assert_eq!(there, pair[1], "{about}: {}", pair[0]);
    }
    if let Some(reads) = asked.get("reads") {
        assert_eq!(&json!(derived.read), reads, "{about}");
    }
    if let Some(chain) = asked.get("chain") {
        let applied: Vec<String> = (derived.chain.iter())
            .map(|a| match &a.step {
                Some(step) => format!("{}#{step}", a.document),
                None => a.document.clone(),
            })
            .collect();
        assert_eq!(&json!(applied), chain, "{about}");
    }
    if let Some(apps) = asked.get("apps") {
        assert_eq!(&json!(derived.apps()), apps, "{about}");
    }
}

/// The roadmap cases: a state the vectors call known to a reader that knows `apps` derives here with no change of
/// another app; an unknown one is unknown here, or hands back a change of an app that reader does not know.
#[test]
fn a_roadmap_s_states_are_known_as_the_vectors_say() {
    let vectors = read("vectors/states.json");
    let knows = knowledge();
    let reader = Reader::new(Some(&knows), |_| Vec::new());
    let building = &vectors["building"];
    let id = building["id"].as_str().unwrap();
    let mut checked = 0;
    for case in vectors["cases"].as_array().unwrap() {
        let about = case["about"].as_str().unwrap();
        let apps: Vec<&str> = case["apps"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
        let roadmap = &case["roadmap"];
        let rid = roadmap["id"].as_str().unwrap();
        let documents = BTreeMap::from([
            (format!("buildings/{id}.json"), building.clone()),
            (format!("roadmaps/{rid}.json"), roadmap.clone()),
        ]);
        for state in case["states"].as_array().unwrap() {
            let (name, known) = (state[0].as_str().unwrap(), state[1] == "known");
            let asked = match name {
                "current" => State::Current,
                "target" => State::Target(rid.into()),
                step => State::Step(step.into()),
            };
            let result = derive(id, &documents, &asked, &reader);
            let told = match &result {
                Ok(derived) => derived.apps().iter().all(|app| apps.contains(app)),
                Err(Error::Unknown { .. }) => false,
                Err(e) => panic!("{about}, {name}: {e:?}"),
            };
            assert_eq!(told, known, "{about}, {name}: {result:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 31);
}
