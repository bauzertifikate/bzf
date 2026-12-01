// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Variants (README, "Variants") and the way back into the source model (README, "Values back into the source
//! model"), checked as any reader can check them, on the example office and changes made to it.

use bzf::canonical::hash;
use bzf::project::{BUILDING_OPS, Tree, check, documents, read_folder, share};
use bzf::schemas::Schemas;
use bzf::variant::{self, State};
use serde_json::{Value, json};
use std::path::Path;

const BUILDING: &str = "Daten/buildings/019a5e03-0000-7000-8000-000000000002.json";
const SLAB: &str = "019a5e03-0000-7000-8000-000000000015";
const SOUTH: &str = "019a5e03-0000-7000-8000-00000000000a";
const DECK: &str = "019a5e03-0000-7000-8000-000000000040";
const WALLS: &str = "019a5e03-0000-7000-8000-000000000042";
const RESULT: &str = "Ergebnisse/Ökobilanz/Entwurf Index b/ergebnis.json";
const TABLE: &str = "Ergebnisse/Ökobilanz/Entwurf Index b/bauteilwerte.json";
const OTHER: &str = "019a5e03-0000-7000-8000-0000000000ff";

fn office() -> Tree {
    read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/buero-am-kanal")).unwrap()
}

fn json_of(tree: &Tree, path: &str) -> Value {
    serde_json::from_slice(&tree[path]).unwrap()
}

fn put(tree: &mut Tree, path: &str, doc: &Value) {
    tree.insert(path.to_string(), serde_json::to_vec_pretty(doc).unwrap());
}

fn variant_path(id: &str) -> String {
    format!("Daten/variants/{id}.json")
}

/// `tree` with the document at `path` changed by `change`.
fn changed(mut tree: Tree, path: &str, change: impl FnOnce(&mut Value)) -> Tree {
    let mut doc = json_of(&tree, path);
    change(&mut doc);
    put(&mut tree, path, &doc);
    tree
}

/// The table changed by `change`, and the record naming it by its new hash, so that only the change counts.
fn with_table(change: impl FnOnce(&mut Value)) -> Tree {
    let tree = changed(office(), TABLE, change);
    let named = hash(&json_of(&tree, TABLE));
    changed(tree, RESULT, |record| record["files"]["bauteilwerte.json"] = json!(named))
}

fn has(found: &[String], what: &str) -> bool {
    found.iter().any(|line| line.contains(what))
}

#[test]
fn the_example_office_is_valid_and_its_variants_open() {
    let schemas = Schemas::new();
    let report = check(&office(), &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, &format!("variants/{WALLS}.json: open")), "{:?}", report.notes);
    assert!(has(&report.notes, &format!("{RESULT}: current")), "{:?}", report.notes);
    assert!(has(&report.notes, "1 element row is of an item the model never had"), "{:?}", report.notes);
    let docs = documents(&office());
    assert_eq!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Open);
    assert_eq!(variant::state(WALLS, &docs, &BUILDING_OPS, &[]), State::Open);
}

