// SPDX-License-Identifier: Apache-2.0 OR MIT
//! A building's states on the format's examples: one test per row of the state table, each failing without its row;
//! what each change does; and no result depending on the order of documents or ids.

use bzf_states::{Closed, Derived, Error as StateError, Place, Reader, State, Why, derive};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const O: &str = "019a5e03-0000-7000-8000-000000000";
const H: &str = "019a5e00-0000-7000-8000-000000000";

/// An id of the office (`O`) or of Haus am Hang (`H`) by its last three digits.
type Id = String;

fn o(end: &str) -> Id {
    format!("{O}{end}")
}
fn h(end: &str) -> Id {
    format!("{H}{end}")
}

fn example(name: &str) -> BTreeMap<String, Value> {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(name).join("Daten");
    let mut documents = BTreeMap::new();
    let mut folders = vec![data.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "json") {
                let name = path.strip_prefix(&data).unwrap().to_str().unwrap().replace('\\', "/");
                documents.insert(name, serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap());
            }
        }
    }
    documents
}

/// The office with its two variants: 040 (a timber-concrete deck) and 042 over it (wood-fibre walls).
fn office() -> BTreeMap<String, Value> {
    example("buero-am-kanal")
}

/// Haus am Hang with its roadmap: 020 done, 021 (top ceiling and balancing, and here a change of the energieberatung's
/// own documents, which the example does without since 0.6), 022 (walls), 023 (heat pump and PV), planned.
fn haus() -> BTreeMap<String, Value> {
    let app = json!({"op": "app", "app": "energieberatung", "change": {"change": "setPlant"}});
    changed(example("haus-am-hang"), ROADMAP, |r| {
        r["steps"][1]["measures"][1]["changes"].as_array_mut().unwrap().push(app.clone())
    })
}

fn variant_path(id: &Id) -> String {
    format!("variants/{id}.json")
}

const ROADMAP: &str = "roadmaps/019a5e00-0000-7000-8000-00000000002c.json";

/// A variant of the office over `base`, with `changes`.
fn office_variant(id: &Id, base: Option<&Id>, changes: Value) -> (String, Value) {
    let mut v = json!({"schema": "1.0", "id": id, "label": "Probe", "building": o("002"), "changes": changes});
    if let Some(base) = base {
        v["base"] = json!(base);
    }
    (variant_path(id), v)
}

/// A variant of Haus am Hang over `base`, with `changes`.
fn haus_variant(id: &Id, base: &Id, changes: Value) -> (String, Value) {
    let v =
        json!({"schema": "1.0", "id": id, "label": "Probe", "building": h("002"), "base": base, "changes": changes});
    (variant_path(id), v)
}

fn of_office(documents: &BTreeMap<String, Value>, state: State) -> Result<Derived, StateError> {
    derive(&o("002"), documents, &state, &Reader::plain())
}

fn of_haus(documents: &BTreeMap<String, Value>, state: State) -> Result<Derived, StateError> {
    derive(&h("002"), documents, &state, &Reader::plain())
}

fn with(mut documents: BTreeMap<String, Value>, (path, doc): (String, Value)) -> BTreeMap<String, Value> {
    documents.insert(path, doc);
    documents
}

fn changed(mut documents: BTreeMap<String, Value>, path: &str, f: impl FnOnce(&mut Value)) -> BTreeMap<String, Value> {
    f(documents.get_mut(path).unwrap());
    documents
}

/// The item of id `id` in the derived building, as written.
fn item(derived: &Derived, id: &Id) -> Value {
    fn find(v: &Value, id: &str) -> Option<Value> {
        match v {
            Value::Object(map) if map.get("id").and_then(Value::as_str) == Some(id) => Some(v.clone()),
            Value::Object(map) => map.values().find_map(|x| find(x, id)),
            Value::Array(list) => list.iter().find_map(|x| find(x, id)),
            _ => None,
        }
    }
    find(&derived.building, id).unwrap_or(Value::Null)
}

fn broken(result: Result<Derived, StateError>) -> (Option<Place>, Why) {
    match result {
        Err(StateError::Broken { at, why }) => (at.map(|at| *at), why),
        other => panic!("not broken: {other:?}"),
    }
}

fn unknown(result: Result<Derived, StateError>) -> (Option<Place>, Why) {
    match result {
        Err(StateError::Unknown { at, why }) => (at.map(|at| *at), why),
        other => panic!("not unknown: {other:?}"),
    }
}

