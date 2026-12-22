// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The rule of the inventory beyond layered items (building.json `component`, `installed`, an item's `solid`;
//! common.json `constituent`), asked directly, on the example office and changes made to it: whether a kept solid
//! counts, where an amount of a material comes from, and what is a note. What `bzf check` reports of it is tested with
//! the check (tools/bzf/tests/inventory.rs).

use bzf_inventory::{self as inventory, Amount, Inventory, Kept};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// A project's JSON documents under `Daten/`, by their paths there.
type Docs = BTreeMap<String, Value>;

const BUILDING: &str = "buildings/019a5e03-0000-7000-8000-000000000002.json";
const IMPORT: &str = "imports/019a5e03-0000-7000-8000-000000000086.json";
const SOUTH: &str = "019a5e03-0000-7000-8000-00000000000a";
const GROUND: &str = "019a5e03-0000-7000-8000-000000000014";
const COLUMN: &str = "019a5e03-0000-7000-8000-000000000070";
const FOOTING: &str = "019a5e03-0000-7000-8000-000000000072";
const STAIR: &str = "019a5e03-0000-7000-8000-000000000074";
const DELIVERY: &str = "019a5e03-0000-7000-8000-000000000085";
const OTHER: &str = "019a5e03-0000-7000-8000-0000000000ff";
const REBAR: &str = "Betonstahl B500B";
const CONCRETE: &str = "Stahlbeton C30/37";

/// The example office's documents.
fn office() -> Docs {
    fn walk(dir: &Path, prefix: &str, docs: &mut Docs) {
        for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if entry.file_type().unwrap().is_dir() {
                walk(&entry.path(), &format!("{prefix}{name}/"), docs);
            } else if let Ok(doc) = serde_json::from_slice(&fs::read(entry.path()).unwrap()) {
                docs.insert(format!("{prefix}{name}"), doc);
            }
        }
    }
    let mut docs = Docs::new();
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/buero-am-kanal/Daten"), "", &mut docs);
    docs
}

/// The office with its building changed by `change`.
fn with_building(change: impl FnOnce(&mut Value)) -> Docs {
    let mut docs = office();
    change(docs.get_mut(BUILDING).unwrap());
    docs
}

fn ground_storey(b: &mut Value) -> &mut Value {
    &mut b["parts"][0]["storeys"][0]
}

/// The component `id` of the ground storey.
fn component<'a>(b: &'a mut Value, id: &str) -> &'a mut Value {
    let list = ground_storey(b)["components"].as_array_mut().unwrap();
    list.iter_mut().find(|c| c["id"] == id).unwrap()
}

/// What `f` makes of the office's building in `tree`, indexed.
fn with_inventory<T>(docs: &Docs, f: impl FnOnce(&Inventory) -> T) -> T {
    let b = docs[BUILDING].clone();
    f(&Inventory::new(docs, &b))
}

fn kept(tree: &Docs, id: &str) -> Option<Kept> {
    with_inventory(tree, |inv| inv.kept(&inv.item(id).unwrap()))
}

fn amount(tree: &Docs, id: &str, material: &str) -> Amount {
    with_inventory(tree, |inv| inv.amount(&inv.item(id).unwrap(), material))
}

/// The office's import changed by `change`.
fn with_import(docs: Docs, change: impl FnOnce(&mut Value)) -> Docs {
    let mut docs = docs;
    change(docs.get_mut(IMPORT).unwrap());
    docs
}

