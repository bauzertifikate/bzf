// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The inventory beyond layered items (building.json `component`, `installed`, an item's `solid`; common.json
//! `constituent`), checked by `bzf check` on the example office and changes made to it: what is an error and what is a
//! note. The rule itself, whether a kept solid counts and where an amount of a material comes from, is tested in its
//! crate (tools/inventory/tests/inventory.rs).

use bzf::inventory::{self, Amount, Inventory};
use bzf::project::{Tree, check, documents, read_folder};
use bzf::schemas::Schemas;
use serde_json::{Value, json};
use std::path::Path;

const BUILDING: &str = "Daten/buildings/019a5e03-0000-7000-8000-000000000002.json";
const IMPORT: &str = "Daten/imports/019a5e03-0000-7000-8000-000000000086.json";
const SOUTH: &str = "019a5e03-0000-7000-8000-00000000000a";
const COLUMN: &str = "019a5e03-0000-7000-8000-000000000070";
const STAIR: &str = "019a5e03-0000-7000-8000-000000000074";
const OTHER: &str = "019a5e03-0000-7000-8000-0000000000ff";
const REBAR: &str = "Betonstahl B500B";

fn office() -> Tree {
    read_folder(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/buero-am-kanal")).unwrap()
}

/// The office with its building changed by `change`.
fn with_building(change: impl FnOnce(&mut Value)) -> Tree {
    let mut tree = office();
    let mut doc: Value = serde_json::from_slice(&tree[BUILDING]).unwrap();
    change(&mut doc);
    tree.insert(BUILDING.into(), serde_json::to_vec_pretty(&doc).unwrap());
    tree
}

fn ground_storey(b: &mut Value) -> &mut Value {
    &mut b["parts"][0]["storeys"][0]
}

/// The component `id` of the ground storey.
fn component<'a>(b: &'a mut Value, id: &str) -> &'a mut Value {
    let list = ground_storey(b)["components"].as_array_mut().unwrap();
    list.iter_mut().find(|c| c["id"] == id).unwrap()
}

/// A change to the building document.
type Change = Box<dyn FnOnce(&mut Value)>;

fn has(found: &[String], what: &str) -> bool {
    found.iter().any(|line| line.contains(what))
}