fn change_at(document: &str, change: usize) -> Option<Place> {
    Some(Place { document: document.to_string(), step: None, measure: None, change: Some(change) })
}

// The rows of the state table, as the state asked for.

#[test]
fn row_current_is_the_building_as_it_stands() {
    let docs = office();
    let derived = of_office(&docs, State::Current).unwrap();
    assert_eq!(derived.building, docs[&format!("buildings/{O}002.json")]);
    assert!(derived.app.is_empty());
    assert_eq!(derived.read, [format!("buildings/{O}002.json")]);
    assert!(derived.chain.is_empty());
}

#[test]
fn row_an_open_variant_asked_is_its_base_then_its_changes() {
    let derived = of_office(&office(), State::Variant(o("040"))).unwrap();
    assert_eq!(item(&derived, &o("015"))["construction"], json!(o("041")));
    assert_eq!(item(&derived, &o("041"))["name"], "HBV-Decke 12 + 14");
}

#[test]
fn row_an_adopted_variant_asked_has_no_state_of_its_own() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!("adopted"));
    assert_eq!(
        of_office(&docs, State::Variant(o("040"))),
        Err(StateError::Closed { state: o("040"), status: Closed::Adopted })
    );
}

#[test]
fn row_a_dropped_variant_asked_has_no_state() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!("dropped"));
    assert_eq!(
        of_office(&docs, State::Variant(o("040"))),
        Err(StateError::Closed { state: o("040"), status: Closed::Dropped })
    );
}

#[test]
fn row_a_variant_of_an_unknown_status_asked_is_unknown() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!("parked"));
    assert_eq!(
        unknown(of_office(&docs, State::Variant(o("040")))).1,
        Why::Status { of: o("040"), status: json!("parked") }
    );
}

#[test]
fn row_a_planned_step_asked_is_the_planned_steps_up_to_it() {
    let derived = of_haus(&haus(), State::Step(h("021"))).unwrap();
    assert_eq!(item(&derived, &h("013"))["construction"], json!(h("009")));
    // Step 022's walls are not in it.
    assert_ne!(item(&derived, &h("00b"))["construction"], json!(h("007")));
    assert_eq!(derived.app.len(), 1);
    assert_eq!(derived.app[0].app, "energieberatung");
}

#[test]
fn row_a_done_step_asked_has_no_state_of_its_own() {
    assert_eq!(
        of_haus(&haus(), State::Step(h("020"))),
        Err(StateError::Closed { state: h("020"), status: Closed::Done })
    );
}

#[test]
fn row_a_declined_step_asked_has_no_state() {
    let docs = changed(haus(), ROADMAP, |r| r["steps"][1]["status"] = json!("declined"));
    assert_eq!(
        of_haus(&docs, State::Step(h("021"))),
        Err(StateError::Closed { state: h("021"), status: Closed::Declined })
    );
}

#[test]
fn row_a_step_of_an_unknown_status_asked_is_unknown() {
    let docs = changed(haus(), ROADMAP, |r| r["steps"][2]["status"] = json!("onHold"));
    assert_eq!(unknown(of_haus(&docs, State::Step(h("022")))).1, Why::Status { of: h("022"), status: json!("onHold") });
}

#[test]
fn row_a_roadmap_s_target_is_every_planned_step() {
    let docs = haus();
    let target = of_haus(&docs, State::Target(h("02c"))).unwrap();
    let step = of_haus(&docs, State::Step(h("023"))).unwrap();
    assert_eq!(
        (&target.building, &target.chain, &target.read, &target.app),
        (&step.building, &step.chain, &step.read, &step.app)
    );
    assert_eq!(target.state.name(), "target");
    assert_eq!(item(&target, &h("02a"))["kind"], "heatPump");
    // Only done steps: the building as it stands.
    let done = changed(docs.clone(), ROADMAP, |r| r["steps"].as_array_mut().unwrap().truncate(1));
    assert_eq!(
        of_haus(&done, State::Target(h("02c"))).unwrap().building,
        of_haus(&docs, State::Current).unwrap().building
    );
}

