// SPDX-License-Identifier: Apache-2.0 OR MIT
//! A plan import's `outcome` (README, "Imports of a source model"), checked as any reader can check it, on the example
//! office (Index b merged under what people had added to Index a) and changes made to it.

use bzf::project::{Tree, check, read_folder};
use bzf::schemas::{Schemas, settled};
use serde_json::{Value, json};
use std::path::Path;

const IMPORT_B: &str = "Daten/imports/019a5e03-0000-7000-8000-000000000086.json";
const IMPORT_A: &str = "Daten/imports/019a5e03-0000-7000-8000-00000000008c.json";
const COLUMN_S3: &str = "019a5e03-0000-7000-8000-00000000008d";
const WINDOW: &str = "019a5e03-0000-7000-8000-000000000016";
const OTHER: &str = "019a5e03-0000-7000-8000-0000000000ff";

fn office() -> Tree {
    read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/buero-am-kanal")).unwrap()
}

/// The office with the import of Index b changed by `change`.
fn with_outcome(change: impl FnOnce(&mut Value)) -> Tree {
    let mut tree = office();
    let mut doc: Value = serde_json::from_slice(&tree[IMPORT_B]).unwrap();
    change(&mut doc);
    tree.insert(IMPORT_B.into(), serde_json::to_vec_pretty(&doc).unwrap());
    tree
}

fn errors(tree: &Tree) -> Vec<String> {
    check(tree, &Schemas::new()).errors
}

fn has(found: &[String], what: &str) -> bool {
    found.iter().any(|line| line.contains(what))
}

#[test]
fn the_office_s_outcome_checks_clean() {
    let report = check(&office(), &Schemas::new());
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(!has(&report.notes, "orphaned cannot be told"), "{:?}", report.notes);
    // It shows the three cases: a conflict the merge left (a person has since settled it in the building; the building as
    // the merge left it is examples/conflicts/buero-am-kanal-index-b.json), an orphaned column, a split.
    let import: Value = serde_json::from_slice(&office()[IMPORT_B]).unwrap();
    let states: Vec<&str> =
        import["outcome"]["items"].as_array().unwrap().iter().map(|x| x["state"].as_str().unwrap()).collect();
    assert_eq!(states, ["conflict", "live", "live", "orphaned"]);
    assert_eq!(import["lineage"][0]["to"].as_array().unwrap().len(), 2);
}

#[test]
fn an_outcome_names_only_items_the_project_has() {
    let tree = with_outcome(|d| d["outcome"]["items"][3]["item"] = json!(OTHER));
    assert!(has(&errors(&tree), &format!("names {OTHER}")), "{:?}", errors(&tree));
    let tree = with_outcome(|d| d["outcome"]["items"][1]["from"] = json!([OTHER]));
    assert!(has(&errors(&tree), &format!("names {OTHER}")));
}

#[test]
fn an_item_lies_where_its_state_puts_it() {
    // Live, but not in the import.
    let tree = with_outcome(|d| d["outcome"]["items"][0]["item"] = json!(COLUMN_S3));
    assert!(has(&errors(&tree), "as conflict, but the import holds no such item"), "{:?}", errors(&tree));
    // Orphaned, but still in the import.
    let tree = with_outcome(|d| {
        d["outcome"]["items"][3]["item"] = json!(WINDOW);
        d["outcome"]["orphaned"][0]["item"] = json!(WINDOW);
    });
    assert!(has(&errors(&tree), "as orphaned, but the import still holds it"), "{:?}", errors(&tree));
}

#[test]
fn what_is_orphaned_is_listed_both_ways() {
    let tree = with_outcome(|d| d["outcome"]["orphaned"] = json!([]));
    assert!(has(&errors(&tree), "keeps nothing of it"), "{:?}", errors(&tree));
    let tree = with_outcome(|d| {
        d["outcome"]["items"].as_array_mut().unwrap().pop();
    });
    assert!(has(&errors(&tree), "does not list it as orphaned"), "{:?}", errors(&tree));
    // An orphan of an item that had no keys is valid: it returns only by a person's action.
    let tree = with_outcome(|d| d["outcome"]["orphaned"][0]["keys"] = json!([]));
    assert!(errors(&tree).is_empty(), "{:?}", errors(&tree));
}

/// An item we removed stays excluded when the model drops it: listed so, it is in no import of its own.
#[test]
fn an_excluded_item_the_model_dropped_is_in_no_import() {
    let tree = with_outcome(|d| {
        let items = d["outcome"]["items"].as_array_mut().unwrap();
        items.push(
            json!({"item": COLUMN_S3, "state": "excluded", "event": "dropped", "keys": ["1Sa1Bb2Cc3Dd4Ee5Ff6Gg9"]}),
        );
        items.remove(3);
        d["outcome"]["orphaned"] = json!([]);
    });
    assert!(errors(&tree).is_empty(), "{:?}", errors(&tree));
}

/// What we drew that names a dropped item is listed by references the project has.
#[test]
fn references_name_items_the_project_has() {
    let window = "019a5e03-0000-7000-8000-000000000016";
    let tree =
        with_outcome(|d| d["outcome"]["references"] = json!([{"item": window, "field": "/host", "to": COLUMN_S3}]));
    assert!(errors(&tree).is_empty(), "{:?}", errors(&tree));
    let tree = with_outcome(|d| d["outcome"]["references"] = json!([{"item": window, "field": "/host", "to": OTHER}]));
    assert!(has(&errors(&tree), &format!("names {OTHER}")), "{:?}", errors(&tree));
}

#[test]
fn orphaned_keys_are_keys_an_earlier_import_of_the_model_held() {
    let tree = with_outcome(|d| d["outcome"]["orphaned"][0]["keys"] = json!(["3Xx1Bb2Cc3Dd4Ee5Ff6Gg9"]));
    assert!(has(&errors(&tree), "by the key 3Xx1Bb2Cc3Dd4Ee5Ff6Gg9, which no earlier import held"));
    // Without the import of Index a they cannot be told; its column is then nowhere either.
    let mut tree = office();
    tree.remove(IMPORT_A);
    let report = check(&tree, &Schemas::new());
    assert!(has(&report.notes, "cannot be told"), "{:?}", report.notes);
    assert!(has(&report.errors, &format!("names {COLUMN_S3}")), "{:?}", report.errors);
}

#[test]
fn a_conflict_settled_by_a_removed_value_leaves_the_member_or_entry_out() {
    let doc = json!({"uValue": {"$conflict": {"base": 1.3, "values": [null, 0.9]}}, "gValue": {"$conflict": {"values": [0.5, null]}}});
    assert_eq!(settled(doc), json!({"gValue": 0.5}));
    let doc = json!({"classifications": [{"scheme": "a", "value": "1"}, {"$conflict": {"values": [null, {"scheme": "b", "value": "3"}], "model": null}}]});
    assert_eq!(settled(doc), json!({"classifications": [{"scheme": "a", "value": "1"}]}));
}

/// A re-import's conflict is settled by the model's value it names, whatever the order of its values.
#[test]
fn a_re_import_s_conflict_settles_by_its_model() {
    let doc = json!({"uValue": {"$conflict": {"base": 1.3, "values": [0.9, 1.1], "model": 1.1}}});
    assert_eq!(settled(doc), json!({"uValue": 1.1}));
}
