// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The rules edition 0.6 added to `bzf check`: shapes and references a schema cannot judge, and what a reader is told.

use bzf::shape::{contradictions, not_one_building, notes};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const B: &str = "019a5e00-0000-7000-8000-000000000002";

fn documents() -> BTreeMap<String, Value> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/haus-am-hang");
    bzf::project::documents(&bzf::project::read_folder(&folder).unwrap())
}

/// The house with `change` made to its building.
fn house(change: impl Fn(&mut Value)) -> BTreeMap<String, Value> {
    let mut documents = documents();
    change(documents.get_mut(&format!("buildings/{B}.json")).unwrap());
    documents
}

fn told(found: &[String], what: &str) -> bool {
    found.iter().any(|line| line.contains(what))
}

#[test]
fn the_example_says_nothing_against_itself() {
    assert!(contradictions(&documents()).is_empty(), "{:?}", contradictions(&documents()));
    assert!(notes(&documents()).is_empty(), "{:?}", notes(&documents()));
}

#[test]
fn a_roof_plate_is_as_thick_as_its_layers() {
    let thick = |mm: i64| contradictions(&house(|b| b["parts"][0]["roofs"][0]["plate"]["thickness"] = json!(mm)));
    assert!(told(&thick(200), "is 200 mm thick and its construction's layers are 160.0 mm"));
    // None stated: the plate is a surface, and a reader takes the construction's.
    assert!(thick(0).is_empty() && thick(160).is_empty());
}

#[test]
fn a_part_has_surfaces_or_a_geometry() {
    let surface = json!({"id": "019a5e00-0000-7000-8000-0000000000e1", "kind": "wall", "area": 10});
    let both = contradictions(&house(|b| b["parts"][0]["surfaces"] = json!([surface])));
    assert!(told(&both, "has stated surfaces beside its geometry"), "{both:?}");
    // Beside a storey of stated spaces they may stand, and an empty list says nothing.
    let stated = house(|b| {
        b["parts"] = json!([{"id": "019a5e00-0000-7000-8000-000000000003", "surfaces": [surface],
            "storeys": [{"id": "019a5e00-0000-7000-8000-000000000004", "level": 0,
                "spaces": [{"id": "019a5e00-0000-7000-8000-0000000000e2", "area": 20}]}]}])
    });
    assert!(contradictions(&stated).is_empty(), "{:?}", contradictions(&stated));
    assert!(contradictions(&house(|b| b["parts"][0]["surfaces"] = json!([]))).is_empty());
}

#[test]
fn an_outline_fills_its_opening() {
    let outline = |ring: Value| {
        contradictions(&house(|b| {
            let opening = &mut b["parts"][0]["storeys"][0]["openings"][0];
            opening["width"] = json!(1000);
            opening["height"] = json!(800);
            opening["outline"] = ring.clone();
        }))
    };
    assert!(outline(json!([[0, 0], [1000, 0], [500, 800]])).is_empty());
    assert!(told(&outline(json!([[0, 0], [500, 800], [1000, 0]])), "runs clockwise"));
    assert!(told(&outline(json!([[0, 0], [900, 0], [500, 800]])), "does not touch the four sides"));
    assert!(told(&outline(json!([[0, 0], [1000, 800], [1000, 0], [0, 800]])), "is no simple ring"));
}

#[test]
fn a_hole_lies_in_its_space() {
    let hole = |ring: Value| {
        contradictions(&house(|b| {
            let storeys = b["parts"][0]["storeys"].as_array_mut().unwrap();
            let space = storeys.iter_mut().find_map(|s| s["spaces"].as_array_mut()?.first_mut()).unwrap();
            space["holes"] = json!([ring]);
        }))
    };
    assert!(hole(json!([[1000, 1000], [2000, 1000], [2000, 2000]])).is_empty());
    assert!(told(&hole(json!([[9000, 1000], [12000, 1000], [12000, 2000]])), "do not lie inside its outline"));
    assert!(told(&hole(json!([[1000, 1000], [2000, 2000], [2000, 1000], [1000, 2000]])), "is no simple ring"));
    // Coordinates no building has: an error, and no arithmetic that overflows.
    let far = i64::MAX;
    assert!(told(&hole(json!([[-far, -far], [far, -far], [far, far]])), "is no simple ring"));
    assert!(told(&hole(json!([[i64::MIN, 0], [far, 0], [0, far]])), "is no simple ring"));
}

