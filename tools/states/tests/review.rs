// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The cases of the independent review of the derivation (an id set by pointer, one change bringing one id twice, a
//! document of the wrong shape, a value or member the reader does not know, another major version of the building, a
//! document under another id's name, what a state rests on), on the format's examples.

use bzf_states::{Derived, Error, Knowledge, Reader, State, Why, derive};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const O: &str = "019a5e03-0000-7000-8000-000000000";
const H: &str = "019a5e00-0000-7000-8000-000000000";
const ROADMAP: &str = "roadmaps/019a5e00-0000-7000-8000-00000000002c.json";

fn o(end: &str) -> String {
    format!("{O}{end}")
}
fn h(end: &str) -> String {
    format!("{H}{end}")
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn example(name: &str) -> BTreeMap<String, Value> {
    let data = root().join("examples").join(name).join("Daten");
    let mut documents = BTreeMap::new();
    let mut folders = vec![data.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "json") {
                let name = path.strip_prefix(&data).unwrap().to_str().unwrap().replace('\\', "/");
                documents.insert(name, read(&path));
            }
        }
    }
    documents
}

fn knowledge() -> Knowledge {
    Knowledge::new(read(&root().join("schema/bzf/1/building.json")), read(&root().join("schema/bzf/1/common.json")))
}

/// The office with a variant `0e0` of `changes` over the building as it stands, as a reader of this edition derives it.
fn office_with(changes: Value) -> Result<Derived, Error> {
    let mut docs = example("buero-am-kanal");
    let variant = json!({"schema": "1.0", "id": o("0e0"), "building": o("002"), "changes": changes});
    docs.insert(format!("variants/{}.json", o("0e0")), variant);
    let knows = knowledge();
    derive(&o("002"), &docs, &State::Variant(o("0e0")), &Reader::new(Some(&knows), |_| Vec::new()))
}

fn why(result: Result<Derived, Error>) -> (&'static str, Why) {
    match result {
        Err(Error::Broken { why, .. }) => ("broken", why),
        Err(Error::Unknown { why, .. }) => ("unknown", why),
        other => panic!("derives or is closed: {other:?}"),
    }
}

#[test]
fn m1_an_id_is_never_set_by_pointer() {
    let set = |target: &str, field: &str, value: &str| json!([{"op": "set", "target": target, "field": field, "value": value}]);
    assert_eq!(why(office_with(set(&o("00e"), "/id", &o("0ff")))), ("broken", Why::SetsId(o("00e"))));
    assert_eq!(why(office_with(set(&o("005"), "/layers/0/id", &o("061")))), ("broken", Why::SetsId(o("005"))));
    let empty = Why::NoPlace { target: o("006"), field: "/".into() };
    assert_eq!(
        why(office_with(json!([{"op": "set", "target": o("006"), "field": "/", "value": 1}]))),
        ("broken", empty)
    );
}

#[test]
fn m2_one_change_never_brings_one_id_twice() {
    let layer = |id: &str| json!({"id": id, "material": {"name": "Holz", "lambda": 0.13}, "thickness": 0.1});
    let two = json!([{"op": "add", "into": o("002"), "list": "constructions",
        "item": {"id": o("0a0"), "layers": [layer(&o("0a1")), layer(&o("0a1"))]}}]);
    assert_eq!(why(office_with(two)), ("broken", Why::TwoItems(o("0a1"))));
    let own = json!([{"op": "add", "into": o("002"), "list": "constructions", "item": {"id": o("0a0"), "layers": [layer(&o("0a0"))]}}]);
    assert_eq!(why(office_with(own)), ("broken", Why::TwoItems(o("0a0"))));
    let list =
        json!([{"op": "set", "target": o("005"), "field": "layers", "value": [layer(&o("0a2")), layer(&o("0a2"))]}]);
    assert_eq!(why(office_with(list)), ("broken", Why::TwoItems(o("0a2"))));
}

#[test]
fn m3_a_document_of_the_wrong_shape_has_no_state() {
    let mut docs = example("buero-am-kanal");
    let path = format!("variants/{}.json", o("040"));
    let plain = Reader::plain();
    for (member, value) in [
        ("changes", json!({"op": "remove", "target": o("083")})),
        ("base", json!(40)),
        ("base", Value::Null),
        ("affects", json!("all")),
    ] {
        let mut variant = docs[&path].clone();
        variant[member] = value;
        docs.insert(path.clone(), variant);
        let result = derive(&o("002"), &docs, &State::Variant(o("040")), &plain);
        assert_eq!(why(result), ("broken", Why::Malformed(member)), "{member}");
        docs = example("buero-am-kanal");
    }
    docs.get_mut(&path).unwrap().as_object_mut().unwrap().remove("changes");
    assert_eq!(why(derive(&o("002"), &docs, &State::Variant(o("040")), &plain)), ("broken", Why::Malformed("changes")));
    // A roadmap's measure whose changes is an object, its steps an object.
    let mut haus = example("haus-am-hang");
    haus.get_mut(ROADMAP).unwrap()["steps"][2]["measures"][0]["changes"] = json!({"op": "remove", "target": h("00b")});
    assert_eq!(why(derive(&h("002"), &haus, &State::Step(h("022")), &plain)), ("broken", Why::Malformed("changes")));
    haus.get_mut(ROADMAP).unwrap()["steps"] = json!({});
    assert_eq!(why(derive(&h("002"), &haus, &State::Target(h("02c")), &plain)), ("broken", Why::Malformed("steps")));
}