#[test]
fn row_nothing_of_that_id_asked_is_broken() {
    assert_eq!(broken(of_office(&office(), State::Variant(o("0ff")))), (None, Why::NoSuchState(o("0ff"))));
    // A step asked as a variant, a roadmap that is not there.
    assert_eq!(broken(of_haus(&haus(), State::Variant(h("021")))).1, Why::NoSuchState(h("021")));
    assert_eq!(broken(of_haus(&haus(), State::Target(h("0ff")))).1, Why::NoSuchState(h("0ff")));
}

#[test]
fn row_an_id_of_two_things_asked_is_broken() {
    // A variant and a step of one id.
    let docs = with(haus(), haus_variant(&h("021"), &h("020"), json!([])));
    assert_eq!(broken(of_haus(&docs, State::Step(h("021")))).1, Why::Ambiguous(h("021")));
    // Steps of two roadmaps: whichever path sorts first, broken.
    let roadmap = haus()[ROADMAP].clone();
    for path in ["roadmaps/000.json", "roadmaps/zzz.json"] {
        let docs = with(haus(), (path.to_string(), roadmap.clone()));
        assert_eq!(broken(of_haus(&docs, State::Step(h("022")))).1, Why::Ambiguous(h("022")));
    }
}

#[test]
fn row_a_variant_or_roadmap_of_another_building_asked_is_broken() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["building"] = json!(o("0ff")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))).1, Why::OtherBuilding(o("040")));
    let docs = changed(haus(), ROADMAP, |r| r["building"] = json!(h("0ff")));
    assert_eq!(broken(of_haus(&docs, State::Step(h("021")))).1, Why::OtherBuilding(h("021")));
    assert_eq!(broken(of_haus(&docs, State::Target(h("02c")))).1, Why::OtherBuilding(h("02c")));
}

#[test]
fn row_a_document_of_another_major_version_asked_is_unknown() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["schema"] = json!("2.0"));
    assert_eq!(unknown(of_office(&docs, State::Variant(o("040")))).1, Why::Schema("2.0".into()));
    let docs = changed(haus(), ROADMAP, |r| r["schema"] = json!("2.1"));
    assert_eq!(unknown(of_haus(&docs, State::Target(h("02c")))).1, Why::Schema("2.1".into()));
}

// The rows as a variant's base.

#[test]
fn row_an_open_base_is_applied_first() {
    let derived = of_office(&office(), State::Variant(o("042"))).unwrap();
    assert_eq!(item(&derived, &o("015"))["construction"], json!(o("041")));
    assert_eq!(item(&derived, &o("00a"))["construction"], json!(o("043")));
}

#[test]
fn row_an_adopted_base_is_the_building_as_it_stands() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!("adopted"));
    let derived = of_office(&docs, State::Variant(o("042"))).unwrap();
    // 040's changes are not applied again: the building as it stands does not hold them here.
    assert_eq!(item(&derived, &o("015"))["construction"], json!(o("006")));
    assert_eq!(item(&derived, &o("00a"))["construction"], json!(o("043")));
    // The state rests on the adopted base's document, read to know it is adopted; the chain applied is 042 alone.
    assert_eq!(derived.read, [format!("buildings/{O}002.json"), variant_path(&o("042")), variant_path(&o("040"))]);
    assert_eq!(derived.chain.len(), 1);
}

#[test]
fn row_a_dropped_base_is_broken() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!("dropped"));
    assert_eq!(broken(of_office(&docs, State::Variant(o("042")))), (None, Why::BaseDropped(o("040"))));
}

#[test]
fn row_a_base_of_an_unknown_status_is_unknown() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["status"] = json!(7));
    assert_eq!(unknown(of_office(&docs, State::Variant(o("042")))).1, Why::Status { of: o("040"), status: json!(7) });
}

#[test]
fn row_a_planned_base_step_is_applied_first() {
    let docs = with(
        haus(),
        haus_variant(
            &h("0a0"),
            &h("021"),
            json!([{"op": "set", "target": h("009"), "field": "name", "value": "Decke 30"}]),
        ),
    );
    let derived = of_haus(&docs, State::Variant(h("0a0"))).unwrap();
    assert_eq!(item(&derived, &h("009"))["name"], "Decke 30");
    assert_eq!(item(&derived, &h("013"))["construction"], json!(h("009")));
    assert_eq!(derived.app[0].at.step, Some(h("021")));
    assert_eq!(derived.read, [format!("buildings/{H}002.json"), variant_path(&h("0a0")), ROADMAP.to_string()]);
}

