// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The inventory beyond layered items (building.json `component`, `installed`, an item's `solid`; common.json
//! `constituent`), checked as any reader can check it, on the example office and changes made to it: what is an error,
//! what is a note, whether a kept solid counts, and where an amount of a material comes from.

use bzf::inventory::{self, Amount, Inventory, Kept};
use bzf::project::{Tree, check, documents, read_folder};
use bzf::schemas::Schemas;
use serde_json::{Value, json};
use std::path::Path;

const BUILDING: &str = "Daten/buildings/019a5e03-0000-7000-8000-000000000002.json";
const IMPORT: &str = "Daten/imports/019a5e03-0000-7000-8000-000000000086.json";
const SOUTH: &str = "019a5e03-0000-7000-8000-00000000000a";
const GROUND: &str = "019a5e03-0000-7000-8000-000000000014";
const COLUMN: &str = "019a5e03-0000-7000-8000-000000000070";
const FOOTING: &str = "019a5e03-0000-7000-8000-000000000072";
const STAIR: &str = "019a5e03-0000-7000-8000-000000000074";
const DELIVERY: &str = "019a5e03-0000-7000-8000-000000000085";
const OTHER: &str = "019a5e03-0000-7000-8000-0000000000ff";
const REBAR: &str = "Betonstahl B500B";
const CONCRETE: &str = "Stahlbeton C30/37";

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