/// The south wall named its kept solid, in the building and in its import alike, with `change` made to the building.
fn south_kept(change: impl FnOnce(&mut Value)) -> Docs {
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

    // A wall under a roof that reaches below its top: the roof cuts it. One whose roof lies on top is not cut.
    let under = |eaves: i64, theirs: i64| {
        let gable = |eaves: i64| {
            json!({"kind": "gable", "rect": {"x": [0, 20000], "y": [0, 12000]}, "ridge": "x", "eaves": eaves,
                "top": 8000})
        };
        let tree = south_kept(|b| b["parts"][0]["roof"] = gable(eaves));
        with_import(tree, |i| i["buildings"][0]["parts"][0]["roof"] = gable(theirs))
    };
    assert_eq!(kept(&under(2500, 2500), SOUTH), Some(Kept::Valid));
    assert_eq!(kept(&under(2500, 3000), SOUTH), Some(Kept::Changed(vec!["roof"])));
    assert_eq!(kept(&under(9000, 9500), SOUTH), Some(Kept::Valid));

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
    component(tree.get_mut(BUILDING).unwrap(), STAIR).as_object_mut().unwrap().remove("quantities");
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

/// The names of the main materials of the item `id`, in the order the building gives them.
fn materials(docs: &Docs, id: &str) -> Vec<String> {
    with_inventory(docs, |inv| {
        let item = inv.item(id).unwrap();
        inv.materials(&item).iter().map(|m| m["name"].as_str().unwrap().to_string()).collect()
    })
}

/// The materials an item holds, which a program asks the source of: a component's own, a wall's layers, an element's
/// one layer of its owner, none for an opening or a system.
#[test]
fn an_item_holds_its_materials_by_its_own_fields_or_its_owners() {
    let office = office();
    assert_eq!(materials(&office, COLUMN), [CONCRETE]);
    assert_eq!(materials(&office, GROUND), ["XPS 035", CONCRETE]);
    let window = office[BUILDING]["parts"][0]["storeys"][0]["openings"][0]["id"].as_str().unwrap();
    assert!(materials(&office, window).is_empty());
    assert!(materials(&office, "019a5e03-0000-7000-8000-000000000083").is_empty(), "the heat pump");
    const WALL: &str = "019a5e03-0000-7000-8000-0000000000e5";
    let e2 = "019a5e03-0000-7000-8000-0000000000e7";
    let timber = with_building(|b| {
        b["constructions"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000e8", "layers": [
            {"material": {"name": "Holzfaser"}, "thickness": 0.06}, {"material": {"name": "KVH"}, "thickness": 0.16}]}));
        ground_storey(b)["walls"].as_array_mut().unwrap().push(json!({"id": WALL, "line": [[0, 0], [0, -4000]],
            "construction": "019a5e03-0000-7000-8000-0000000000e8", "elements": [e2]}));
        ground_storey(b)["elements"] = json!([{"id": e2, "of": WALL, "layer": 1}]);
    });
    assert_eq!(materials(&timber, WALL), ["Holzfaser", "KVH"]);
    assert_eq!(materials(&timber, e2), ["KVH"]);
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

/// The column's concrete states `constituents` (none for `Null`).
fn column_states(b: &mut Value, constituents: Value) {
    let m = component(b, COLUMN)["material"].as_object_mut().unwrap();
    match constituents {
        Value::Null => _ = m.remove("constituents"),
        c => _ = m.insert("constituents".into(), c),
    }
}

fn reinforcement(tree: &Docs, id: &str) -> Amount {
    with_inventory(tree, |inv| inv.reinforcement(&inv.item(id).unwrap()))
}

const BAR: &str = "019a5e03-0000-7000-8000-0000000000b1";
const BAR2: &str = "019a5e03-0000-7000-8000-0000000000b2";