#[test]
fn row_a_done_base_step_is_the_building_as_it_stands() {
    let docs = with(haus(), haus_variant(&h("0a0"), &h("020"), json!([])));
    let derived = of_haus(&docs, State::Variant(h("0a0"))).unwrap();
    assert_eq!(derived.building, of_haus(&docs, State::Current).unwrap().building);
    assert!(derived.app.is_empty());
    // Done after a planned one: the planned step before it is not applied either.
    let docs = changed(with(haus(), haus_variant(&h("0a0"), &h("022"), json!([]))), ROADMAP, |r| {
        r["steps"][2]["status"] = json!("done")
    });
    let derived = of_haus(&docs, State::Variant(h("0a0"))).unwrap();
    assert_eq!(derived.building, of_haus(&docs, State::Current).unwrap().building);
    assert!(derived.app.is_empty());
}

#[test]
fn row_a_declined_base_step_is_broken() {
    let docs = with(haus(), haus_variant(&h("0a0"), &h("021"), json!([])));
    let docs = changed(docs, ROADMAP, |r| r["steps"][1]["status"] = json!("declined"));
    assert_eq!(broken(of_haus(&docs, State::Variant(h("0a0")))), (None, Why::BaseDeclined(h("021"))));
}

#[test]
fn row_a_base_step_of_an_unknown_status_is_unknown() {
    let docs = with(haus(), haus_variant(&h("0a0"), &h("021"), json!([])));
    let docs = changed(docs, ROADMAP, |r| r["steps"][1]["status"] = json!("onHold"));
    assert_eq!(
        unknown(of_haus(&docs, State::Variant(h("0a0")))).1,
        Why::Status { of: h("021"), status: json!("onHold") }
    );
}

#[test]
fn row_a_missing_base_is_broken() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["base"] = json!(o("0ff")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))), (None, Why::BaseMissing(o("0ff"))));
}

#[test]
fn row_a_base_of_two_things_is_broken() {
    let docs = with(haus(), haus_variant(&h("0a0"), &h("021"), json!([])));
    let docs = with(docs, ("roadmaps/zzz.json".into(), haus()[ROADMAP].clone()));
    assert_eq!(broken(of_haus(&docs, State::Variant(h("0a0")))).1, Why::Ambiguous(h("021")));
}

#[test]
fn row_a_base_of_another_building_is_broken() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["building"] = json!(o("0ff")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("042")))).1, Why::OtherBuilding(o("040")));
}

#[test]
fn row_a_base_leading_back_is_broken() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["base"] = json!(o("042")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("042")))).1, Why::Cycle(o("042")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))).1, Why::Cycle(o("040")));
    // Its own base.
    let docs = changed(office(), &variant_path(&o("040")), |v| v["base"] = json!(o("040")));
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))).1, Why::Cycle(o("040")));
}

#[test]
fn row_a_base_of_another_major_version_is_unknown() {
    let docs = changed(office(), &variant_path(&o("040")), |v| v["schema"] = json!("2.0"));
    assert_eq!(unknown(of_office(&docs, State::Variant(o("042")))).1, Why::Schema("2.0".into()));
}

// The rows as an earlier step of the roadmap.

#[test]
fn row_an_earlier_planned_step_is_applied() {
    let derived = of_haus(&haus(), State::Step(h("022"))).unwrap();
    assert_eq!(item(&derived, &h("013"))["construction"], json!(h("009")));
    assert_eq!(item(&derived, &h("00b"))["construction"], json!(h("007")));
}

#[test]
fn row_an_earlier_done_step_is_not_applied() {
    // A done step's changes are in the building: applied again, its add would find its item held.
    let docs = changed(haus(), ROADMAP, |r| {
        r["steps"][0]["measures"][0]["changes"] =
            json!([{"op": "add", "into": h("002"), "list": "constructions", "item": {"id": h("013"), "name": "x"}}]);
    });
    assert!(of_haus(&docs, State::Step(h("021"))).is_ok());
}

#[test]
fn row_an_earlier_declined_step_is_not_applied() {
    let docs = changed(haus(), ROADMAP, |r| r["steps"][1]["status"] = json!("declined"));
    let derived = of_haus(&docs, State::Step(h("022"))).unwrap();
    assert_ne!(item(&derived, &h("013"))["construction"], json!(h("009")));
    assert_eq!(item(&derived, &h("009")), Value::Null);
    assert!(derived.app.is_empty());
}

