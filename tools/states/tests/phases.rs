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

/// The ids of the items of a building that have a phase.
fn held(building: &Value) -> BTreeSet<String> {
    let list = |holder: &Value, key: &str| holder[key].as_array().cloned().unwrap_or_default();
    let mut items = Vec::new();
    for part in list(building, "parts") {
        for key in ["roofs", "dormers", "components"] {
            items.extend(list(&part, key));
        }
        items.extend(list(&part, "dormers").iter().flat_map(|dormer| list(dormer, "openings")));
        for storey in list(&part, "storeys") {
            for key in ["walls", "openings", "components"] {
                items.extend(list(&storey, key));
            }
        }
    }
    items.iter().map(|item| item["id"].as_str().unwrap().to_string()).collect()
}

/// The ids of the storeys and parts of a building.
fn levels(building: &Value) -> BTreeSet<String> {
    let parts = building["parts"].as_array().unwrap();
    let storeys = parts.iter().flat_map(|part| part["storeys"].as_array().into_iter().flatten());
    parts.iter().chain(storeys).map(|level| level["id"].as_str().unwrap().to_string()).collect()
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
        assert_eq!(
            standing.unstated.iter().cloned().collect::<BTreeSet<_>>(),
            ids(&case["unstated"]),
            "{about}: unstated"
        );
        let after = counted(building, When::After);
        assert_eq!(held(&after.building), ids(&case["after"]), "{about}: after the work");
        for (state, counted) in [("standing", &standing), ("after", &after)] {
            let emptied: BTreeSet<String> = counted.emptied.iter().cloned().collect();
            let expected = case.get("emptied").map(|emptied| ids(&emptied[state])).unwrap_or_default();
            assert_eq!(emptied, expected, "{about}: {state}");
            // One that is not there is in the building only where a component in it counts.
            let all = levels(building);
            let there = levels(&counted.building);
            let holds = |id: &&String| there.contains(*id);
            assert!(all.difference(&expected).all(|id| there.contains(id)), "{about}: {state}");
            let kept = expected.iter().filter(holds).count();
            assert_eq!(kept, usize::from(about.as_str().unwrap().starts_with("A column") && state == "standing"));
        }
        // Every item is in the building or among those left out.
        for counted in [standing.left_out, after.left_out] {
            assert!(counted.keys().all(|id| held(building).contains(id)), "{about}");
        }
    }
    assert_eq!(cases.len(), 13);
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

/// A storey the document gives empty is a statement of its own and stays; a building of which nothing would stay keeps
/// its storeys and parts.
#[test]
fn a_storey_goes_only_where_its_items_went() {
    let id = |n: u32| format!("019a5e09-0000-7000-8000-{n:012x}");
    let wall = |n: u32, phase: &str| json!({"id": id(n), "line": [[0, 0], [4000, 0]], "phase": phase});
    let building = |phase: &str| {
        json!({"schema": "1.4", "id": id(2), "parts": [{"id": id(3), "storeys": [
            {"id": id(4), "level": 0, "walls": [wall(0x10, phase)]}, {"id": id(5), "level": 2750}]}]})
    };
    assert!(counted(&building("existing"), When::Standing).emptied.is_empty());
    let mut all_goes = building("demolished");
    all_goes["parts"][0]["storeys"].as_array_mut().unwrap().pop();
    let after = counted(&all_goes, When::After);
    assert!(after.emptied.is_empty());
    assert_eq!(levels(&after.building), levels(&all_goes));
}

#[test]
fn a_dormer_left_out_takes_its_openings_along() {
    let id = |n: u32| format!("019a5e09-0000-7000-8000-{n:012x}");
    let dormer = json!({"id": id(0x30), "phase": "demolished", "openings": [{"id": id(0x31)}, {"id": id(0x32), "phase": "existing"}]});
    let building = json!({"schema": "1.4", "id": id(2), "parts": [{"id": id(3), "dormers": [dormer]}]});
    let after = counted(&building, When::After);
    assert_eq!(after.building["parts"][0]["dormers"], json!([]));
    assert_eq!(after.left_out[&id(0x30)], LeftOut::BeingRemoved);
    assert_eq!(after.left_out[&id(0x31)], LeftOut::With(id(0x30)));
    assert_eq!(after.left_out[&id(0x32)], LeftOut::With(id(0x30)));
    assert!(after.unstated.is_empty());
}

/// A long chain, each component of the next, the innermost first, is walked once and not once per link.
#[test]
fn a_long_chain_is_left_out_whole() {
    let id = |n: usize| format!("019a5e09-0000-7000-8000-{n:012x}");
    const LINKS: usize = 20_000;
    let link = |n: usize| match n {
        n if n + 1 == LINKS => json!({"id": id(n), "kind": "column", "phase": "demolished"}),
        n => json!({"id": id(n), "kind": "column", "phase": "existing", "of": id(n + 1)}),
    };
    let components: Vec<Value> = (0..LINKS).map(link).collect();
    let building =
        json!({"schema": "1.4", "id": id(LINKS), "parts": [{"id": id(LINKS + 1), "components": components}]});
    let started = std::time::Instant::now();
    assert_eq!(counted(&building, When::After).left_out.len(), LINKS);
    assert!(started.elapsed().as_secs() < 10, "{:?}", started.elapsed());
}

/// A private member a change writes makes no state unknown; a member without a vendor's name does.
#[test]
fn a_private_member_makes_no_state_unknown() {
    let line = |name: &str| format!("019a at `/` holds the member \"{name}\", which this reader does not know");
    assert!(bzf_states::private_member(&line("muster:soundPower")));
    for name in ["soundPower", "de:soundPower", "bzf:soundPower", ":soundPower"] {
        assert!(!bzf_states::private_member(&line(name)), "{name}");
    }
    assert!(!bzf_states::private_member("019a at `/kind` is \"muster:pump\", a value this reader does not know"));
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