/// What an inventory takes for the steel of a concrete item, one case for each row of the review's table (review of
/// K2b, M1, M2, S7; the lead's rulings 1, 2, 4): reinforcement is matched by its role, not its name; an item with
/// modelled reinforcement assumes none; a share of no stated basis is a case of its own.
#[test]
fn what_an_inventory_takes_for_steel_in_each_case() {
    let ratio = || json!([{"material": {"name": "B500"}, "massPerVolume": 150, "role": "reinforcement"}]);
    // Neither stated: the method's assumption, for the material and for the item's reinforcement.
    let neither = with_building(|b| column_states(b, Value::Null));
    assert_eq!(reinforcement(&neither, COLUMN), Amount::Open);
    // A ratio by mass per volume.
    let stated = with_building(|b| column_states(b, ratio()));
    assert_eq!(amount(&stated, COLUMN, "B500"), Amount::Ratio);
    assert_eq!(reinforcement(&stated, COLUMN), Amount::Ratio);
    // A ratio of no stated basis: its own case, apart from open.
    let bare = with_building(|b| {
        column_states(b, json!([{"material": {"name": "Bewehrung"}, "fraction": 0.015, "role": "reinforcement"}]))
    });
    assert_eq!(amount(&bare, COLUMN, "Bewehrung"), Amount::Fraction);
    assert_eq!(reinforcement(&bare, COLUMN), Amount::Fraction);
    // A constituent without a share stays open.
    let none = with_building(|b| column_states(b, json!([{"material": {"name": "Stahlfasern"}}])));
    assert_eq!(amount(&none, COLUMN, "Stahlfasern"), Amount::Open);
    // Bars only: the item's reinforcement is modelled, none assumed (M1); the bar by its stated mass.
    let bars = with_building(|b| {
        column_states(b, Value::Null);
        add(b, bar(BAR, REBAR));
    });
    assert_eq!(reinforcement(&bars, COLUMN), Amount::Modelled(vec![BAR.into()]));
    assert_eq!(amount(&bars, BAR, REBAR), Amount::Stated);
    // Both, bars of the ratio's name, of other names, of several steels, nameless: the bars, whatever the names (M2).
    for (first, second) in [("B500", "B500"), (REBAR, REBAR), ("Betonstahl B500A", REBAR), ("", "")] {
        let both = with_building(|b| {
            column_states(b, ratio());
            add(b, bar(BAR, first));
            add(b, bar(BAR2, second));
        });
        let modelled = Amount::Modelled(vec![BAR.into(), BAR2.into()]);
        assert_eq!(amount(&both, COLUMN, "B500"), modelled, "{first} {second}");
        assert_eq!(reinforcement(&both, COLUMN), modelled);
    }
    // A constituent without the role is no reinforcement: bars beside it do not replace it.
    let fibres = with_building(|b| {
        column_states(b, json!([{"material": {"name": "Stahlfasern"}, "massPerVolume": 30}]));
        add(b, bar(BAR, REBAR));
    });
    assert_eq!(amount(&fibres, COLUMN, "Stahlfasern"), Amount::Ratio);
    // A delivery of the role covering the column: its bars too, whatever their names (S7); the ratio is covered too.
    let delivered = with_building(|b| {
        column_states(b, ratio());
        add(b, bar(BAR, "B500B"));
        b["installed"][0]["covers"] = json!({"items": [COLUMN]});
        b["installed"][0]["role"] = json!("reinforcement");
    });
    assert_eq!(amount(&delivered, BAR, "B500B"), Amount::Delivered(DELIVERY.into()));
    assert_eq!(amount(&delivered, COLUMN, "B500"), Amount::Delivered(DELIVERY.into()));
    assert_eq!(reinforcement(&delivered, COLUMN), Amount::Delivered(DELIVERY.into()));
    // Without the role a delivery goes by name: a bar of another name is not covered (it counts by its own sources).
    let by_name = with_building(|b| {
        column_states(b, Value::Null);
        add(b, bar(BAR, "B500B"));
        b["installed"][0]["covers"] = json!({"items": [COLUMN]});
    });
    assert_eq!(amount(&by_name, BAR, "B500B"), Amount::Stated);
    // Bars of a column that is of a wall; a delivery covering the wall covers the wall's bars, not the column's.
    let nested = with_building(|b| {
        component(b, COLUMN)["of"] = json!(SOUTH);
        column_states(b, ratio());
        add(b, bar(BAR, REBAR));
        add(b, bar_of(BAR2, SOUTH, REBAR));
        b["installed"][0]["covers"] = json!({"items": [SOUTH]});
        b["installed"][0]["role"] = json!("reinforcement");
    });
    assert_eq!(reinforcement(&nested, COLUMN), Amount::Modelled(vec![BAR.into()]));
    assert_eq!(amount(&nested, BAR, REBAR), Amount::Stated);
    assert_eq!(amount(&nested, BAR2, REBAR), Amount::Delivered(DELIVERY.into()));
    // Bars related to nothing: the item's ratio counts as stated; the format cannot know they are its bars.
    let loose = with_building(|b| {
        column_states(b, ratio());
        let mut c = bar(BAR, REBAR);
        c.as_object_mut().unwrap().remove("of");
        add(b, c);
    });
    assert_eq!(amount(&loose, COLUMN, "B500"), Amount::Ratio);
    // A layered wall with bars: modelled, with or without a ratio in its layer.
    let wall = with_building(|b| add(b, bar_of(BAR, SOUTH, REBAR)));
    assert_eq!(reinforcement(&wall, SOUTH), Amount::Modelled(vec![BAR.into()]));
    // A constituent set of concrete and steel, no main material: both of no stated basis; with bars, the steel modelled.
    let set = |bars: bool| {
        with_building(move |b| {
            let m = &mut component(b, COLUMN)["material"];
            m["constituentsOnly"] = json!(true);
            m["constituents"] = json!([{"material": {"name": "Beton C30/37"}, "fraction": 0.97},
                {"material": {"name": REBAR}, "fraction": 0.03, "role": "reinforcement"}]);
            if bars {
                add(b, bar(BAR, REBAR));
            }
        })
    };
    assert_eq!(amount(&set(false), COLUMN, "Beton C30/37"), Amount::Fraction);
    assert_eq!(amount(&set(false), COLUMN, REBAR), Amount::Fraction);
    assert_eq!(amount(&set(false), COLUMN, CONCRETE), Amount::Open, "the whole's name is no material");
    assert_eq!(amount(&set(true), COLUMN, REBAR), Amount::Modelled(vec![BAR.into()]));
    assert_eq!(amount(&set(true), COLUMN, "Beton C30/37"), Amount::Fraction);
}