/// Whether a variant is broken is derived, never stored: a change of the building breaks it, a reader says so, and
/// it is no error. A variant over a broken, dropped or adopted variant follows its base.
#[test]
fn a_variant_whose_target_is_gone_is_broken_not_refused() {
    let schemas = Schemas::new();
    // The slab the first variant changes is no longer in the building, nor the ceiling hung from it.
    let tree = changed(office(), BUILDING, |b| {
        let storey = &mut b["parts"][0]["storeys"][0];
        storey["slabs"].as_array_mut().unwrap().retain(|s| s["id"] != SLAB);
        storey["components"].as_array_mut().unwrap().retain(|c| c["of"] != SLAB);
    });
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, &format!("variants/{DECK}.json: broken")), "{:?}", report.notes);
    assert!(has(&report.notes, &format!("it sets \"construction\" of {SLAB}")), "{:?}", report.notes);
    // The variant over it is broken with it.
    let docs = documents(&tree);
    assert_eq!(
        variant::state(WALLS, &docs, &BUILDING_OPS, &[]),
        State::Broken(vec![format!("its base {DECK} is broken")])
    );
    // The result is stale, and says so: it is no error either.
    assert!(has(&report.notes, &format!("{RESULT}: stale")), "{:?}", report.notes);

    // The target returns: open again.
    let docs = documents(&office());
    assert_eq!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Open);

    // Dropped: kept, never applied, and a variant over it has no base state. Adopted: its changes are in the building,
    // so the variant over it changes the building as it stands.
    let dropped = changed(office(), &variant_path(DECK), |v| v["status"] = json!("dropped"));
    let docs = documents(&dropped);
    assert_eq!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Dropped);
    assert_eq!(
        variant::state(WALLS, &docs, &BUILDING_OPS, &[]),
        State::Broken(vec![format!("its base {DECK} is dropped")])
    );
    let adopted = changed(office(), &variant_path(DECK), |v| v["status"] = json!("adopted"));
    let docs = documents(&adopted);
    assert_eq!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Adopted);
    assert_eq!(variant::state(WALLS, &docs, &BUILDING_OPS, &[]), State::Open);

    // An item it adds that its base state already holds breaks it, and is no error: a sibling variant that adds the
    // same construction, once the other is adopted and its construction is in the building.
    let deck = json_of(&office(), &variant_path(DECK));
    let mut tree = changed(office(), &variant_path(WALLS), |v| {
        v.as_object_mut().unwrap().remove("base");
        v["changes"].as_array_mut().unwrap().insert(0, deck["changes"][0].clone());
    });
    assert_eq!(variant::state(WALLS, &documents(&tree), &BUILDING_OPS, &[]), State::Open);
    let added = deck["changes"][0]["item"].clone();
    tree = changed(tree, &variant_path(DECK), |v| v["status"] = json!("adopted"));
    tree = changed(tree, BUILDING, |b| b["constructions"].as_array_mut().unwrap().push(added));
    let held = "it adds 019a5e03-0000-7000-8000-000000000041, which its base state already holds";
    assert_eq!(variant::state(WALLS, &documents(&tree), &BUILDING_OPS, &[]), State::Broken(vec![held.into()]));
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, held), "{:?}", report.notes);

    // An affected item that is not there breaks it too; one it adds itself does not.
    let tree = changed(office(), &variant_path(DECK), |v| v["affects"] = json!([SLAB, OTHER]));
    let docs = documents(&tree);
    assert!(matches!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Broken(why) if why[0].contains(OTHER)));
    let tree =
        changed(office(), &variant_path(DECK), |v| v["affects"] = json!(["019a5e03-0000-7000-8000-000000000041"]));
    assert_eq!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Open);
}

/// A change the reader does not apply leaves the variant's state unknown: an `app` change of an app whose documents it
/// does not have, a newer op, a status it does not know.
#[test]
fn a_change_the_reader_cannot_apply_leaves_the_state_unknown() {
    let app = json!({"op": "app", "app": "lca-beispiel", "change": {"assign": SLAB}});
    let tree = changed(office(), &variant_path(DECK), |v| v["changes"].as_array_mut().unwrap().push(app));
    let docs = documents(&tree);
    assert_eq!(
        variant::state(DECK, &docs, &BUILDING_OPS, &[]),
        State::Unknown("a change of the app lca-beispiel".into())
    );
    assert_eq!(variant::state(DECK, &docs, &BUILDING_OPS, &["lca-beispiel"]), State::Open);
    assert!(matches!(variant::state(WALLS, &docs, &BUILDING_OPS, &[]), State::Unknown(why) if why.contains(DECK)));
    let report = check(&tree, &Schemas::new());
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, "its state cannot be derived by this program"), "{:?}", report.notes);

    // After a change of an op the reader does not know, it cannot tell which items there are: a later change naming
    // an item the unknown change might have made leaves the state unknown, not broken.
    let tree = changed(office(), &variant_path(DECK), |v| {
        v["changes"] = json!([{"op": "duplicate", "target": SLAB, "as": OTHER}, {"op": "set", "target": OTHER, "field": "top", "value": 3600}]);
    });
    assert_eq!(
        variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]),
        State::Unknown("a change of the op \"duplicate\"".into())
    );

    let tree = changed(office(), &variant_path(DECK), |v| v["status"] = json!("parked"));
    let docs = documents(&tree);
    assert!(matches!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Unknown(_)));
}