#[test]
fn row_an_earlier_step_of_an_unknown_status_leaves_every_later_state_unknown() {
    let docs = changed(haus(), ROADMAP, |r| r["steps"][1]["status"] = json!("onHold"));
    for state in [State::Step(h("022")), State::Step(h("023")), State::Target(h("02c"))] {
        let (at, why) = unknown(of_haus(&docs, state));
        assert_eq!(why, Why::Status { of: h("021"), status: json!("onHold") });
        assert_eq!(at.unwrap().step, Some(h("021")));
    }
}

// What each change does.

#[test]
fn a_chain_of_three_applies_each_in_order() {
    let docs = with(
        office(),
        office_variant(
            &o("044"),
            Some(&o("042")),
            json!([{"op": "set", "target": o("015"), "field": "construction", "value": o("006")}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("044"))).unwrap();
    // 040 set the slab to 041, 044 sets it back; 042's walls stay.
    assert_eq!(item(&derived, &o("015"))["construction"], json!(o("006")));
    assert_eq!(item(&derived, &o("00d"))["construction"], json!(o("043")));
    assert_eq!(item(&derived, &o("041"))["name"], "HBV-Decke 12 + 14");
    let paths: Vec<&String> = derived.read.iter().collect();
    assert_eq!(
        paths,
        [
            &format!("buildings/{O}002.json"),
            &variant_path(&o("044")),
            &variant_path(&o("042")),
            &variant_path(&o("040"))
        ]
    );
}

#[test]
fn a_set_on_an_item_removed_before_is_broken_at_that_change() {
    let path = variant_path(&o("045"));
    let docs = with(
        office(),
        office_variant(
            &o("045"),
            None,
            json!([
        {"op": "remove", "target": o("083")}, {"op": "set", "target": o("083"), "field": "output", "value": 30}]),
        ),
    );
    assert_eq!(broken(of_office(&docs, State::Variant(o("045")))), (change_at(&path, 1), Why::TargetMissing(o("083"))));
}

#[test]
fn an_item_added_then_removed_is_not_there() {
    let docs = with(
        office(),
        office_variant(
            &o("046"),
            None,
            json!([
        {"op": "add", "into": o("002"), "list": "constructions", "item": {"id": o("0a0"), "name": "Probe", "layers": [
            {"id": o("0a1"), "material": {"name": "Holz", "lambda": 0.13}, "thickness": 0.1}]}},
        {"op": "remove", "target": o("0a0")}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("046"))).unwrap();
    assert_eq!(derived.building, of_office(&docs, State::Current).unwrap().building);
}

#[test]
fn a_set_inside_a_list_by_id_or_by_pointer() {
    let docs = with(
        office(),
        office_variant(
            &o("047"),
            None,
            json!([
        {"op": "set", "target": o("061"), "field": "thickness", "value": 0.2},
        {"op": "set", "target": o("006"), "field": "/layers/1/thickness", "value": 0.3},
        {"op": "set", "target": o("083"), "field": "/refrigerant/charge", "value": 2.5}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("047"))).unwrap();
    assert_eq!(item(&derived, &o("061"))["thickness"], json!(0.2));
    assert_eq!(item(&derived, &o("006"))["layers"][1]["thickness"], json!(0.3));
    assert_eq!(item(&derived, &o("083"))["refrigerant"]["charge"], json!(2.5));
    // A place the item does not have.
    let path = variant_path(&o("047"));
    for field in ["/layers/9/thickness", "/layers/01/thickness", "/nothing/here"] {
        let docs = changed(docs.clone(), &path, |v| {
            v["changes"] = json!([{"op": "set", "target": o("006"), "field": field, "value": 1}])
        });
        let why = Why::NoPlace { target: o("006"), field: field.into() };
        assert_eq!(broken(of_office(&docs, State::Variant(o("047")))), (change_at(&path, 0), why));
    }
}

#[test]
fn a_set_to_null_takes_the_field_out() {
    let docs = with(
        office(),
        office_variant(
            &o("047"),
            None,
            json!([{"op": "set", "target": o("083"), "field": "refrigerant", "value": null}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("047"))).unwrap();
    assert_eq!(item(&derived, &o("083")).get("refrigerant"), None);
}

#[test]
fn changes_on_a_component_a_system_and_a_stated_space() {
    let docs = with(
        office(),
        office_variant(
            &o("048"),
            None,
            json!([
        {"op": "set", "target": o("071"), "field": "phase", "value": "demolished"},
        {"op": "set", "target": o("083"), "field": "output", "value": 30},
        {"op": "add", "into": o("002"), "list": "systems", "item": {"id": o("0a2"), "kind": "boiler", "carrier": "naturalGas", "output": 20}}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("048"))).unwrap();
    assert_eq!(item(&derived, &o("071"))["phase"], "demolished");
    assert_eq!(item(&derived, &o("083"))["output"], json!(30));
    assert_eq!(item(&derived, &o("0a2"))["kind"], "boiler");
    let f = "019a5e05-0000-7000-8000-000000000";
    let space = format!("{f}01b");
    let variant = json!({"schema": "1.0", "id": format!("{f}0a0"), "building": format!("{f}002"),
        "changes": [{"op": "set", "target": space, "field": "area", "value": 120.5}]});
    let docs = with(example("buero-im-angebot"), (format!("variants/{f}0a0.json"), variant));
    let derived = derive(&format!("{f}002"), &docs, &State::Variant(format!("{f}0a0")), &Reader::plain()).unwrap();
    assert_eq!(item(&derived, &space)["area"], json!(120.5));
}

#[test]
fn what_an_add_cannot_do_breaks_the_state() {
    let path = variant_path(&o("049"));
    let one = |change: Value| {
        let docs = with(office(), office_variant(&o("049"), None, json!([change])));
        broken(of_office(&docs, State::Variant(o("049"))))
    };
    let item = json!({"id": o("0a3"), "name": "x"});
    assert_eq!(
        one(json!({"op": "add", "into": o("0ff"), "list": "x", "item": item})),
        (change_at(&path, 0), Why::IntoMissing(o("0ff")))
    );
    // An item, or an item within it, whose id the state holds.
    let held = json!({"id": o("0a3"), "layers": [{"id": o("061"), "material": {}, "thickness": 0.1}]});
    assert_eq!(
        one(json!({"op": "add", "into": o("002"), "list": "constructions", "item": held})).1,
        Why::AlreadyHeld(o("061"))
    );
    let not_a_list = Why::NotAList { into: o("002"), list: "label".into() };
    assert_eq!(one(json!({"op": "add", "into": o("002"), "list": "label", "item": item})).1, not_a_list);
    assert_eq!(
        one(json!({"op": "add", "into": o("002"), "list": "constructions", "item": {"name": "x"}})).1,
        Why::Malformed("item")
    );
    assert_eq!(
        one(json!({"op": "set", "target": o("015"), "field": "id", "value": o("0a3")})).1,
        Why::SetsId(o("015"))
    );
    assert_eq!(one(json!({"op": "remove", "target": o("002")})).1, Why::RemovesBuilding);
    assert_eq!(one(json!({"op": "set", "field": "x", "value": 1})).1, Why::Malformed("target"));
    // A set whose value brings an id the state holds elsewhere; one that keeps the ids its place held is fine.
    let layers = json!([{"id": o("064"), "material": {}, "thickness": 0.1}]);
    assert_eq!(
        one(json!({"op": "set", "target": o("005"), "field": "layers", "value": layers})).1,
        Why::AlreadyHeld(o("064"))
    );
    let docs = with(
        office(),
        office_variant(&o("049"), None, json!([{"op": "set", "target": o("006"), "field": "layers", "value": layers}])),
    );
    assert!(of_office(&docs, State::Variant(o("049"))).is_ok());
}

#[test]
fn an_add_creates_the_list_its_item_goes_into() {
    let docs = with(
        office(),
        office_variant(
            &o("049"),
            None,
            json!([
        {"op": "add", "into": o("004"), "list": "spaces", "item": {"id": o("0a4"), "label": "Foyer", "area": 40}}]),
        ),
    );
    let derived = of_office(&docs, State::Variant(o("049"))).unwrap();
    assert_eq!(item(&derived, &o("0a4"))["label"], "Foyer");
}

#[test]
fn an_id_two_items_hold_breaks_a_change_naming_it() {
    let docs = changed(office(), &format!("buildings/{O}002.json"), |b| {
        b["constructions"][0]["layers"][0]["id"] = json!(o("064"));
    });
    let docs = with(
        docs,
        office_variant(&o("049"), None, json!([{"op": "set", "target": o("064"), "field": "thickness", "value": 0.1}])),
    );
    assert_eq!(broken(of_office(&docs, State::Variant(o("049")))).1, Why::TwoItems(o("064")));
}

#[test]
fn a_reference_left_without_its_item_breaks_the_state() {
    let path = variant_path(&o("040"));
    let removing = |targets: &[Id]| {
        let changes: Vec<Value> = targets.iter().map(|t| json!({"op": "remove", "target": t})).collect();
        changed(office(), &path, |v| v["changes"] = json!(changes))
    };
    let at = |i| change_at(&path, i);
    let dangling = |item: &str, field: &str, target: &str| Why::Dangling {
        item: Some(o(item)),
        field: field.into(),
        target: o(target),
    };
    // `of`: the ceiling hung from the slab; nothing is removed along with it.
    assert_eq!(
        broken(of_office(&removing(&[o("015")]), State::Variant(o("040")))),
        (at(0), dangling("075", "of", "015"))
    );
    assert!(of_office(&removing(&[o("075"), o("015")]), State::Variant(o("040"))).is_ok());
    // Re-pointed: whole again.
    let docs = changed(removing(&[o("015")]), &path, |v| {
        v["changes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"op": "set", "target": o("075"), "field": "of", "value": o("020")}))
    });
    assert!(of_office(&docs, State::Variant(o("040"))).is_ok());
    // `host`, a construction, `items` of an installed amount, `location`.
    assert_eq!(broken(of_office(&removing(&[o("00a")]), State::Variant(o("040")))).1, dangling("016", "host", "00a"));
    assert_eq!(
        broken(of_office(&removing(&[o("008")]), State::Variant(o("040")))).1,
        dangling("00e", "construction", "008")
    );
    assert_eq!(broken(of_office(&removing(&[o("014")]), State::Variant(o("040")))).1, dangling("085", "items", "014"));
    let (at0, why) = broken(of_office(&removing(&[o("004")]), State::Variant(o("040"))));
    assert_eq!((at0, why), (at(0), dangling("082", "location", "004")));
    // A set that names an item that is not there.
    let docs = changed(office(), &path, |v| {
        v["changes"] = json!([{"op": "set", "target": o("075"), "field": "of", "value": o("0ff")}])
    });
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))), (at(0), dangling("075", "of", "0ff")));
    // `within`, in the workshop.
    let g = "019a5e01-0000-7000-8000-000000000";
    let variant = json!({"schema": "1.0", "id": format!("{g}0a0"), "building": format!("{g}002"),
        "changes": [{"op": "remove", "target": format!("{g}019")}]});
    let docs = with(example("werkstatt-am-bach"), (format!("variants/{g}0a0.json"), variant));
    let (_, why) = broken(derive(&format!("{g}002"), &docs, &State::Variant(format!("{g}0a0")), &Reader::plain()));
    assert!(matches!(&why, Why::Dangling { target, .. } if *target == format!("{g}019")), "{why:?}");
}

#[test]
fn a_reference_dangling_in_the_building_already_breaks_no_state() {
    let docs = changed(office(), &format!("buildings/{O}002.json"), |b| {
        b["parts"][0]["storeys"][0]["walls"][4]["construction"] = json!(o("0ff"))
    });
    assert!(of_office(&docs, State::Variant(o("042"))).is_ok());
}

#[test]
fn an_item_named_in_affects_must_be_in_the_base_state_or_its_own() {
    let path = variant_path(&o("040"));
    let docs = changed(office(), &path, |v| v["affects"] = json!([o("015"), o("0ff")]));
    let place = Some(Place { document: path.clone(), step: None, measure: None, change: None });
    assert_eq!(broken(of_office(&docs, State::Variant(o("040")))), (place, Why::AffectsMissing(o("0ff"))));
    // What it adds, and what it removes.
    let docs = changed(office(), &path, |v| v["affects"] = json!([o("041")]));
    assert!(of_office(&docs, State::Variant(o("040"))).is_ok());
    let docs = changed(office(), &path, |v| {
        v["changes"] = json!([{"op": "remove", "target": o("075")}]);
        v["affects"] = json!([o("075")]);
    });
    assert!(of_office(&docs, State::Variant(o("040"))).is_ok());
}

#[test]
fn a_change_that_leaves_no_building_is_named() {
    let path = variant_path(&o("040"));
    let docs = changed(office(), &path, |v| {
        v["changes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"op": "set", "target": o("015"), "field": "top", "value": "hoch"}));
        v["changes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"op": "set", "target": o("015"), "field": "label", "value": "Decke"}));
    });
    // A reader that checks that every slab's `top` is a whole number.
    let rules = |b: &Value| -> Vec<String> {
        let slabs = b["parts"][0]["storeys"][0]["slabs"].as_array().cloned().unwrap_or_default();
        slabs.iter().filter(|s| !s["top"].is_i64()).map(|s| format!("{} has no whole top", s["id"])).collect()
    };
    let reader = Reader::new(None, rules);
    let (at, why) = broken(derive(&o("002"), &docs, &State::Variant(o("040")), &reader));
    assert_eq!(at, change_at(&path, 2));
    assert_eq!(why, Why::Breach(format!("\"{}\" has no whole top", o("015"))));
    // A reader that checks nothing derives it.
    assert!(of_office(&docs, State::Variant(o("040"))).is_ok());
}

#[test]
fn a_newer_op_leaves_the_state_unknown_wherever_it_stands() {
    let path = variant_path(&o("040"));
    let newer = json!({"op": "duplicate", "target": o("015")});
    let broken_set = json!({"op": "set", "target": o("0ff"), "field": "top", "value": 1});
    for changes in [json!([broken_set, newer]), json!([newer, broken_set])] {
        let docs = changed(office(), &path, |v| v["changes"] = changes.clone());
        let (_, why) = unknown(of_office(&docs, State::Variant(o("040"))));
        assert_eq!(why, Why::Op(json!("duplicate")));
    }
    // Over a roadmap's steps: from the step holding it on.
    let docs =
        changed(haus(), ROADMAP, |r| r["steps"][2]["measures"][0]["changes"][0] = json!({"op": "move", "by": [0, 50]}));
    assert!(of_haus(&docs, State::Step(h("021"))).is_ok());
    let (at, why) = unknown(of_haus(&docs, State::Step(h("023"))));
    assert_eq!((at.unwrap().measure, why), (Some(h("027")), Why::Op(json!("move"))));
}

#[test]
fn an_app_change_without_its_app_is_unknown_whatever_else_fails() {
    let path = variant_path(&o("040"));
    let unnamed = json!({"op": "app", "change": {"assign": o("015")}});
    let docs = changed(office(), &path, |v| v["changes"].as_array_mut().unwrap().push(unnamed.clone()));
    assert_eq!(unknown(of_office(&docs, State::Variant(o("040")))), (change_at(&path, 2), Why::App));
    let docs = changed(docs, &path, |v| {
        v["changes"].as_array_mut().unwrap().push(json!({"op": "remove", "target": o("0ff")}))
    });
    assert_eq!(unknown(of_office(&docs, State::Variant(o("040")))), (change_at(&path, 2), Why::App));
}

#[test]
fn app_changes_come_back_in_the_order_they_come_with_where_they_came_from() {
    let path = variant_path(&o("040"));
    let app = |app: &str, n: i64| json!({"op": "app", "app": app, "change": {"n": n}});
    let docs = changed(office(), &path, |v| {
        let changes = v["changes"].as_array_mut().unwrap();
        changes.insert(0, app("zeta", 1));
        changes.extend([app("alpha", 2), app("zeta", 3)]);
    });
    let docs = changed(docs, &variant_path(&o("042")), |v| v["changes"].as_array_mut().unwrap().push(app("alpha", 4)));
    let derived = of_office(&docs, State::Variant(o("042"))).unwrap();
    let order: Vec<(&str, &Value)> = derived.app.iter().map(|c| (c.app.as_str(), &c.change["n"])).collect();
    assert_eq!(order, [("zeta", &json!(1)), ("alpha", &json!(2)), ("zeta", &json!(3)), ("alpha", &json!(4))]);
    assert_eq!(derived.apps(), ["zeta", "alpha"]);
    assert_eq!(derived.app[0].at, change_at(&variant_path(&o("040")), 0).unwrap());
    assert_eq!(derived.app[3].at, change_at(&variant_path(&o("042")), 5).unwrap());
    // Not applied: the building is the state without them.
    assert_eq!(derived.building, of_office(&office(), State::Variant(o("042"))).unwrap().building);
}