/// An item whose reinforcement is taken as modelled is listed, with the count and the mass (ruling 4).
#[test]
fn an_item_of_modelled_reinforcement_is_listed() {
    let tree = with_building(|b| {
        add(b, bar(BAR, REBAR));
        add(b, bar(BAR2, ""));
    });
    let notes = inventory::notes(&tree);
    let said =
        format!("component {COLUMN}: its reinforcement is taken as modelled: 2 component(s), 97.0 kg stated; no");
    assert!(notes.iter().any(|n| n.contains(&said)), "{notes:?}");
    // A bar without a stated mass is said.
    let tree = with_building(|b| {
        let mut c = bar(BAR, REBAR);
        c.as_object_mut().unwrap().remove("quantities");
        add(b, c);
    });
    let notes = inventory::notes(&tree);
    assert!(notes.iter().any(|n| n.contains("1 component(s), 0.0 kg stated, 1 without a stated mass")), "{notes:?}");
}

/// An opening is counted as a whole by its area and its count, one: in a wall, in a roof, in a dormer's wall; never by
/// a material, which it does not hold. A material an installed entry covers in it is asked as in any item.
#[test]
fn an_opening_is_counted_whole_by_its_area() {
    let office = office();
    let opening = &office[BUILDING]["parts"][0]["storeys"][0]["openings"][0];
    let (width, height) = (opening["width"].as_f64().unwrap(), opening["height"].as_f64().unwrap());
    let area = |docs: &Docs, id: &str| with_inventory(docs, |inv| inventory::area(&inv.item(id).unwrap()));
    let window = opening["id"].as_str().unwrap();
    assert_eq!(area(&office, window), Some(width * height / 1e6));
    assert_eq!(amount(&office, window, CONCRETE), Amount::Open, "an opening holds no material");
    assert_eq!(area(&office, COLUMN), None, "no opening");
    // One with an outline has the outline's area: a triangle fills half its box.
    let gable = with_building(|b| {
        let openings = ground_storey(b)["openings"].as_array_mut().unwrap();
        let opening = openings.iter_mut().find(|o| o["id"] == window).unwrap();
        opening["outline"] = json!([[0, 0], [width as i64, 0], [0, height as i64]]);
    });
    assert_eq!(area(&gable, window), Some(width * height / 2e6));
    let shut = with_building(|b| ground_storey(b)["openings"][0]["width"] = json!(0));
    assert_eq!(area(&shut, window), None, "no width: what the method assumes");

    // A roof window and a dormer's window are items too, each by its own width and height.
    let (roof_window, dormer_window) = ("019a5e03-0000-7000-8000-0000000000f1", "019a5e03-0000-7000-8000-0000000000f2");
    let roofs = |b: &mut Value| {
        b["parts"][0]["roofOpenings"] = json!([{"id": roof_window, "at": [5000, 5000], "width": 780, "height": 1180}]);
        b["parts"][0]["dormers"] = json!([{"id": OTHER, "kind": "flat", "eaves": 7000,
            "outline": [[13000, 1000], [15000, 1000], [15000, 3000], [13000, 3000]],
            "openings": [{"id": dormer_window, "side": "front", "offset": 200, "bottom": 300, "width": 1000, "height": 1200}]}]);
    };
    let tree = with_building(roofs);
    assert!((area(&tree, roof_window).unwrap() - 0.9204).abs() < 1e-12);
    assert!((area(&tree, dormer_window).unwrap() - 1.2).abs() < 1e-12);
    assert_eq!(area(&tree, OTHER), None, "the dormer is no opening");

    // A delivery of the roof window's glass covers it, as any item: the glass is delivered, the window's area stays.
    let tree = with_building(|b| {
        roofs(b);
        b["installed"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000f3",
            "material": {"name": "Isolierglas"}, "amount": 0.9, "unit": "m2", "covers": {"items": [roof_window]}}));
    });
    assert!(inventory::contradictions(&tree).is_empty(), "{:?}", inventory::contradictions(&tree));
    assert_eq!(
        amount(&tree, roof_window, "Isolierglas"),
        Amount::Delivered("019a5e03-0000-7000-8000-0000000000f3".into())
    );
    assert!(area(&tree, roof_window).is_some());
}