#[test]
fn the_office_uses_every_addition_and_checks_clean() {
    let schemas = Schemas::new();
    let report = check(&office(), &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    // Its kept solids count, its delivery covers items: nothing about the inventory to note.
    let docs = documents(&office());
    assert!(inventory::notes(&docs).is_empty(), "{:?}", inventory::notes(&docs));
    let text = String::from_utf8(office()[BUILDING].clone()).unwrap();
    for field in [
        "\"components\"",
        "\"extrusion\"",
        "\"holes\"",
        "\"facade\": \"curtainWall\"",
        "\"constituents\"",
        "\"installed\"",
        "\"refrigerant\"",
        "\"usageCategory\"",
        "\"ownership\"",
        "\"solid\"",
        "\"quantities\"",
        "\"texts\"",
    ] {
        assert!(text.contains(field), "the office has no {field}");
    }
}

/// What a building says against itself about its inventory is an error of `bzf check`.
#[test]
fn what_the_inventory_says_against_itself_is_an_error() {
    let schemas = Schemas::new();
    let errors = |tree: &Tree| check(tree, &schemas).errors;
    let cases: Vec<(Change, &str)> = vec![
        // A component is of a wall, slab, roof plate or other component of its building, never of itself.
        (Box::new(|b| component(b, COLUMN)["of"] = json!(COLUMN)), "is no wall, slab, roof plate or other component"),
        (Box::new(|b| component(b, COLUMN)["of"] = json!(OTHER)), "is no wall, slab, roof plate or other component"),
        // Its construction is one of the building's.
        (
            Box::new(|b| {
                let covering = component(b, "019a5e03-0000-7000-8000-000000000075");
                covering["construction"] = json!(OTHER);
            }),
            "which its building does not have",
        ),
        // Its profile is a simple ring, its holes lie apart inside it.
        (
            Box::new(|b| component(b, COLUMN)["body"]["profile"] = json!([[0, 0], [300, 300], [300, 0], [0, 300]])),
            "a profile that is no simple ring",
        ),
        (
            Box::new(|b| {
                component(b, COLUMN)["body"]["holes"] = json!([[[100, 100], [100, 400], [200, 400], [200, 100]]])
            }),
            "holes that do not lie apart",
        ),
        // A component's layers fill its body.
        (
            Box::new(|b| component(b, "019a5e03-0000-7000-8000-000000000075")["body"]["length"] = json!(20)),
            "is 20.0 mm long, its construction's layers 15.0 mm thick",
        ),
        // A material's constituents are not more than the whole.
        (
            Box::new(|b| {
                component(b, COLUMN)["material"]["constituents"] = json!([
                    {"material": {"name": REBAR}, "massPerVolume": 2000},
                    {"material": {"name": "Stahlfasern"}, "massFraction": 0.2}
                ])
            }),
            "of its mass, more than the whole",
        ),
        // Shares of no stated basis are not more than the whole either.
        (
            Box::new(|b| {
                component(b, COLUMN)["material"]["constituents"] = json!([
                    {"material": {"name": "Beton"}, "fraction": 0.9},
                    {"material": {"name": REBAR}, "fraction": 0.2}
                ])
            }),
            "by their fractions, more than the whole",
        ),
        // An installed entry covers items of its building.
        (
            Box::new(|b| b["installed"][0]["covers"]["items"] = json!([OTHER])),
            "covers 019a5e03-0000-7000-8000-0000000000ff, which is no item",
        ),
        (
            Box::new(|b| b["installed"][0]["covers"]["items"] = json!(["019a5e03-0000-7000-8000-000000000004"])),
            "which is no item of its building",
        ),
        // Two deliveries of one material for one item.
        (
            Box::new(|b| {
                let mut second = b["installed"][0].clone();
                second["id"] = json!(OTHER);
                second["covers"] = json!({"kinds": ["column", "footing"]});
                b["installed"].as_array_mut().unwrap().push(second);
            }),
            "is covered by 2 installed entries of Betonstahl B500B",
        ),
        // A kept solid its import does not hold, or one without a plan state.
        (
            Box::new(|b| ground_storey(b)["walls"][0]["solid"] = json!(SOUTH)),
            "which the import of its plan state does not hold",
        ),
        (
            Box::new(|b| {
                let stair = component(b, STAIR);
                stair["source"].as_object_mut().unwrap().remove("planState");
            }),
            "names a kept solid but no plan state",
        ),
    ];
    for (change, expected) in cases {
        let found = errors(&with_building(change));
        assert!(has(&found, expected), "{expected}: {found:?}");
    }
}

/// What is as the format allows and still worth knowing is a note: a delivery that covers nothing, a kept solid that no
/// longer counts or cannot be read, an element's kept solid its import lacks (valid since 0.3).
#[test]
fn what_a_reader_should_know_is_a_note() {
    let schemas = Schemas::new();
    let cases: Vec<(Tree, &str)> = vec![
        (
            with_building(|b| b["installed"][0]["covers"] = json!({"kinds": ["pile"]})),
            "covers no item: listed, never counted",
        ),
        (with_building(|b| drop(b["installed"][0].as_object_mut().unwrap().remove("covers"))), "covers no item"),
        (with_building(|b| ground_storey(b)["slabs"][0]["top"] = json!(-50)), "has changed since its import (top)"),
        (
            with_building(|b| b["constructions"][2]["layers"][0]["thickness"] = json!(0.35)),
            "has changed since its import (construction)",
        ),
        (
            {
                let mut tree = office();
                tree.remove(IMPORT);
                tree
            },
            "the import of its plan state is not here",
        ),
        (
            with_building(|b| {
                ground_storey(b)["elements"] = json!([{"id": OTHER, "of": SOUTH, "layer": 0, "solid": OTHER,
                    "source": {"kind": "ifc", "planState": "019a5e03-0000-7000-8000-000000000011"}}]);
            }),
            "element 019a5e03-0000-7000-8000-0000000000ff names the solid",
        ),
        (
            with_building(|b| {
                ground_storey(b)["elements"] = json!([{"id": OTHER, "of": SOUTH, "layer": 0, "solid": OTHER}]);
            }),
            "element 019a5e03-0000-7000-8000-0000000000ff names a kept solid but no plan state",
        ),
        (
            with_import(office(), |i| {
                i["buildings"][0]["parts"][0]["storeys"][0]["components"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|c| c["id"] != STAIR)
            }),
            "its import holds no item with its id",
        ),
        (
            with_building(|b| b["installed"][0]["material"]["name"] = json!("Betonstahl B500 B")),
            "the name of no material of its building",
        ),
    ];
    for (tree, expected) in cases {
        let report = check(&tree, &schemas);
        assert!(report.errors.is_empty(), "{expected}: {:?}", report.errors);
        assert!(has(&report.notes, expected), "{expected}: {:?}", report.notes);
    }
}

/// What `f` makes of the office's building in `tree`, indexed.
fn with_inventory<T>(tree: &Tree, f: impl FnOnce(&Inventory) -> T) -> T {
    let docs = documents(tree);
    let b = docs["buildings/019a5e03-0000-7000-8000-000000000002.json"].clone();
    f(&Inventory::new(&docs, &b))
}

fn amount(tree: &Tree, id: &str, material: &str) -> Amount {
    with_inventory(tree, |inv| inv.amount(&inv.item(id).unwrap(), material))
}

/// The office's import changed by `change`.
fn with_import(tree: Tree, change: impl FnOnce(&mut Value)) -> Tree {
    let mut tree = tree;
    let mut import: Value = serde_json::from_slice(&tree[IMPORT]).unwrap();
    change(&mut import);
    tree.insert(IMPORT.into(), serde_json::to_vec(&import).unwrap());
    tree
}

/// A storey's floor build-up, a dormer and a system are items a delivery may cover; two deliveries of one material on
/// a system are an error as on any item.
#[test]
fn floors_dormers_and_systems_are_items_of_the_inventory() {
    let schemas = Schemas::new();
    let storey = "019a5e03-0000-7000-8000-000000000004";
    let heat_pump = "019a5e03-0000-7000-8000-000000000083";
    let tree = with_building(|b| {
        b["constructions"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000e9",
            "layers": [{"material": {"name": "Zementestrich"}, "thickness": 0.06}]}));
        ground_storey(b)["floor"] = json!("019a5e03-0000-7000-8000-0000000000e9");
        b["parts"][0]["dormers"] = json!([{"id": OTHER, "kind": "flat", "eaves": 7000, "roofConstruction": "019a5e03-0000-7000-8000-000000000006",
            "outline": [[13000, 1000], [15000, 1000], [15000, 3000], [13000, 3000]]}]);
        b["installed"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000ea",
            "material": {"name": "Zementestrich"}, "amount": 14, "unit": "m3", "covers": {"items": [storey, OTHER]}}));
    });
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert_eq!(
        amount(&tree, storey, "Zementestrich"),
        Amount::Delivered("019a5e03-0000-7000-8000-0000000000ea".into())
    );
    assert_eq!(amount(&tree, OTHER, "EPS 035"), Amount::Geometry);
    // A storey without a floor build-up is no item a delivery can cover.
    let tree = with_building(|b| b["installed"][0]["covers"]["items"] = json!([storey]));
    assert!(has(&check(&tree, &schemas).errors, "which is no item of its building"));
    // Two deliveries of copper pipe on the heat pump.
    let tree = with_building(|b| {
        for n in ["eb", "ec"] {
            b["installed"].as_array_mut().unwrap().push(json!({"id": format!("019a5e03-0000-7000-8000-0000000000{n}"),
                "material": {"name": "Kupferrohr"}, "amount": 120, "unit": "kg", "covers": {"items": [heat_pump]}}));
        }
    });
    let found = check(&tree, &schemas).errors;
    assert!(has(&found, &format!("system {heat_pump} is covered by 2 installed entries of Kupferrohr")), "{found:?}");
}