#[test]
fn s1_a_change_leaving_what_the_reader_does_not_know_is_unknown() {
    let set = |target: &str, field: &str, value: Value| json!([{"op": "set", "target": target, "field": field, "value": value}]);
    for (changes, what) in [
        (set(&o("083"), "kind", json!("heatPumpp")), "\"heatPumpp\""),
        (set(&o("071"), "kind", json!("columnn")), "\"columnn\""),
        (set(&o("00a"), "constructoin", json!(o("005"))), "\"constructoin\""),
        (
            json!([{"op": "add", "into": o("003"), "list": "walls", "item": {"id": o("0a4"), "line": [[0, 0], [0, 6000]]}}]),
            "\"walls\"",
        ),
    ] {
        let (verdict, why) = why(office_with(changes));
        assert_eq!(verdict, "unknown");
        assert!(matches!(&why, Why::Unread(text) if text.contains(what)), "{why:?}");
    }
    // A private member says nothing to other readers, and the state stays known.
    assert!(office_with(set(&o("00a"), "muster:colour", json!("blue"))).is_ok());
    // What the building as it stands already holds that the edition does not name counts against no state.
    let mut docs = example("werkstatt-am-bach");
    let g = "019a5e01-0000-7000-8000-000000000";
    docs.get_mut(&format!("buildings/{g}002.json")).unwrap()["newer"] = json!(1);
    let variant = json!({"schema": "1.0", "id": format!("{g}0e0"), "building": format!("{g}002"), "changes": []});
    docs.insert(format!("variants/{g}0e0.json"), variant);
    let knows = knowledge();
    let reader = Reader::new(Some(&knows), |_| Vec::new());
    assert!(!knows.unknown(&docs[&format!("buildings/{g}002.json")]).is_empty());
    assert!(derive(&format!("{g}002"), &docs, &State::Variant(format!("{g}0e0")), &reader).is_ok());
}

#[test]
fn s2_a_building_of_another_major_version_has_no_state() {
    let mut docs = example("buero-am-kanal");
    docs.get_mut(&format!("buildings/{}.json", o("002"))).unwrap()["schema"] = json!("2.0");
    for state in [State::Current, State::Variant(o("040"))] {
        assert_eq!(why(derive(&o("002"), &docs, &state, &Reader::plain())), ("unknown", Why::Schema("2.0".into())));
    }
}

#[test]
fn s3_a_document_under_another_id_s_name_has_no_state() {
    let mut docs = example("buero-am-kanal");
    let building = format!("buildings/{}.json", o("002"));
    docs.get_mut(&building).unwrap()["id"] = json!(o("999"));
    assert_eq!(
        why(derive(&o("002"), &docs, &State::Current, &Reader::plain())),
        ("broken", Why::NotItsName { path: building })
    );
    let mut docs = example("buero-am-kanal");
    let variant = docs.remove(&format!("variants/{}.json", o("040"))).unwrap();
    let path = format!("variants/{}.json", o("0e0"));
    docs.insert(path.clone(), variant);
    assert_eq!(
        why(derive(&o("002"), &docs, &State::Variant(o("0e0")), &Reader::plain())),
        ("broken", Why::NotItsName { path })
    );
}

#[test]
fn s4_a_state_rests_on_exactly_what_its_derivation_read() {
    // A variant over an adopted variant over step 022: the building as it stands, resting on neither the roadmap nor
    // what lies under the adopted variant.
    let mut docs = example("haus-am-hang");
    let adopted = json!({"schema": "1.0", "id": h("0f1"), "building": h("002"), "base": h("022"), "status": "adopted", "changes": []});
    let over = json!({"schema": "1.0", "id": h("0f2"), "building": h("002"), "base": h("0f1"),
        "changes": [{"op": "set", "target": h("00b"), "field": "label", "value": "Süd"}]});
    docs.insert(format!("variants/{}.json", h("0f1")), adopted);
    docs.insert(format!("variants/{}.json", h("0f2")), over);
    let derived = derive(&h("002"), &docs, &State::Variant(h("0f2")), &Reader::plain()).unwrap();
    let expected = [
        format!("buildings/{}.json", h("002")),
        format!("variants/{}.json", h("0f2")),
        format!("variants/{}.json", h("0f1")),
    ];
    assert_eq!(derived.read, expected);
}

#[test]
fn l3_what_the_reader_cannot_tell_comes_before_what_breaks() {
    let changes =
        json!([{"op": "set", "target": o("0ff"), "field": "top", "value": 1}, {"op": "duplicate", "target": o("015")}]);
    assert_eq!(why(office_with(changes)), ("unknown", Why::Op(json!("duplicate"))));
    // A value the reader does not know beside a target that is gone.
    let changes = json!([{"op": "remove", "target": o("0ff")}, {"op": "set", "target": o("083"), "field": "kind", "value": "heatPumpp"}]);
    assert_eq!(why(office_with(changes)).0, "unknown");
}

#[test]
fn n1_the_reason_named_is_the_earliest_change_s_then_the_smallest_id() {
    // Two references left without their item by one change: the smaller item's is named, whatever the order the
    // building holds them in.
    let (_, why) = why(office_with(json!([{"op": "remove", "target": o("004")}])));
    assert_eq!(why, Why::Dangling { item: Some(o("082")), field: "location".into(), target: o("004") });
}