/// Two entries of the role `reinforcement` covering one item are two deliveries of its reinforcement, whatever their
/// names: an error, said once, as `reinforcement` says neither counts.
#[test]
fn two_deliveries_of_reinforcement_are_an_error_whatever_their_names() {
    let two = |name: &'static str| {
        with_building(move |b| {
            b["installed"][0]["role"] = json!("reinforcement");
            let mut second = b["installed"][0].clone();
            second["id"] = json!(OTHER);
            second["material"]["name"] = json!(name);
            b["installed"].as_array_mut().unwrap().push(second);
        })
    };
    let named = two("B500B");
    assert_eq!(reinforcement(&named, GROUND), Amount::Twice(vec![DELIVERY.into(), OTHER.into()]));
    let found = inventory::contradictions(&named);
    let said = format!("slab {GROUND}: its reinforcement is covered by 2 installed entries of the role reinforcement");
    assert!(found.iter().any(|f| f.contains(&said)), "{found:?}");
    // Of one name: said once, by its material.
    let found = inventory::contradictions(&two(REBAR));
    assert_eq!(found.iter().filter(|f| f.contains(GROUND)).count(), 1, "{found:?}");
    assert!(found.iter().any(|f| f.contains("installed entries of Betonstahl B500B")), "{found:?}");
}