/// A component of kind `reinforcement` of `of`, of `material` (none for `""`), with a stated mass and no body.
fn bar_of(id: &str, of: &str, material: &str) -> Value {
    let mut c = json!({"id": id, "label": "Bewehrung", "kind": "reinforcement", "of": of,
        "quantities": [{"quantity": "mass", "value": 48.5, "unit": "kg"}]});
    if !material.is_empty() {
        c["material"] = json!({"name": material});
    }
    c
}

fn bar(id: &str, material: &str) -> Value {
    bar_of(id, COLUMN, material)
}

fn add(b: &mut Value, c: Value) {
    ground_storey(b)["components"].as_array_mut().unwrap().push(c);
}

const BAR: &str = "019a5e03-0000-7000-8000-0000000000b1";

/// `of` forms no cycle; a material of only its constituents has at least two (review of K2b, S8, S9).
#[test]
fn no_cycle_through_of_and_no_material_of_nothing() {
    let schemas = Schemas::new();
    let cycle = with_building(|b| {
        add(b, bar(BAR, REBAR));
        component(b, COLUMN)["of"] = json!(BAR);
    });
    assert!(has(&check(&cycle, &schemas).errors, "`of` forms a cycle"), "{:?}", check(&cycle, &schemas).errors);
    let chain = with_building(|b| {
        add(b, bar(BAR, REBAR));
        component(b, COLUMN)["of"] = json!(SOUTH);
    });
    assert!(check(&chain, &schemas).errors.is_empty(), "{:?}", check(&chain, &schemas).errors);
    for constituents in [json!([]), json!([{"material": {"name": "Beton"}}])] {
        let bare = with_building(move |b| {
            let m = &mut component(b, COLUMN)["material"];
            m["constituentsOnly"] = json!(true);
            m["constituents"] = constituents;
        });
        assert!(!check(&bare, &schemas).errors.is_empty());
    }
}
