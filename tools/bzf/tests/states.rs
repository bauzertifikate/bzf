// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The states this program derives (by `bzf-states`, with its edition and the building document's rules it checks),
//! against the public vectors in `vectors/states.json`, and what a reader that does not know the app can tell of the
//! example's roadmap, whose hydraulic balance is a change of the op `app`.

use bzf::schemas::Schemas;
use bzf::variant::{knowledge, rules};
use bzf_states::{Error, Reader, State, derive};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../vectors/states.json")).unwrap()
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

/// Every variant case of the vectors, as this program derives it: the states marked `byRules` broken too, since it
/// checks the building document's rules. Each document of a case is one a reader may meet: valid as its schema has it.
#[test]
fn the_vectors_states_are_as_this_program_derives_them() {
    let schemas = Schemas::new();
    let knows = knowledge();
    let vectors = vectors();
    let mut checked = 0;
    for case in vectors["variants"]["cases"].as_array().unwrap() {
        let about = case["about"].as_str().unwrap();
        let building = case.get("building").unwrap_or(&vectors["variants"]["building"]);
        let id = building["id"].as_str().unwrap();
        let path = format!("buildings/{id}.json");
        let mut documents: BTreeMap<String, Value> =
            case["documents"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        documents.insert(path.clone(), building.clone());
        if building["schema"].as_str().is_some_and(|s| s.starts_with("1.")) {
            assert!(schemas.errors("building", building).is_empty(), "{about}");
        }
        let reader = Reader::new(Some(&knows), rules(&schemas, &documents, path));
        for asked in case["states"].as_array().unwrap() {
            let result = derive(id, &documents, &state(&asked["state"]), &reader);
            let verdict = match &result {
                Ok(_) => "derives",
                Err(Error::Broken { .. }) => "broken",
                Err(Error::Unknown { .. }) => "unknown",
                Err(Error::Closed { .. }) => "closed",
            };
            assert_eq!(verdict, asked["verdict"], "{about}: {}: {result:?}", asked["state"]);
            checked += 1;
        }
    }
    assert_eq!(checked, 74);
}

/// The roadmap cases: a state the vectors call known to a reader that knows `apps` derives with no change of another
/// app; an unknown one is unknown, or holds a change of an app that reader does not know.
#[test]
fn a_roadmap_s_states_are_known_as_the_vectors_say() {
    let schemas = Schemas::new();
    let vectors = vectors();
    let building = &vectors["building"];
    assert!(schemas.errors("building", building).is_empty());
    let id = building["id"].as_str().unwrap();
    let cases = vectors["cases"].as_array().unwrap();
    assert!(cases.len() >= 7);
    for case in cases {
        let about = case["about"].as_str().unwrap();
        let errors = schemas.errors("roadmap", &case["roadmap"]);
        assert!(errors.is_empty(), "{about}: {errors:?}");
        let apps: Vec<&str> = case["apps"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
        let rid = case["roadmap"]["id"].as_str().unwrap();
        let documents = BTreeMap::from([
            (format!("buildings/{id}.json"), building.clone()),
            (format!("roadmaps/{rid}.json"), case["roadmap"].clone()),
        ]);
        for pair in case["states"].as_array().unwrap() {
            let (name, known) = (pair[0].as_str().unwrap(), pair[1] == "known");
            let asked = match name {
                "current" => State::Current,
                "target" => State::Target(rid.into()),
                step => State::Step(step.into()),
            };
            let told = match derive(id, &documents, &asked, &Reader::plain()) {
                Ok(derived) => derived.apps().iter().all(|app| apps.contains(app)),
                Err(Error::Unknown { .. }) => false,
                Err(e) => panic!("{about}, {name}: {e}"),
            };
            assert_eq!(told, known, "{about}, {name}");
        }
    }
}

/// The example as edition 0.5 had it: its first planned step balances the heating by a change only the
/// Energieberatung's own document model knows. (Since 0.6 it sets the distribution's `balancing`, which every reader
/// can tell: the states are then known without the app.) A reader that does not know that app can tell the building as it stands and nothing after
/// it; a reader that knows the app, every state.
#[test]
fn a_reader_that_does_not_know_the_app_cannot_tell_the_example_s_later_states() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/haus-am-hang/Daten");
    let read = |path: &str| -> Value { serde_json::from_slice(&std::fs::read(data.join(path)).unwrap()).unwrap() };
    let building = "buildings/019a5e00-0000-7000-8000-000000000002.json";
    let roadmap = "roadmaps/019a5e00-0000-7000-8000-00000000002c.json";
    let mut documents = BTreeMap::from([(building.to_string(), read(building)), (roadmap.to_string(), read(roadmap))]);
    let steps = [
        "019a5e00-0000-7000-8000-000000000021",
        "019a5e00-0000-7000-8000-000000000022",
        "019a5e00-0000-7000-8000-000000000023",
    ];
    let mut states = vec![State::Current];
    states.extend(steps.iter().map(|s| State::Step(s.to_string())));
    states.push(State::Target("019a5e00-0000-7000-8000-00000000002c".into()));
    let known = |documents: &BTreeMap<String, Value>, apps: &[&str]| -> Vec<bool> {
        let told =
            |state: &State| match derive("019a5e00-0000-7000-8000-000000000002", documents, state, &Reader::plain()) {
                Ok(derived) => derived.apps().iter().all(|app| apps.contains(app)),
                Err(_) => false,
            };
        states.iter().map(told).collect()
    };
    assert_eq!(known(&documents, &[]), [true; 5]);
    documents.get_mut(roadmap).unwrap()["steps"][1]["measures"][1]["changes"] =
        json!([{"op": "app", "app": "energieberatung", "change": {"change": "setPlant"}}]);
    assert_eq!(known(&documents, &[]), [true, false, false, false, false]);
    assert_eq!(known(&documents, &["energieberatung"]), [true; 5]);
}