/// A component whose extrusion has no valid section has no geometry: a quantity its source states counts, else
/// nothing; a stated ratio needs that volume.
#[test]
fn an_extrusion_of_no_valid_section_has_no_geometry() {
    let crossed = |stated: bool| {
        with_building(move |b| {
            let column = component(b, COLUMN);
            column["body"]["profile"] = json!([[0, 0], [300, 300], [300, 0], [0, 300]]);
            if stated {
                column["quantities"] = json!([{"quantity": "netVolume", "value": 1.2, "unit": "m3"}]);
            }
        })
    };
    assert_eq!(amount(&crossed(true), COLUMN, CONCRETE), Amount::Stated);
    assert_eq!(amount(&crossed(true), COLUMN, REBAR), Amount::Ratio);
    assert_eq!(amount(&crossed(false), COLUMN, CONCRETE), Amount::Open);
    assert_eq!(amount(&crossed(false), COLUMN, REBAR), Amount::Open, "a ratio has no volume to apply to");
    assert!(inventory::contradictions(&crossed(false)).iter().any(|f| f.contains("no simple ring")));
}

/// An item only some of whose elements carry plates is still its plates; an element of it without a plate is counted
/// by nothing, its amount open and noted. All plated and none plated stay as they were.
#[test]
fn an_element_without_a_plate_beside_plated_ones_is_open_and_noted() {
    const WALL: &str = "019a5e03-0000-7000-8000-0000000000e5";
    let (e1, e2) = ("019a5e03-0000-7000-8000-0000000000e6", "019a5e03-0000-7000-8000-0000000000e7");
    let wall = |plates: [bool; 2]| {
        with_building(move |b| {
            b["constructions"].as_array_mut().unwrap().push(json!({"id": "019a5e03-0000-7000-8000-0000000000e8", "layers": [
                {"material": {"name": "Holzfaser"}, "thickness": 0.06}, {"material": {"name": "KVH"}, "thickness": 0.16}]}));
            ground_storey(b)["walls"].as_array_mut().unwrap().push(json!({"id": WALL, "line": [[0, 0], [0, -4000]],
                "construction": "019a5e03-0000-7000-8000-0000000000e8", "elements": [e1, e2]}));
            let plate = json!({"plane": {"points": [[0, 0, 0], [0, -4000, 0], [0, 0, 1]]},
                "outline": [[0, 0], [4000, 0], [4000, 3000], [0, 3000]], "thickness": 60});
            let element = |id: &str, layer: u64, plated: bool| {
                let mut e = json!({"id": id, "of": WALL, "layer": layer});
                if plated {
                    e["plate"] = plate.clone();
                }
                e
            };
            ground_storey(b)["elements"] = json!([element(e1, 0, plates[0]), element(e2, 1, plates[1])]);
        })
    };
    let said = format!("wall {WALL}, element {e2}: only some elements carry plates: this element's layer is counted");
    let noted = |docs: &Docs| inventory::notes(docs).iter().any(|n| n.contains(&said));
    let partly = wall([true, false]);
    assert_eq!(amount(&partly, WALL, "KVH"), Amount::Elsewhere);
    assert_eq!(amount(&partly, e1, "Holzfaser"), Amount::Geometry);
    assert_eq!(amount(&partly, e2, "KVH"), Amount::Open);
    assert!(noted(&partly), "{:?}", inventory::notes(&partly));
    let all = wall([true, true]);
    assert_eq!(amount(&all, e2, "KVH"), Amount::Geometry);
    assert!(!noted(&all));
    let none = wall([false, false]);
    assert_eq!(amount(&none, WALL, "KVH"), Amount::Geometry);
    assert_eq!(amount(&none, e2, "KVH"), Amount::Elsewhere);
    assert!(!noted(&none));
}