fn kept(tree: &Tree, id: &str) -> Option<Kept> {
    with_inventory(tree, |inv| inv.kept(&inv.item(id).unwrap()))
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

/// The south wall named its kept solid, in the building and in its import alike, with `change` made to the building.
fn south_kept(change: impl FnOnce(&mut Value)) -> Tree {
    let tree = with_building(|b| {
        ground_storey(b)["walls"][0]["solid"] = json!(SOUTH);
        change(b);
    });
    with_import(tree, |i| {
        i["solids"][SOUTH] = json!({"faces": []});
        i["buildings"][0]["parts"][0]["storeys"][0]["walls"][0]["solid"] = json!(SOUTH);
    })
}

/// Whether a kept solid counts: every case of the rule.
#[test]
fn a_kept_solid_counts_while_its_item_and_what_shapes_it_are_as_imported() {
    assert_eq!(kept(&office(), GROUND), Some(Kept::Valid));
    assert_eq!(kept(&office(), STAIR), Some(Kept::Valid));
    assert_eq!(kept(&office(), COLUMN), None);
    let tree = with_building(|b| ground_storey(b)["slabs"][0]["holes"] = json!([[[100, 100], [100, 200], [200, 200]]]));
    assert_eq!(kept(&tree, GROUND), Some(Kept::Changed(vec!["holes"])));
    let tree = with_building(|b| b["constructions"][2]["layers"][1]["thickness"] = json!(0.2));
    assert_eq!(kept(&tree, GROUND), Some(Kept::Changed(vec!["construction"])));
    let tree = with_building(|b| {
        component(b, STAIR)["body"] =
            json!({"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1})
    });
    assert_eq!(kept(&tree, STAIR), Some(Kept::Changed(vec!["body"])));
    let tree = with_building(|b| component(b, STAIR)["solid"] = json!(OTHER));
    assert_eq!(kept(&tree, STAIR), Some(Kept::NotInImport));
    let tree = with_building(|b| {
        component(b, STAIR)["source"].as_object_mut().unwrap().remove("planState");
    });
    assert_eq!(kept(&tree, STAIR), Some(Kept::NoPlanState));
    let mut tree = office();
    tree.remove(IMPORT);
    assert_eq!(kept(&tree, STAIR), Some(Kept::NoImport));
    let tree = with_import(office(), |i| {
        i["buildings"][0]["parts"][0]["storeys"][0]["components"].as_array_mut().unwrap().retain(|c| c["id"] != STAIR)
    });
    assert_eq!(kept(&tree, STAIR), Some(Kept::NotImported));

    // What shapes a wall's stored solid from outside it: its openings, its storey where it has no bottom and top of
    // its own.
    assert_eq!(kept(&south_kept(|_| {}), SOUTH), Some(Kept::Valid));
    let window = |b: &mut Value| {
        let openings = ground_storey(b)["openings"].as_array_mut().unwrap();
        openings.push(json!({"id": OTHER, "host": SOUTH, "offset": 12000, "sill": 900, "width": 1200, "height": 1500}));
    };
    assert_eq!(kept(&south_kept(window), SOUTH), Some(Kept::Changed(vec!["openings"])));
    let wider = |b: &mut Value| ground_storey(b)["openings"][0]["width"] = json!(3000);
    assert_eq!(kept(&south_kept(wider), SOUTH), Some(Kept::Changed(vec!["openings"])));
    let raised = |b: &mut Value| ground_storey(b)["height"] = json!(3750);
    assert_eq!(kept(&south_kept(raised), SOUTH), Some(Kept::Changed(vec!["storey"])));
    let own = |b: &mut Value| {
        ground_storey(b)["height"] = json!(3750);
        ground_storey(b)["walls"][0]["bottom"] = json!(0);
        ground_storey(b)["walls"][0]["top"] = json!(3500);
    };
    assert_eq!(kept(&south_kept(own), SOUTH), Some(Kept::Changed(vec!["bottom", "top"])));
}

/// What shapes a roof plate's and a wall-between-parts' stored solid: its roof openings and dormers, its partner's
/// openings.
#[test]
fn a_kept_solid_follows_what_cuts_it_from_outside() {
    let plate = "019a5e03-0000-7000-8000-0000000000e1";
    let roof = json!({"id": plate, "solid": plate,
        "source": {"kind": "ifc", "planState": "019a5e03-0000-7000-8000-000000000011"},
        "plate": {"plane": {"points": [[0, 0, 3500], [20000, 0, 3500], [0, 12000, 3500]]},
                  "outline": [[0, 0], [20000, 0], [20000, 12000], [0, 12000]], "thickness": 200}});
    let with_roof = |extra: Value| {
        let roof = roof.clone();
        let tree = with_building(|b| {
            b["parts"][0]["roofs"] = json!([roof]);
            for (k, v) in extra.as_object().unwrap() {
                b["parts"][0][k] = v.clone();
            }
        });
        let roof = roof.clone();
        with_import(tree, move |i| {
            i["solids"][plate] = json!({"faces": []});
            i["buildings"][0]["parts"][0]["roofs"] = json!([roof]);
        })
    };
    assert_eq!(kept(&with_roof(json!({})), plate), Some(Kept::Valid));
    let window =
        json!({"roofOpenings": [{"id": OTHER, "host": plate, "at": [5000, 5000], "width": 780, "height": 1180}]});
    assert_eq!(kept(&with_roof(window), plate), Some(Kept::Changed(vec!["roof openings"])));
    let dormer = json!({"dormers": [{"id": OTHER, "host": plate, "kind": "flat", "eaves": 5500,
        "outline": [[1000, 1000], [3000, 1000], [3000, 3000], [1000, 3000]]}]});
    assert_eq!(kept(&with_roof(dormer), plate), Some(Kept::Changed(vec!["dormers"])));

    // A wall between parts: its partner's openings cut it too.
    let partner = "019a5e03-0000-7000-8000-0000000000e2";
    let pair = |door: bool| {
        let tree = with_building(|b| {
            ground_storey(b)["walls"][0]["between"] = json!(partner);
            ground_storey(b)["walls"][0]["solid"] = json!(SOUTH);
            let mut other = json!({"id": "019a5e03-0000-7000-8000-0000000000e3", "storeys": [{"id": "019a5e03-0000-7000-8000-0000000000e4",
                "level": 0, "height": 3500, "walls": [{"id": partner, "line": [[20000, 0], [0, 0]], "between": SOUTH}]}]});
            if door {
                other["storeys"][0]["openings"] =
                    json!([{"id": OTHER, "host": partner, "offset": 1000, "width": 1000, "height": 2100}]);
            }
            b["parts"].as_array_mut().unwrap().push(other);
        });
        with_import(tree, |i| {
            i["solids"][SOUTH] = json!({"faces": []});
            let b = &mut i["buildings"][0];
            b["parts"][0]["storeys"][0]["walls"][0]["between"] = json!(partner);
            b["parts"][0]["storeys"][0]["walls"][0]["solid"] = json!(SOUTH);
            b["parts"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000e3",
                "storeys": [{"id": "019a5e03-0000-7000-8000-0000000000e4", "level": 0, "height": 3500,
                    "walls": [{"id": partner, "line": [[20000, 0], [0, 0]], "between": SOUTH}]}]}));
        })
    };
    assert_eq!(kept(&pair(false), SOUTH), Some(Kept::Valid));
    assert_eq!(kept(&pair(true), SOUTH), Some(Kept::Changed(vec!["partner's openings"])));
}

/// Where an amount of a material in an item comes from: delivered, then geometry, then stated, then assumed; for a
/// constituent delivered, then the stated ratio, then assumed. Every case of the rule.
#[test]
fn an_amount_comes_from_one_source_the_first_that_applies() {
    let office = office();
    // Delivered: the delivery notes cover the ground slab and every footing, whether or not they state the material.
    assert_eq!(amount(&office, GROUND, REBAR), Amount::Delivered(DELIVERY.into()));
    assert_eq!(amount(&office, FOOTING, REBAR), Amount::Delivered(DELIVERY.into()));
    // Geometry: a component's body, a kept solid, the layers of a wall, a slab, a roof deck.
    assert_eq!(amount(&office, COLUMN, CONCRETE), Amount::Geometry);
    assert_eq!(amount(&office, STAIR, CONCRETE), Amount::Geometry);
    assert_eq!(amount(&office, SOUTH, CONCRETE), Amount::Geometry);
    assert_eq!(amount(&office, GROUND, "XPS 035"), Amount::Geometry);
    assert_eq!(amount(&office, "019a5e03-0000-7000-8000-000000000015", "Bitumenbahn"), Amount::Geometry);
    assert_eq!(amount(&office, FOOTING, "Stahlbeton C25/30"), Amount::Geometry);
    // The ratio the structural calculation states for the columns' concrete.
    assert_eq!(amount(&office, COLUMN, REBAR), Amount::Ratio);
    // Nobody stated the walls' reinforcement: the method's assumption, listed. A material the item does not hold.
    assert_eq!(amount(&office, SOUTH, REBAR), Amount::Open);
    assert_eq!(amount(&office, SOUTH, "Kupfer"), Amount::Open);
    // Without its import the stair's kept solid cannot be read: its stated quantity; without that, nothing.
    let mut tree = office.clone();
    tree.remove(IMPORT);
    assert_eq!(amount(&tree, STAIR, CONCRETE), Amount::Stated);
    let mut doc: Value = serde_json::from_slice(&tree[BUILDING]).unwrap();
    component(&mut doc, STAIR).as_object_mut().unwrap().remove("quantities");
    tree.insert(BUILDING.into(), serde_json::to_vec(&doc).unwrap());
    assert_eq!(amount(&tree, STAIR, CONCRETE), Amount::Open);
    // A ratio needs the item's own volume of its main material: stated is enough, nothing or a delivery is not.
    let stated_ratio = |quantities: bool, deliver: bool| {
        let mut tree = with_building(|b| {
            let stair = component(b, STAIR);
            stair["material"]["constituents"] = json!([{"material": {"name": REBAR}, "massPerVolume": 120}]);
            if !quantities {
                stair.as_object_mut().unwrap().remove("quantities");
            }
            if deliver {
                b["installed"].as_array_mut().unwrap().push(json!({"id": OTHER, "material": {"name": CONCRETE},
                    "amount": 2, "unit": "m3", "covers": {"items": [STAIR]}}));
            }
        });
        tree.remove(IMPORT);
        amount(&tree, STAIR, REBAR)
    };
    assert_eq!(stated_ratio(true, false), Amount::Ratio);
    assert_eq!(stated_ratio(false, false), Amount::Open);
    assert_eq!(stated_ratio(true, true), Amount::Open);
    // A fraction needs the main material's density.
    let fraction = |density: bool| {
        let tree = with_building(|b| {
            let column = component(b, COLUMN);
            column["material"]["constituents"] = json!([{"material": {"name": REBAR}, "massFraction": 0.06}]);
            if !density {
                column["material"].as_object_mut().unwrap().remove("density");
            }
        });
        amount(&tree, COLUMN, REBAR)
    };
    assert_eq!(fraction(true), Amount::Ratio);
    assert_eq!(fraction(false), Amount::Open);
    // Two deliveries of one material for one item: neither counts.
    let tree = with_building(|b| {
        let mut second = b["installed"][0].clone();
        second["id"] = json!(OTHER);
        b["installed"].as_array_mut().unwrap().push(second);
    });
    assert_eq!(amount(&tree, GROUND, REBAR), Amount::Twice(vec![DELIVERY.into(), OTHER.into()]));
    // A delivery of another material leaves this one's source as it was.
    let tree = with_building(|b| b["installed"][0]["material"]["name"] = json!("Betonstahl B500A"));
    assert_eq!(amount(&tree, GROUND, REBAR), Amount::Open);
}

/// An item made of elements with plates is its plates: it holds no amount of its own, and a delivery for it covers its
/// elements. An element without a plate is counted in its owner's layer.
#[test]
fn an_item_made_of_elements_is_counted_once_by_its_elements() {
    const WALL: &str = "019a5e03-0000-7000-8000-0000000000e5";
    let (e1, e2) = ("019a5e03-0000-7000-8000-0000000000e6", "019a5e03-0000-7000-8000-0000000000e7");
    let timber = |plates: bool, deliver: bool| {
        with_building(|b| {
            b["constructions"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000e8", "layers": [
                {"material": {"name": "Holzfaser"}, "thickness": 0.06}, {"material": {"name": "KVH"}, "thickness": 0.16}]}));
            ground_storey(b)["walls"].as_array_mut().unwrap().push(json!({"id": WALL, "line": [[0, 0], [0, -4000]],
                "construction": "019a5e03-0000-7000-8000-0000000000e8", "elements": [e1, e2]}));
            let plate = json!({"plane": {"points": [[0, 0, 0], [0, -4000, 0], [0, 0, 1]]}, "outline": [[0, 0], [4000, 0], [4000, 3000], [0, 3000]], "thickness": 60});
            let element = |id: &str, layer: u64| {
                let mut e = json!({"id": id, "of": WALL, "layer": layer});
                if plates {
                    e["plate"] = plate.clone();
                }
                e
            };
            ground_storey(b)["elements"] = json!([element(e1, 0), element(e2, 1)]);
            if deliver {
                b["installed"].as_array_mut().unwrap().push(json!({"id": OTHER, "material": {"name": "KVH"},
                    "amount": 0.6, "unit": "m3", "covers": {"items": [WALL]}}));
            }
        })
    };
    let tree = timber(true, false);
    assert_eq!(amount(&tree, WALL, "KVH"), Amount::Elsewhere);
    assert_eq!(amount(&tree, e2, "KVH"), Amount::Geometry);
    assert_eq!(amount(&tree, e1, "Holzfaser"), Amount::Geometry);
    assert_eq!(amount(&tree, e1, "KVH"), Amount::Open);
    let tree = timber(true, true);
    assert_eq!(amount(&tree, WALL, "KVH"), Amount::Elsewhere);
    assert_eq!(amount(&tree, e2, "KVH"), Amount::Delivered(OTHER.into()));
    assert_eq!(amount(&tree, e1, "Holzfaser"), Amount::Geometry);
    let tree = timber(false, false);
    assert_eq!(amount(&tree, WALL, "KVH"), Amount::Geometry);
    assert_eq!(amount(&tree, e2, "KVH"), Amount::Elsewhere);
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

