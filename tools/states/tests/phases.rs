// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Which items count (`vectors/phases.json`), and a change that says what a field `was`.

use bzf_states::{Error, LeftOut, Reader, State, When, Why, counted, derive};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn vectors() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vectors/phases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The ids of the walls and openings of a building.
fn held(building: &Value) -> BTreeSet<String> {
    let storey = &building["parts"][0]["storeys"][0];
    let items = ["walls", "openings"].into_iter().flat_map(|key| storey[key].as_array().into_iter().flatten());
    items.map(|item| item["id"].as_str().unwrap().to_string()).collect()
}

fn ids(list: &Value) -> BTreeSet<String> {
    list.as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_items_of_the_vectors_count_as_they_say() {
    let vectors = vectors();
    let cases = vectors["cases"].as_array().unwrap();
    for case in cases {
        let (about, building) = (&case["about"], &case["building"]);
        let standing = counted(building, When::Standing);
        assert_eq!(held(&standing.building), ids(&case["standing"]), "{about}: as it stands");
        assert_eq!(standing.unstated.into_iter().collect::<BTreeSet<_>>(), ids(&case["unstated"]), "{about}: unstated");
        let after = counted(building, When::After);
        assert_eq!(held(&after.building), ids(&case["after"]), "{about}: after the work");
        // Every item is in the building or among those left out.
        for counted in [standing.left_out, after.left_out] {
            assert!(counted.keys().all(|id| held(building).contains(id)), "{about}");
        }
    }
    assert_eq!(cases.len(), 9);
}

#[test]
fn an_item_left_out_says_why() {
    let vectors = vectors();
    let with_openings = &vectors["cases"][7]["building"];
    let after = counted(with_openings, When::After).left_out;
    let id = |n: &str| format!("019a5e09-0000-7000-8000-0000000000{n}");
    assert_eq!(after[&id("11")], LeftOut::BeingRemoved);
    assert_eq!(after[&id("21")], LeftOut::With(id("11")));
    assert_eq!(counted(with_openings, When::Standing).left_out[&id("12")], LeftOut::BeingBuilt);
}

/// A change that says what the field `was` applies to that value only, compared as canonical JSON compares it.
#[test]
fn a_change_applies_to_the_value_it_saw() {
    const B: &str = "019a5e09-0000-7000-8000-000000000002";
    const C: &str = "019a5e09-0000-7000-8000-000000000005";
    const V: &str = "019a5e09-0000-7000-8000-000000000040";
    let building = json!({"schema": "1.4", "id": B, "constructions": [{"id": C, "name": "Dach",
        "layers": [{"material": {"name": "Dämmung"}, "thickness": 1}]}]});
    let state = |field: &str, was: Option<Value>| {
        let mut change = json!({"op": "set", "target": C, "field": field, "value": 2});
        if let Some(was) = was {
            change["was"] = was;
        }
        let variant = json!({"schema": "1.0", "id": V, "building": B, "changes": [change]});
        let documents = BTreeMap::from([
            (format!("buildings/{B}.json"), building.clone()),
            (format!("variants/{V}.json"), variant),
        ]);
        derive(B, &documents, &State::Variant(V.into()), &Reader::plain())
    };
    let layer = "/layers/0/thickness";
    for was in [None, Some(json!(1)), Some(json!(1.0))] {
        assert!(state(layer, was.clone()).is_ok(), "{was:?}");
    }
    assert!(state("uValue", Some(Value::Null)).is_ok(), "null says there was none");
    for (field, was) in [(layer, json!(0.9)), (layer, Value::Null), ("uValue", json!(0.2))] {
        let Err(Error::Broken { why, .. }) = state(field, Some(was.clone())) else { panic!("{field} {was} applied") };
        assert!(matches!(why, Why::Changed { .. }), "{field} {was}");
    }
}