#[test]
fn a_reference_names_an_item_of_its_kind() {
    let found = contradictions(&house(|b| {
        let storey = b["parts"][0]["storeys"][0]["id"].clone();
        b["parts"][0]["storeys"][0]["walls"][0]["construction"] = storey;
    }));
    assert!(told(&found, "in `construction`, which is one of the storeys, not of the constructions"), "{found:?}");
    let host = contradictions(&house(|b| {
        let storey = b["parts"][0]["storeys"][0]["id"].clone();
        b["parts"][0]["storeys"][0]["openings"][0]["host"] = storey;
    }));
    assert!(told(&host, "in `host`, which is one of the storeys"), "{host:?}");
}

#[test]
fn a_result_is_of_one_building_and_has_each_state_once() {
    let inputs = |ids: &[&str]| -> Value {
        ids.iter().map(|id| (format!("buildings/{id}.json"), json!("0"))).collect::<serde_json::Map<_, _>>().into()
    };
    let result = |building: Value, inputs: Value, states: &[&str]| {
        let figures: Vec<Value> = states.iter().map(|s| json!({"state": s})).collect();
        let mut result = json!({"inputs": inputs, "figures": figures});
        if building.is_string() {
            result["building"] = building;
        }
        not_one_building(&result)
    };
    assert!(result(Value::Null, inputs(&["a"]), &["current"]).is_empty());
    assert!(result(json!("b"), inputs(&["a", "b"]), &["current", "target"]).is_empty());
    assert!(told(&result(Value::Null, inputs(&["a", "b"]), &["current"]), "names none"));
    assert!(told(&result(json!("c"), inputs(&["a", "b"]), &["current"]), "not among its inputs"));
    assert_eq!(result(json!("a"), inputs(&["a"]), &["current", "target", "current", "current"]).len(), 1);
}

#[test]
fn a_reader_is_told_what_is_not_stated_and_not_known() {
    let without = |schema: &str| {
        notes(&house(|b| {
            b["schema"] = json!(schema);
            b["systems"][0].as_object_mut().unwrap().remove("phase");
        }))
    };
    assert!(told(&without("1.4"), "1 items state no `phase`: they are read as standing"));
    assert!(told(&without("1.2"), "in a document of schema 1.2 means `new`"));
    // One item without a phase in a building in planning takes everything new out of it.
    let planned = |phase: Option<&str>| {
        let item = |n: u32, phase: Option<&str>| {
            let mut item = json!({"id": format!("019a5e00-0000-7000-8000-{n:012x}"), "kind": "boiler"});
            if let Some(phase) = phase {
                item["phase"] = json!(phase);
            }
            item
        };
        notes(&house(|b| *b = json!({"schema": "1.4", "id": B, "systems": [item(1, Some("new")), item(2, phase)]})))
    };
    assert!(told(&planned(None), "make this building stand"));
    assert!(!told(&planned(Some("new")), "make this building stand"));
    assert!(!told(&planned(Some("existing")), "make this building stand"));
    let named = |name: &str| notes(&house(|b| b["systems"][0][name] = json!(1)));
    assert!(told(&named("soundPower"), "holds the member \"soundPower\""));
    assert!(named("muster:soundPower").is_empty());
    // A country's prefix and the format's own are no vendor's.
    assert!(told(&named("de:soundPower"), "holds the member") && told(&named("bzf:soundPower"), "holds the member"));
    let upper = notes(&house(|b| b["systems"][0]["id"] = json!("019A5E00-0000-7000-8000-0000000000FF")));
    assert!(told(&upper, "1 ids have upper-case letters"), "{upper:?}");

    // A change by place in a list, without what was there.
    let change = |change: Value| {
        let mut documents = documents();
        documents.insert("variants/x.json".into(), json!({"changes": [change]}));
        notes(&documents)
    };
    let by_place = json!({"op": "set", "target": B, "field": "/layers/0/thickness", "value": 1});
    assert!(told(&change(by_place.clone()), "does not say what `was` there"));
    let mut with_was = by_place;
    with_was["was"] = json!(2);
    assert!(change(with_was).is_empty());
    assert!(change(json!({"op": "set", "target": B, "field": "/airtightness/n50", "value": 1})).is_empty());
}