/// A component of kind `reinforcement` of the column, of `material`, with a stated mass and no body.
fn bar(id: &str, material: &str) -> Value {
    json!({"id": id, "label": "Bewehrung S1", "kind": "reinforcement", "of": COLUMN, "material": {"name": material},
        "quantities": [{"quantity": "mass", "value": 48.5, "unit": "kg"}]})
}

/// Reinforcement modelled as components of the item it lies in: they are its reinforcement, counted as components,
/// and the item's constituent of the same steel is shown beside them, never counted as well; a delivery for the item
/// covers them. Every case of the second source of a constituent, and of reinforcement stated, modelled, both or
/// neither (building.json `installed`).
#[test]
fn reinforcement_modelled_and_stated_is_counted_once() {
    const BAR: &str = "019a5e03-0000-7000-8000-0000000000b1";
    let schemas = Schemas::new();
    let with_bar = |material: &'static str| {
        with_building(move |b| ground_storey(b)["components"].as_array_mut().unwrap().push(bar(BAR, material)))
    };
    // Valid: a component of a component.
    let tree = with_bar(REBAR);
    assert!(check(&tree, &schemas).errors.is_empty(), "{:?}", check(&tree, &schemas).errors);
    // Stated only: the column's ratio (the office as it is).
    assert_eq!(amount(&office(), COLUMN, REBAR), Amount::Ratio);
    // Both: the modelled bars count, the ratio is shown beside; the bar by its stated mass.
    assert_eq!(amount(&tree, COLUMN, REBAR), Amount::Modelled(vec![BAR.into()]));
    assert_eq!(amount(&tree, BAR, REBAR), Amount::Stated);
    // Bars of another steel are not this constituent: both count, each in its own row.
    let other = with_bar("Betonstahl B500A");
    assert_eq!(amount(&other, COLUMN, REBAR), Amount::Ratio);
    assert_eq!(amount(&other, BAR, "Betonstahl B500A"), Amount::Stated);
    // Modelled only: the column states no constituent, it holds no steel of its own; the bar counts.
    let modelled = with_building(|b| {
        component(b, COLUMN)["material"].as_object_mut().unwrap().remove("constituents");
        ground_storey(b)["components"].as_array_mut().unwrap().push(bar(BAR, REBAR));
    });
    assert_eq!(amount(&modelled, COLUMN, REBAR), Amount::Open);
    assert_eq!(amount(&modelled, BAR, REBAR), Amount::Stated);
    // Delivered for the column: its bars are covered by the same entry, counted once with it.
    let delivered = with_building(|b| {
        ground_storey(b)["components"].as_array_mut().unwrap().push(bar(BAR, REBAR));
        b["installed"][0]["covers"] = json!({"items": [COLUMN]});
    });
    assert_eq!(amount(&delivered, COLUMN, REBAR), Amount::Delivered(DELIVERY.into()));
    assert_eq!(amount(&delivered, BAR, REBAR), Amount::Delivered(DELIVERY.into()));
}