/// A variant over a roadmap step: its base state is the building with the planned steps up to it applied, so it may
/// change what that step adds. Over a declined step it is broken, over a done one it changes the building as it
/// stands.
#[test]
fn a_variant_over_a_roadmap_step() {
    let step = "019a5e03-0000-7000-8000-000000000051";
    let added = "019a5e03-0000-7000-8000-000000000052";
    let roadmap = json!({"schema": "1.0", "id": "019a5e03-0000-7000-8000-000000000050",
        "building": "019a5e03-0000-7000-8000-000000000002",
        "steps": [{"id": step, "measures": [{"id": "019a5e03-0000-7000-8000-000000000053", "changes": [
            {"op": "add", "into": "019a5e03-0000-7000-8000-000000000002", "list": "systems",
             "item": {"id": added, "kind": "heatPump"}}]}]}]});
    let mut tree = office();
    put(&mut tree, "Daten/roadmaps/019a5e03-0000-7000-8000-000000000050.json", &roadmap);
    let tree = changed(tree, &variant_path(DECK), |v| {
        v["base"] = json!(step);
        v["changes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"op": "set", "target": added, "field": "output", "value": 12}));
    });
    assert_eq!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Open);
    let report = check(&tree, &Schemas::new());
    // The result's figures for the variant now rest on the roadmap too, which it does not name.
    assert!(
        has(&report.errors, "roadmaps/019a5e03-0000-7000-8000-000000000050.json is not among its inputs"),
        "{:?}",
        report.errors
    );
    // A planned step without that addition: the set's target is not there.
    let roadmap_path = "Daten/roadmaps/019a5e03-0000-7000-8000-000000000050.json";
    let declined = changed(tree.clone(), roadmap_path, |r| r["steps"][0]["status"] = json!("declined"));
    let docs = documents(&declined);
    assert!(
        matches!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Broken(why) if why[0].contains("declined"))
    );
    let done = changed(tree, roadmap_path, |r| r["steps"][0]["status"] = json!("done"));
    let docs = documents(&done);
    // Done: its changes are in the building, which does not hold the heat pump here, so the set is broken.
    assert!(matches!(variant::state(DECK, &docs, &BUILDING_OPS, &[]), State::Broken(why) if why[0].contains(added)));
}

/// What breaks a rule: a base that is not there, of another building, or leading back to the variant; a building the
/// project does not have; an open variant adding what the building holds; a result whose figures for a variant do not
/// name it among their inputs.
#[test]
fn what_breaks_a_variants_rule_is_an_error() {
    let schemas = Schemas::new();
    let errors = |tree: &Tree| check(tree, &schemas).errors;

    let tree = changed(office(), &variant_path(DECK), |v| v["base"] = json!(OTHER));
    assert!(has(&errors(&tree), &format!("its base {OTHER} is no roadmap step or variant of the project")));

    let tree = changed(office(), &variant_path(DECK), |v| v["base"] = json!(WALLS));
    let found = errors(&tree);
    assert!(has(&found, &format!("variants/{DECK}.json: its base leads back to itself")), "{found:?}");
    assert!(has(&found, &format!("variants/{WALLS}.json: its base leads back to itself")), "{found:?}");
    assert!(matches!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Broken(_)));

    let tree = changed(office(), &variant_path(DECK), |v| v["building"] = json!(OTHER));
    let found = errors(&tree);
    assert!(has(&found, &format!("its building {OTHER} is no building of the project")), "{found:?}");
    assert!(has(&found, &format!("its base {DECK} is a variant of another building")), "{found:?}");

    let tree = changed(office(), RESULT, |r| {
        r["inputs"].as_object_mut().unwrap().remove(&format!("variants/{DECK}.json"));
    });
    let found = errors(&tree);
    assert!(
        has(&found, &format!("figures for the variant {WALLS}, and variants/{DECK}.json is not among its inputs")),
        "{found:?}"
    );
    assert!(has(&found, &format!("figures for the variant {DECK}, and variants/{DECK}.json")), "{found:?}");
}