/// A material that is only its constituents: its own name is no material of the item, each constituent counts as one,
/// by a share that gives a mass; a share of no stated basis, and none, give none (the method's assumption).
#[test]
fn a_material_of_constituents_only_has_no_amount_of_its_own() {
    let schemas = Schemas::new();
    let mixed = |constituents: Value| {
        with_building(move |b| {
            let m = &mut component(b, COLUMN)["material"];
            m["constituentsOnly"] = json!(true);
            m["constituents"] = constituents;
        })
    };
    let tree = mixed(json!([
        {"material": {"name": "Beton C30/37"}, "fraction": 0.97},
        {"material": {"name": REBAR}, "massPerVolume": 160},
        {"material": {"name": "Stahlfasern"}}
    ]));
    assert!(check(&tree, &schemas).errors.is_empty(), "{:?}", check(&tree, &schemas).errors);
    assert_eq!(amount(&tree, COLUMN, CONCRETE), Amount::Open, "the whole's name is no material of the column");
    assert_eq!(amount(&tree, COLUMN, "Beton C30/37"), Amount::Open, "a fraction of no stated basis");
    assert_eq!(amount(&tree, COLUMN, "Stahlfasern"), Amount::Open, "no share stated");
    assert_eq!(amount(&tree, COLUMN, REBAR), Amount::Ratio);
    // A material with the flag but no constituents is invalid against the schema.
    let bare = with_building(|b| {
        let m = &mut component(b, COLUMN)["material"];
        m["constituentsOnly"] = json!(true);
        m.as_object_mut().unwrap().remove("constituents");
    });
    assert!(!check(&bare, &schemas).errors.is_empty());
}