/// A variant whose state leaves an item naming another it removed (a ceiling `of` a removed slab, a window whose
/// `host` is gone) is broken, a note: nothing is removed along with it. Re-pointed or removed too, it is open again.
#[test]
fn a_variant_leaving_a_reference_without_its_item_is_broken() {
    let schemas = Schemas::new();
    const CEILING: &str = "019a5e03-0000-7000-8000-000000000075";
    const WINDOW: &str = "019a5e03-0000-7000-8000-000000000016";
    let remove = |targets: &[&str]| {
        let changes: Vec<Value> = targets.iter().map(|t| json!({"op": "remove", "target": t})).collect();
        changed(office(), &variant_path(DECK), move |v| v["changes"] = json!(changes))
    };
    let tree = remove(&[SLAB]);
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let note = format!("{CEILING} names {SLAB} in `of`, which is not in its state");
    assert!(has(&report.notes, &note), "{:?}", report.notes);
    assert!(matches!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Broken(_)));
    // Removed along with it by the variant itself: open.
    let tree = remove(&[CEILING, SLAB]);
    assert_eq!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Open);
    // Re-pointed by the variant: open.
    let tree = changed(remove(&[SLAB]), &variant_path(DECK), |v| {
        v["changes"].as_array_mut().unwrap().push(json!({"op": "set", "target": CEILING, "field": "of",
            "value": "019a5e03-0000-7000-8000-000000000020"}))
    });
    assert_eq!(variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]), State::Open);
    // A window whose wall the variant removes.
    let tree = remove(&[SOUTH]);
    let found = format!("{:?}", variant::state(DECK, &documents(&tree), &BUILDING_OPS, &[]));
    assert!(found.contains(&format!("{WINDOW} names {SOUTH} in `host`")), "{found}");
}

/// The table beside a result is named by the record's hash: a change to it, or its absence, is an error, as is what it
/// says against its record and the project.
#[test]
fn the_way_back_is_the_table_its_result_names() {
    let schemas = Schemas::new();
    let errors = |tree: &Tree| check(tree, &schemas).errors;

    // Changed after the record was written: not the table of this result.
    let tree = changed(office(), TABLE, |t| t["rows"][0]["values"]["bzf:mass"]["value"] = json!(1));
    assert!(has(&errors(&tree), &format!("{TABLE}: has another hash than its result record names")));
    // Written another way, it is the same table.
    let tree = changed(office(), TABLE, |_| {});
    assert!(errors(&tree).is_empty(), "{:?}", errors(&tree));
    let mut tree = office();
    tree.remove(TABLE);
    assert!(has(&errors(&tree), "bauteilwerte.json beside it, which is not there"));
    // Not named by its record: no part of the result, and noted.
    let tree = changed(office(), RESULT, |r| {
        r.as_object_mut().unwrap().remove("files");
    });
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, "not named by its result record"), "{:?}", report.notes);

    // Invalid against its schema.
    assert!(has(&errors(&with_table(|t| t["rows"][0]["share"] = json!(2))), "as item-values"));
    // What it says against its record and the project. The rows by what they are: the wall type's and the first
    // material's.
    let rows = json_of(&office(), TABLE)["rows"].as_array().unwrap().clone();
    let wall_type = rows.iter().position(|r| r["construction"] == "019a5e03-0000-7000-8000-000000000005").unwrap();
    let material = rows.iter().position(|r| r["row"] == "material").unwrap();
    let column_type = rows.iter().position(|r| r["components"].is_array()).unwrap();
    let cases: [(&dyn Fn(&mut Value), &str); 15] = [
        (&|t| t["stage"] = json!("bid"), "its stage is \"bid\", its result's \"design\""),
        (&|t| t["model"]["project"] = json!("0aaaaaaaaaaaaaaaaaaaaa"), "its model is not the model of its plan state"),
        (&|t| t["planState"] = json!(OTHER), &format!("its plan state {OTHER} is not here")),
        (&|t| t["state"] = json!("target"), "it is for the state target, for which its result has no figures"),
        (
            &|t| t["rows"][2]["item"] = json!(OTHER),
            &format!("a row (element) names {OTHER}, which is not in the project"),
        ),
        (&|t| t["rows"][2]["keys"] = t["rows"][3]["keys"].clone(), "is on more than one element row"),
        (
            &|t| {
                t["rows"][1].as_object_mut().unwrap().remove("share");
            },
            &format!("the 2 element rows of {SOUTH} do not each say how"),
        ),
        (
            &|t| t["rows"][2]["keys"] = json!(["0aaaaaaaaaaaaaaaaaaaab"]),
            "has the key 0aaaaaaaaaaaaaaaaaaaab, which is none of its source ids",
        ),
        (
            &|t| t["rows"][wall_type]["keys"] = json!(["0aaaaaaaaaaaaaaaaaaaab"]),
            "a row (type) of 019a5e03-0000-7000-8000-000000000005 has the key 0aaaaaaaaaaaaaaaaaaaab",
        ),
        // The columns' type: its keys are those of the components' source type, never their own.
        (
            &|t| t["rows"][column_type]["keys"] = json!(["1Sa1Bb2Cc3Dd4Ee5Ff6Gg7"]),
            "a row (type) of 019a5e03-0000-7000-8000-000000000070 has the key 1Sa1Bb2Cc3Dd4Ee5Ff6Gg7, which is none of \
             its source type's ids",
        ),
        (
            &|t| t["rows"][column_type]["components"][1] = json!("019a5e03-0000-7000-8000-000000000072"),
            "a row (type) of 019a5e03-0000-7000-8000-000000000072 has the key 1Tp0StStb30x30Aa0Bb1Cc",
        ),
        (
            &|t| t["rows"][column_type]["components"][0] = json!(OTHER),
            &format!("a row (type) names {OTHER}, which is not in the project"),
        ),
        (
            &|t| {
                t["rows"].as_array_mut().unwrap().remove(1);
            },
            &format!("{SOUTH} has the key 0dQw7$Ue1A2Bb3Cc4Dd5Ee, which none of its rows carries"),
        ),
        (
            &|t| t["rows"][2]["values"]["bzf:zone"] = json!({"varies": true, "kind": "result"}),
            "a row (element) says bzf:zone varies, which only a material row says",
        ),
        (
            &|t| {
                for row in t["rows"].as_array_mut().unwrap() {
                    row["values"].as_object_mut().map(|v| v.remove("bzf:dataset"));
                }
                t["rows"][material]["values"]["bzf:dataset"] = json!({"varies": true, "kind": "choice"});
            },
            "says bzf:dataset varies, and no type or element row carries it",
        ),
    ];
    for (change, expected) in cases {
        let found = errors(&with_table(change));
        assert!(has(&found, expected), "{expected}: {found:?}");
    }
    // The table's plan state names no model: its keys are of no known model.
    let plan = "Daten/plans/019a5e03-0000-7000-8000-000000000011.json";
    let tree = changed(office(), plan, |p| {
        p.as_object_mut().unwrap().remove("model");
    });
    assert!(has(&errors(&tree), "names no model, so its keys are of no known model"), "{:?}", errors(&tree));
    // A result's stage is its plan state's.
    let tree = changed(office(), plan, |p| p["stage"] = json!("tender"));
    let found = errors(&tree);
    assert!(has(&found, &format!("{RESULT}: its stage is \"design\", its plan state's \"tender\"")), "{found:?}");
    let tree = changed(office(), RESULT, |r| r["planState"] = json!(OTHER));
    assert!(has(&errors(&tree), &format!("{RESULT}: its plan state {OTHER} is not here")));

    // A newer plan state of the same model: the table is still current for its own, and the reader is told.
    let mut tree = office();
    let newer = json!({"schema": "1.1", "id": OTHER, "previous": "019a5e03-0000-7000-8000-000000000011", "stage": "construction",
        "model": {"scheme": "ifc", "project": "1hT4m$Qp9Bv0yXc2LrW8sN"}, "files": []});
    put(&mut tree, &format!("Daten/plans/{OTHER}.json"), &newer);
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, "a newer plan state of its model is here"), "{:?}", report.notes);
}

/// A share passes on the tables its result records name, so that their hashes and signatures still hold.
#[test]
fn a_share_holds_the_tables_its_results_name() {
    let schemas = Schemas::new();
    let mut whole = office();
    whole.insert("Ergebnisse/Ökobilanz/Entwurf Index b/Notizen.txt".into(), b"intern".to_vec());
    let shared = share(&whole, &schemas);
    assert!(shared.contains_key(TABLE) && shared.contains_key(RESULT));
    assert!(shared.keys().any(|path| path.starts_with("Daten/variants/")));
    assert!(!shared.contains_key("Ergebnisse/Ökobilanz/Entwurf Index b/Notizen.txt"));
    let report = check(&shared, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
}
