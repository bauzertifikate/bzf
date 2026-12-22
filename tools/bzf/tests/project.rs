// SPDX-License-Identifier: Apache-2.0 OR MIT
//! A project checked as any reader can check it: the examples as folders and as one file, what a share holds, when a
//! result is current, and the command-line program from packing to verifying.

use bzf::archive::{self, LIMIT};
use bzf::project::{Sharing, Tree, check, consented, read_folder, share, snapshot};
use bzf::schemas::Schemas;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BALANCE: &str = "Ergebnisse/Energieberatung/Energieausweis/ergebnis.json";
const ROADMAP: &str = "Ergebnisse/Energieberatung/Sanierungsfahrplan/ergebnis.json";
const BUILDING: &str = "Daten/buildings/019a5e00-0000-7000-8000-000000000002.json";

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

fn house() -> Tree {
    read_folder(&examples().join("haus-am-hang")).unwrap()
}

fn json_of(tree: &Tree, path: &str) -> Value {
    serde_json::from_slice(&tree[path]).unwrap()
}

fn put(tree: &mut Tree, path: &str, doc: &Value) {
    tree.insert(path.to_string(), serde_json::to_vec_pretty(doc).unwrap());
}

fn has(notes: &[String], path: &str, what: &str) -> bool {
    notes.iter().any(|note| note.starts_with(path) && note.contains(what))
}

#[test]
fn the_example_projects_are_valid() {
    let schemas = Schemas::new();
    for name in [
        "haus-am-hang",
        "werkstatt-am-bach",
        "anbau-mit-gaube",
        "buero-am-kanal",
        "buero-am-markt",
        "buero-im-angebot",
        "werkstatthalle-am-bach",
        "logistikhalle",
        "reihenhaus-ohne-zeichnung",
    ] {
        let report = check(&read_folder(&examples().join(name)).unwrap(), &schemas);
        assert!(report.errors.is_empty(), "{name}: {:?}", report.errors);
        assert!(report.checked > 1, "{name}");
    }
    let report = check(&house(), &schemas);
    assert!(has(&report.notes, BALANCE, "current") && has(&report.notes, ROADMAP, "current"), "{:?}", report.notes);
    // The example's signature holds, and the note names the signer and that the certificate is the signer's own.
    assert!(has(&report.notes, BALANCE, "signed (energieberater) by "), "{:?}", report.notes);
    assert!(has(&report.notes, BALANCE, "a certificate of the signer's own"), "{:?}", report.notes);
    // The program's own document is named with the class the root gives it.
    assert!(has(&report.notes, "Daten/energieberatung/settings.json", "class building"), "{:?}", report.notes);
}

#[test]
fn what_breaks_a_rule_is_an_error() {
    let schemas = Schemas::new();
    let errors = |tree: &Tree| check(tree, &schemas).errors;

    let mut tree = house();
    tree.remove("Haus am Hang.bzfproj");
    assert!(errors(&tree).iter().any(|e| e.contains("no project file")));
    tree.insert("A.bzfproj".into(), b"{\"format\":\"bzf/1\"}".to_vec());
    assert!(errors(&tree).iter().any(|e| e.starts_with("A.bzfproj as bzf")), "{:?}", errors(&tree));
    tree.insert("B.bzfproj".into(), house()["Haus am Hang.bzfproj"].clone());
    assert!(errors(&tree).iter().any(|e| e.contains("more than one project file")));

    // The project file under its name of edition 0.1 is read, and noted.
    let mut tree = house();
    let marker = tree.remove("Haus am Hang.bzfproj").unwrap();
    tree.insert("Haus am Hang.bzf".into(), marker);
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty() && has(&report.notes, "Haus am Hang.bzf", "edition 0.1"), "{:?}", report.notes);

    let mut tree = house();
    let mut building = json_of(&tree, BUILDING);
    building["parts"] = json!("none");
    put(&mut tree, BUILDING, &building);
    assert!(errors(&tree).iter().any(|e| e.starts_with(BUILDING) && e.contains("as building")));

    let mut tree = house();
    tree.insert(BUILDING.into(), b"{ not JSON".to_vec());
    assert!(errors(&tree).iter().any(|e| e.starts_with(BUILDING) && e.contains("not JSON")));

    // A name twice in one object: no two readers need agree on the document's hash. In a program's own document too.
    let mut tree = house();
    let settings = r#"{"schema": "1.0", "balance": {"partialHeating": false, "partialHeating": true}}"#;
    tree.insert("Daten/energieberatung/settings.json".into(), settings.into());
    assert!(errors(&tree).iter().any(|e| e.contains("settings.json: the name \"partialHeating\" twice")));
    tree.insert("Daten/energieberatung/settings.json".into(), b"{ not JSON".to_vec());
    assert!(errors(&tree).iter().any(|e| e.contains("settings.json: not JSON")));

    // An issue that states another figure than the result it names.
    let mut tree = house();
    let issue = "Versendet/2026-10-20 Energieausweis/versand.json";
    let mut sent = json_of(&tree, issue);
    sent["figures"][0]["primaryEnergy"] = json!(150);
    put(&mut tree, issue, &sent);
    assert!(
        errors(&tree).iter().any(|e| e.starts_with(issue) && e.contains("primaryEnergy: issued 150")),
        "{:?}",
        errors(&tree)
    );

    // A result without its required fields, and one whose signature is for the record before a change.
    let mut tree = house();
    let mut balance = json_of(&tree, BALANCE);
    balance["figures"][0]["primaryEnergy"] = json!(120);
    put(&mut tree, BALANCE, &balance);
    let found = errors(&tree);
    assert!(
        found.iter().any(|e| e.contains("ergebnis.energieberater.jws") && e.contains("does not hold")),
        "{found:?}"
    );
    balance.as_object_mut().unwrap().remove("figures");
    put(&mut tree, BALANCE, &balance);
    assert!(errors(&tree).iter().any(|e| e.starts_with(BALANCE) && e.contains("as result")));
}

/// What a document says against itself that its schema cannot catch is an error too: a layer's parts that do not add
/// up to the layer, a μ pair the wrong way round, a hot-water share larger than its amount.
#[test]
fn a_document_that_contradicts_itself_is_an_error() {
    let schemas = Schemas::new();
    let path = "Daten/buildings/019a5e01-0000-7000-8000-000000000002.json";
    // The workshop with its inhomogeneous layer (the roof's insulation between battens) changed.
    let workshop = |change: &dyn Fn(&mut Value)| -> Tree {
        let mut tree = read_folder(&examples().join("werkstatt-am-bach")).unwrap();
        let mut building = json_of(&tree, path);
        let constructions = building["constructions"].as_array_mut().unwrap();
        let layers = constructions.iter_mut().flat_map(|c| c["layers"].as_array_mut().unwrap().iter_mut());
        layers.filter(|layer| layer.get("parts").is_some()).for_each(change);
        put(&mut tree, path, &building);
        tree
    };
    assert!(check(&workshop(&|_| {}), &schemas).errors.is_empty());
    let errors = check(&workshop(&|layer| layer["parts"][0]["fraction"] = json!(0.9)), &schemas).errors;
    assert!(errors.iter().any(|e| e.starts_with("buildings/") && e.contains("add up to 0.98")), "{errors:?}");
    let errors = check(&workshop(&|layer| layer["parts"][1]["material"]["mu"] = json!([50, 20])), &schemas).errors;
    assert!(errors.iter().any(|e| e.contains("\"Kantholz\" has μ 50/20")), "{errors:?}");

    let mut tree = house();
    let consumption = tree.keys().find(|path| path.starts_with("Daten/consumption/")).unwrap().clone();
    let mut doc = json_of(&tree, &consumption);
    doc["periods"][2]["hotWater"] = json!(30000);
    put(&mut tree, &consumption, &doc);
    let errors = check(&tree, &schemas).errors;
    assert!(errors.iter().any(|e| e.contains("hot-water share of 30000")), "{errors:?}");
    // In another unit than the amount, the share is not compared.
    doc["periods"][2]["hotWaterUnit"] = json!("MWh");
    put(&mut tree, &consumption, &doc);
    assert!(check(&tree, &schemas).errors.is_empty());

    // Building contradictions: unpaired `between`, same-part `between`, missing host plate, inverted dormer top.
    let anbau_path = "Daten/buildings/019a5e02-0000-7000-8000-000000000002.json";
    let anbau = |change: &dyn Fn(&mut Value)| -> Tree {
        let mut tree = read_folder(&examples().join("anbau-mit-gaube")).unwrap();
        let mut doc = json_of(&tree, anbau_path);
        change(&mut doc);
        put(&mut tree, anbau_path, &doc);
        tree
    };
    assert!(check(&anbau(&|_| {}), &schemas).errors.is_empty());
    let errors = check(
        &anbau(&|b| {
            b["parts"][1]["storeys"][0]["walls"][3].as_object_mut().unwrap().remove("between");
        }),
        &schemas,
    )
    .errors;
    assert!(errors.iter().any(|e| e.contains("does not name it back")), "{errors:?}");
    let errors = check(
        &anbau(&|b| {
            let same = b["parts"][0]["storeys"][0]["walls"][0]["id"].clone();
            b["parts"][0]["storeys"][0]["walls"][1]["between"] = same;
        }),
        &schemas,
    )
    .errors;
    assert!(errors.iter().any(|e| e.contains("in the same part")), "{errors:?}");
    let errors = check(
        &anbau(&|b| {
            b["parts"][0]["roofOpenings"][0]["host"] = json!("019a5e02-0000-7000-8000-000000000099");
        }),
        &schemas,
    )
    .errors;
    assert!(errors.iter().any(|e| e.contains("no roof plate of its part")), "{errors:?}");
    let errors = check(
        &anbau(&|b| {
            b["parts"][0]["dormers"][0]["top"] = json!(5500);
        }),
        &schemas,
    )
    .errors;
    assert!(errors.iter().any(|e| e.contains("against eaves")), "{errors:?}");
    // A half that says exterior; the door recorded in both halves; a dormer outline that is no rectangle.
    let errors = check(&anbau(&|b| b["parts"][1]["storeys"][0]["walls"][3]["exterior"] = json!(true)), &schemas).errors;
    assert!(errors.iter().any(|e| e.contains("says exterior")), "{errors:?}");
    let errors = check(
        &anbau(&|b| {
            let mut door = b["parts"][0]["storeys"][0]["openings"][0].clone();
            door["id"] = json!("019a5e02-0000-7000-8000-000000000098");
            door["host"] = b["parts"][1]["storeys"][0]["walls"][3]["id"].clone();
            door["offset"] = json!(4000);
            b["parts"][1]["storeys"][0]["openings"] = json!([door]);
        }),
        &schemas,
    )
    .errors;
    assert!(errors.iter().any(|e| e.contains("recorded once")), "{errors:?}");
    let errors = check(&anbau(&|b| b["parts"][0]["dormers"][0]["outline"][2] = json!([6000, 3000])), &schemas).errors;
    assert!(errors.iter().any(|e| e.contains("no rectangle")), "{errors:?}");
}

/// What a building says against itself about its facts of 0.4: evidence naming a value its item does not have, a
/// layer id given twice, a space with neither place nor stated area, a `within` naming no drawn or bounded space of its
/// storey, a space's DIN 277 group and an older `use` that differ.
#[test]
fn a_building_whose_facts_contradict_themselves_is_an_error() {
    let schemas = Schemas::new();
    let path = "Daten/buildings/019a5e01-0000-7000-8000-000000000002.json";
    let workshop = |change: &dyn Fn(&mut Value)| -> Vec<String> {
        let mut tree = read_folder(&examples().join("werkstatt-am-bach")).unwrap();
        let mut building = json_of(&tree, path);
        change(&mut building);
        put(&mut tree, path, &building);
        check(&tree, &schemas).errors
    };
    let found = |errors: &[String], what: &str| errors.iter().any(|e| e.starts_with("buildings/") && e.contains(what));
    assert!(workshop(&|_| {}).is_empty());
    let spaces = |b: &mut Value| b["parts"][0]["storeys"][0]["spaces"].as_array_mut().unwrap().clone();

    // Evidence names values its own item holds: the window's width, not the wall's; the roof's year, which it has.
    let errors = workshop(&|b| b["parts"][0]["storeys"][0]["openings"][0]["evidence"][0]["fields"][1] = json!("/line"));
    assert!(found(&errors, "names /line, which its item does not have"), "{errors:?}");
    let errors = workshop(&|b| {
        b["constructions"][3]["evidence"][0]["fields"] = json!(["/layers/1/parts/0/material/mu", "/layers/4"])
    });
    assert!(found(&errors, "/constructions/3 names /layers/4"), "{errors:?}");
    assert!(!found(&errors, "material/mu"), "{errors:?}");
    let errors = workshop(&|b| b["evidence"] = json!([{"fields": ["/year", "/airtightness"], "kind": "statement"}]));
    assert!(found(&errors, "at the building names /airtightness"), "{errors:?}");
    // A value held as a conflict is judged as the apps read it, by its first value.
    let errors = workshop(&|b| {
        let area = b["parts"][0]["storeys"][0]["spaces"][4]["area"].take();
        b["parts"][0]["storeys"][0]["spaces"][4]["area"] = json!({"$conflict": {"values": [area, 7.0]}});
    });
    assert!(errors.is_empty(), "{errors:?}");

    // Layer ids are unique within the building, across its constructions.
    let errors =
        workshop(&|b| b["constructions"][1]["layers"][2]["id"] = b["constructions"][0]["layers"][0]["id"].clone());
    assert!(
        found(&errors, "the layer id 019a5e01-0000-7000-8000-000000000020 is given to more than one"),
        "{errors:?}"
    );

    // A space with neither outline, seed nor area was valid in 0.3.0 and is still: no reader can place it, and the
    // check notes it.
    let unplaced = |b: &mut Value| {
        let mut list = spaces(b);
        list[4].as_object_mut().unwrap().remove("area");
        list[4].as_object_mut().unwrap().remove("within");
        list[4].as_object_mut().unwrap().remove("evidence");
        b["parts"][0]["storeys"][0]["spaces"] = json!(list);
    };
    assert!(workshop(&unplaced).is_empty());
    let mut tree = read_folder(&examples().join("werkstatt-am-bach")).unwrap();
    let mut building = json_of(&tree, path);
    unplaced(&mut building);
    put(&mut tree, path, &building);
    let notes = check(&tree, &schemas).notes;
    assert!(found(&notes, "has neither outline, seed nor area: no reader can place it"), "{notes:?}");
    // Evidence naming a received file that received.json does not list is noted.
    let declared = |b: &mut Value| b["evidence"] = json!([{"fields": ["/year"], "kind": "document", "file": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}]);
    assert!(workshop(&declared).is_empty());
    let mut tree = read_folder(&examples().join("werkstatt-am-bach")).unwrap();
    let mut building = json_of(&tree, path);
    declared(&mut building);
    put(&mut tree, path, &building);
    let notes = check(&tree, &schemas).notes;
    assert!(found(&notes, "names the received file 9f86d081"), "{notes:?}");
    assert!(!found(
        &check(&read_folder(&examples().join("werkstatt-am-bach")).unwrap(), &schemas).notes,
        "received file"
    ));

    // A use profile of DIN/TS 18599-10 names its edition: the editions number the profiles differently.
    let errors = workshop(&|b| {
        b["parts"][0]["storeys"][0]["spaces"][0]["classifications"][0]["scheme"] = json!("de:din18599-10")
    });
    assert!(found(&errors, "names no edition (de:din18599-10:<edition>)"), "{errors:?}");
    let errors = workshop(&|b| {
        b["parts"][0]["storeys"][0]["spaces"][0]["classifications"][0]["scheme"] = json!("de:din18599-10:2018-09");
        b["parts"][0]["storeys"][0]["spaces"][0]["classifications"][0]["value"] = json!("22.2");
    });
    assert!(errors.is_empty(), "{errors:?}");

    // A layer id is the id of nothing else in the building.
    let errors = workshop(&|b| b["constructions"][0]["layers"][0]["id"] = b["parts"][0]["id"].clone());
    assert!(found(&errors, "is the id of something else in the building"), "{errors:?}");
    // Without `within`, a stated space lies in its storey.
    let errors = workshop(&|b| {
        b["parts"][0]["storeys"][0]["spaces"][4].as_object_mut().unwrap().remove("within");
    });
    assert!(errors.is_empty(), "{errors:?}");

    // `within` names a drawn or bounded space of the same storey: not the storey, not a stated space, not a space of
    // another storey.
    let errors =
        workshop(&|b| b["parts"][0]["storeys"][0]["spaces"][4]["within"] = b["parts"][0]["storeys"][0]["id"].clone());
    assert!(found(&errors, "which is no space of its storey"), "{errors:?}");
    let errors = workshop(&|b| {
        let mut list = spaces(b);
        let mut other = list[4].clone();
        other["id"] = json!("019a5e01-0000-7000-8000-00000000001c");
        other.as_object_mut().unwrap().remove("within");
        list[4]["within"] = other["id"].clone();
        list.push(other);
        b["parts"][0]["storeys"][0]["spaces"] = json!(list);
    });
    assert!(found(&errors, "which is a stated space"), "{errors:?}");
    let errors = workshop(&|b| {
        let mut upper = json!({"id": "019a5e01-0000-7000-8000-00000000001d", "label": "OG", "level": 3500});
        upper["spaces"] = json!([b["parts"][0]["storeys"][0]["spaces"][4].clone()]);
        b["parts"][0]["storeys"][0]["spaces"].as_array_mut().unwrap().remove(4);
        b["parts"][0]["storeys"].as_array_mut().unwrap().push(upper);
    });
    assert!(found(&errors, "which is no space of its storey"), "{errors:?}");

    // DIN 277 is a classification; a `use` beside it, for readers of an older edition, says the same.
    for (older, told) in [("NUF 7", true), ("NUF 3", false)] {
        let errors = workshop(&|b| {
            let space = &mut b["parts"][0]["storeys"][0]["spaces"][0];
            space["classifications"] = json!([{"scheme": "de:din277:2021-08", "value": "NUF 3"}]);
            space["use"] = json!(older);
        });
        assert_eq!(found(&errors, "by its older `use`"), told, "{errors:?}");
    }
}

/// The facts a balance by zones takes, as `bzf check` judges what their schema cannot: a shading control on something
/// that moves and light redirected by blinds (errors), no supply air's coil, humidifier, humidity or variable flow on an
/// exhaust unit (errors), and a fact of one kind of system on a system no method reads it on (a note, never an error).
/// Each rule is a new strictness on a field of 0.4 alone: a document without these fields is judged as before.
#[test]
fn a_zone_fact_that_contradicts_itself_is_an_error() {
    let schemas = Schemas::new();
    let path = "Daten/buildings/019a5e04-0000-7000-8000-000000000002.json";
    let office = |change: &dyn Fn(&mut Value)| -> (Vec<String>, Vec<String>) {
        let mut tree = read_folder(&examples().join("buero-am-markt")).unwrap();
        let mut building = json_of(&tree, path);
        change(&mut building);
        put(&mut tree, path, &building);
        let report = check(&tree, &schemas);
        (report.errors, report.notes)
    };
    let found = |found: &[String], what: &str| found.iter().any(|e| e.starts_with("buildings/") && e.contains(what));
    let (errors, notes) = office(&|_| {});
    assert!(errors.is_empty(), "{errors:?}");
    assert!(!found(&notes, "no method reads it here"), "{notes:?}");

    // A shading control on a shading that nothing moves; on blinds, or with the shading not stated, it stands.
    for shading in ["none", "overhang"] {
        let (errors, _) = office(&|b| b["parts"][0]["storeys"][0]["openings"][0]["shading"] = json!(shading));
        assert!(found(&errors, &format!("on the shading \"{shading}\", which nothing moves")), "{errors:?}");
    }
    let (errors, _) = office(&|b| b["parts"][0]["storeys"][0]["openings"][0]["shading"] = json!("rollerShutter"));
    assert!(errors.is_empty(), "{errors:?}");
    let (errors, _) = office(&|b| {
        b["parts"][0]["storeys"][0]["openings"][0].as_object_mut().unwrap().remove("shading");
    });
    assert!(errors.is_empty(), "{errors:?}");
    // Light is redirected by blinds: not by no shading at all; `false` beside none stands.
    let (errors, _) = office(&|b| {
        let opening = &mut b["parts"][0]["storeys"][1]["openings"][1];
        opening.as_object_mut().unwrap().remove("shadingControl");
        opening["shading"] = json!("none");
    });
    assert!(found(&errors, "redirects light by its blinds and has the shading \"none\""), "{errors:?}");
    let (errors, _) = office(&|b| {
        let opening = &mut b["parts"][0]["storeys"][1]["openings"][1];
        opening.as_object_mut().unwrap().remove("shadingControl");
        opening["shading"] = json!("none");
        opening["lightRedirecting"] = json!(false);
    });
    assert!(errors.is_empty(), "{errors:?}");

    // The same on a roof opening and on a dormer's opening.
    let house = "Daten/buildings/019a5e02-0000-7000-8000-000000000002.json";
    let anbau = |change: &dyn Fn(&mut Value)| -> Vec<String> {
        let mut tree = read_folder(&examples().join("anbau-mit-gaube")).unwrap();
        let mut building = json_of(&tree, house);
        change(&mut building);
        put(&mut tree, house, &building);
        check(&tree, &schemas).errors
    };
    assert!(anbau(&|_| {}).is_empty());
    let errors = anbau(&|b| {
        b["parts"][0]["roofOpenings"][0]["shading"] = json!("overhang");
        b["parts"][0]["roofOpenings"][0]["shadingControl"] = json!("motorised");
    });
    assert!(found(&errors, "/parts/0/roofOpenings/0 has the shading control \"motorised\""), "{errors:?}");
    let errors = anbau(&|b| b["parts"][0]["roofOpenings"][0]["shadingControl"] = json!("motorised"));
    assert!(errors.is_empty(), "{errors:?}");
    let errors = anbau(&|b| {
        b["parts"][0]["dormers"][0]["openings"][0]["shading"] = json!("none");
        b["parts"][0]["dormers"][0]["openings"][0]["shadingControl"] = json!("manual");
        b["parts"][0]["dormers"][0]["openings"][0]["lightRedirecting"] = json!(true);
    });
    assert!(found(&errors, "/parts/0/dormers/0/openings/0 has the shading control \"manual\""), "{errors:?}");
    assert!(found(&errors, "/parts/0/dormers/0/openings/0 redirects light"), "{errors:?}");

    // A fact of one kind of system on another listed kind is a note, never an error.
    let misplaced = [
        (0, "lightingControl", json!({"presence": true}), "which is a lighting system's"),
        (4, "lightDistribution", json!("direct"), "which is a lighting system's"),
        (4, "heatingCoil", json!(false), "which is a ventilation unit's"),
        (4, "coolingCoil", json!(true), "which is a ventilation unit's"),
        (4, "humidification", json!("none"), "which is a ventilation unit's"),
        (4, "humidityRequirement", json!("none"), "which is a ventilation unit's"),
        (4, "airflowControl", json!("C1"), "which is a ventilation unit's"),
        (4, "variableAirflow", json!(false), "which is a ventilation unit's"),
        (4, "coolingOutput", json!(7.0), "which is a heat pump's that serves cooling"),
        (3, "compressor", json!("screw"), "which is a cooling unit's or a heat pump's"),
        (3, "compressorControl", json!("stages"), "which is a cooling unit's or a heat pump's"),
        (3, "condenser", json!("air"), "which is a cooling unit's or a heat pump's"),
        (0, "chilledWaterTemperature", json!(6), "which is a cooling unit's, or a heat pump's, distribution's"),
        (1, "chilledWaterTemperature", json!(6), "which is a cooling unit's, or a heat pump's, distribution's"),
        (0, "balancing", json!("none"), "which is a distribution's"),
        (2, "pumpControl", json!("constantPressure"), "which is a distribution's"),
        (7, "circulation", json!(true), "which is a distribution's"),
        (1, "roomTemperatureControl", json!({"kind": "pController"}), "which is emitters'"),
        (0, "radiatorPlacement", json!("glass"), "which is emitters'"),
        (1, "sharing", json!("parallel"), "which is a heat generator's"),
        (4, "switchingOrder", json!(1), "which is a heat generator's"),
        (0, "condensing", json!(true), "which is a hall heater's"),
        (0, "modulating", json!(true), "which is a hall heater's"),
        (3, "fan", json!("radial"), "which is a hall heater's"),
        (2, "radiationFactor", json!(0.6), "which is a hall heater's"),
        (3, "airCirculation", json!("pi"), "which is a hall heater's or emitters'"),
        (1, "outlet", json!("top"), "which is a hall heater's or emitters'"),
        (1, "lowOutlet", json!(true), "which is a hall heater's or emitters'"),
        (0, "grade", json!("improved"), "which is a hall heater's or emitters'"),
        (3, "motor", json!("ec"), "which is emitters'"),
        (1, "wallDistance", json!(true), "which is emitters'"),
    ];
    for (system, field, value, whose) in misplaced {
        let (errors, notes) = office(&|b| b["systems"][system][field] = value.clone());
        assert!(errors.is_empty(), "{field}: {errors:?}");
        assert!(
            found(&notes, &format!("has `{field}`, {whose}")) && found(&notes, "no method reads it here"),
            "{field}: {notes:?}"
        );
    }
    // Where they are read: a heat pump that serves cooling has its cooling facts, a distribution serving cooling its
    // chilled water; a heat pump that serves no cooling has none of them; a system of a newer kind is not judged.
    let heat_pump = |services: Value| {
        move |b: &mut Value| {
            b["systems"][0] = json!({"id": "019a5e04-0000-7000-8000-000000000055", "kind": "heatPump", "type": "outdoorAir",
                "services": services.clone(), "carrier": "electricity", "output": 30, "coolingOutput": 24, "seer": 4.2,
                "compressor": "pistonScroll", "compressorControl": "inverter", "condenser": "air",
                "chilledWaterTemperature": 16, "feeds": ["019a5e04-0000-7000-8000-000000000056"]});
            b["systems"][1]["services"] = json!(["heating", "cooling"]);
            b["systems"][1]["chilledWaterTemperature"] = json!(16);
        }
    };
    // A heating plant's facts on the kinds they are read on: no note.
    let (errors, notes) = office(&|b| {
        b["systems"][1]["balancing"] = json!("staticPerRadiator");
        b["systems"][1]["pumpControl"] = json!("variablePressure");
        b["systems"][1]["circulation"] = json!(false);
        b["systems"][2]["roomTemperatureControl"] = json!({"kind": "piController", "certified": false});
        b["systems"][2]["radiatorPlacement"] = json!("opaqueWall");
        b["systems"][0]["sharing"] = json!("sequence");
        b["systems"][0]["switchingOrder"] = json!(1);
        b["systems"][7]["sharing"] = json!("parallel");
    });
    assert!(errors.is_empty(), "{errors:?}");
    assert!(!found(&notes, "no method reads it here"), "{notes:?}");
    let (errors, notes) = office(&heat_pump(json!(["heating", "cooling"])));
    assert!(errors.is_empty(), "{errors:?}");
    assert!(!found(&notes, "no method reads it here"), "{notes:?}");
    let (errors, notes) = office(&heat_pump(json!(["heating"])));
    assert!(errors.is_empty(), "{errors:?}");
    for field in ["coolingOutput", "compressor", "compressorControl", "condenser", "chilledWaterTemperature"] {
        assert!(found(&notes, &format!("is of kind heatPump and has `{field}`")), "{field}: {notes:?}");
    }
    // A hall's facts by type: a hall heater's and a hall's emitters' on the types they are read on, no note; on a listed
    // type they are not read on, a note; on a newer type, none.
    let hall = |heater: &'static str, emitters: &'static str, extra: Value| {
        move |b: &mut Value| {
            b["systems"][7] = json!({"id": "019a5e04-0000-7000-8000-00000000005c", "kind": "hallHeater", "type": heater,
                "services": ["heating"], "carrier": "naturalGas", "output": 30, "count": 2, "condensing": false,
                "modulating": true});
            b["systems"][2]["type"] = json!(emitters);
            for (k, v) in extra.as_object().unwrap() {
                let at = if k.starts_with('e') { 2 } else { 7 };
                b["systems"][at][&k[2..]] = v.clone();
            }
        }
    };
    let read_here = [
        (
            "warmAir",
            "airHeater",
            json!({"h:fan": "axial", "h:airCirculation": "none", "h:outlet": "top", "h:lowOutlet": true,
            "e:airCirculation": "twoPoint", "e:motor": "ec", "e:lowOutlet": false}),
        ),
        (
            "darkRadiator",
            "ceilingRadiantPanel",
            json!({"h:grade": "improved", "h:radiationFactor": 0.66,
            "e:grade": "standard", "e:wallDistance": true}),
        ),
        ("luminousIndirect", "radiators", json!({"h:grade": "standard"})),
        ("catalyticRadiator", "wallHeater", json!({"h:fan": "axial", "e:motor": "ec", "e:grade": "simple"})),
    ];
    for (heater, emitters, extra) in read_here {
        let (errors, notes) = office(&hall(heater, emitters, extra));
        assert!(errors.is_empty(), "{heater}: {errors:?}");
        assert!(!found(&notes, "no method reads it here"), "{heater}: {notes:?}");
    }
    let by_type = [
        (
            "darkRadiator",
            "radiators",
            json!({"h:fan": "radial"}),
            "is of type darkRadiator and has `fan`, which is a warm-air heater's",
        ),
        ("luminousRadiator", "radiators", json!({"h:outlet": "top"}), "is of type luminousRadiator and has `outlet`"),
        (
            "warmAir",
            "radiators",
            json!({"h:grade": "standard"}),
            "is of type warmAir and has `grade`, which is a dark or luminous",
        ),
        ("warmAir", "radiators", json!({"h:radiationFactor": 0.6}), "is of type warmAir and has `radiationFactor`"),
        (
            "warmAir",
            "ceilingRadiantPanel",
            json!({"e:motor": "ec"}),
            "is of type ceilingRadiantPanel and has `motor`, which is air heaters'",
        ),
        ("warmAir", "airHeater", json!({"e:wallDistance": true}), "is of type airHeater and has `wallDistance`"),
        ("warmAir", "underfloor", json!({"e:airCirculation": "pi"}), "is of type underfloor and has `airCirculation`"),
        ("warmAir", "radiators", json!({"e:grade": "standard"}), "is of type radiators and has `grade`"),
    ];
    for (heater, emitters, extra, what) in by_type {
        let (errors, notes) = office(&hall(heater, emitters, extra));
        assert!(errors.is_empty(), "{what}: {errors:?}");
        assert!(found(&notes, what) && found(&notes, "no method reads it here"), "{what}: {notes:?}");
    }

    let (errors, notes) = office(&|b| {
        b["systems"][0]["kind"] = json!("fuelCell");
        b["systems"][0]["lightingControl"] = json!({"presence": true});
    });
    assert!(errors.is_empty(), "{errors:?}");
    assert!(!found(&notes, "no method reads it here"), "{notes:?}");

    // An exhaust unit has no supply air to heat, cool, humidify or vary; `false`, `none` and a newer value stand.
    for (field, value) in [
        ("heatingCoil", json!(true)),
        ("coolingCoil", json!(true)),
        ("humidification", json!("steam")),
        ("humidification", json!("evaporative")),
        ("humidityRequirement", json!("withoutTolerance")),
        ("variableAirflow", json!(true)),
    ] {
        let (errors, _) = office(&|b| {
            b["systems"][3]["type"] = json!("exhaust");
            b["systems"][3]["heatingCoil"] = json!(false);
            b["systems"][3][field] = value.clone();
        });
        assert!(found(&errors, &format!("is an exhaust unit and has `{field}` {value}")), "{errors:?}");
    }
    let (errors, _) = office(&|b| {
        b["systems"][3]["type"] = json!("exhaust");
        b["systems"][3]["heatingCoil"] = json!(false);
        b["systems"][3]["humidification"] = json!("ultrasonic");
    });
    assert!(errors.is_empty(), "{errors:?}");
}

/// A construction's row of Tabelle 2 of the Bek. 2020 is one the format lists; another is kept and noted, never an
/// error.
#[test]
fn a_construction_s_row_of_the_bek_2020_is_one_of_its_table() {
    let schemas = Schemas::new();
    let path = "Daten/buildings/019a5e04-0000-7000-8000-000000000002.json";
    let office = |row: &str| -> (Vec<String>, Vec<String>) {
        let mut tree = read_folder(&examples().join("buero-am-markt")).unwrap();
        let mut building = json_of(&tree, path);
        building["constructions"][0]["classifications"] = json!([{"scheme": "de:bek2020", "value": row}]);
        building["constructions"][0]["uValue"] = json!(1.4);
        building["constructions"][0]["evidence"] = json!([{"fields": ["/uValue"], "kind": "document"}]);
        put(&mut tree, path, &building);
        let report = check(&tree, &schemas);
        (report.errors, report.notes)
    };
    let found = |found: &[String], what: &str| found.iter().any(|e| e.starts_with("buildings/") && e.contains(what));
    for row in bzf::facts::BEK_2020_ROWS {
        let (errors, notes) = office(row);
        assert!(errors.is_empty(), "{row}: {errors:?}");
        assert!(!found(&notes, "de:bek2020"), "{row}: {notes:?}");
    }
    let (errors, notes) = office("wand_lehmstein");
    assert!(errors.is_empty(), "{errors:?}");
    assert!(found(&notes, "/constructions/0 names \"wand_lehmstein\" of de:bek2020, which is no row"), "{notes:?}");
}

#[test]
fn a_result_is_current_until_a_document_it_names_changes() {
    let schemas = Schemas::new();
    let mut tree = house();
    // A document neither result names changes: both stay current.
    let consumption = tree.keys().find(|path| path.starts_with("Daten/consumption/")).unwrap().clone();
    let mut doc = json_of(&tree, &consumption);
    doc["note"] = json!("Zähler getauscht");
    put(&mut tree, &consumption, &doc);
    let report = check(&tree, &schemas);
    assert!(has(&report.notes, BALANCE, "current") && has(&report.notes, ROADMAP, "current"), "{:?}", report.notes);

    // The program's settings change: the result that names them is stale, the other is not. Neither is an error.
    let mut settings = json_of(&tree, "Daten/energieberatung/settings.json");
    settings["balance"]["partialHeating"] = json!(true);
    put(&mut tree, "Daten/energieberatung/settings.json", &settings);
    let report = check(&tree, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, BALANCE, "stale, changed since: energieberatung/settings.json"), "{:?}", report.notes);
    assert!(has(&report.notes, ROADMAP, "current"), "{:?}", report.notes);

    // The building changes: both are stale. Written another way (6 for 6.0), it is the same document.
    let mut tree = house();
    let mut building = json_of(&tree, BUILDING);
    let n50 = building["airtightness"]["n50"].as_f64().unwrap();
    building["airtightness"]["n50"] = json!(n50 + 0.5);
    put(&mut tree, BUILDING, &building);
    let report = check(&tree, &schemas);
    assert!(has(&report.notes, BALANCE, "stale") && has(&report.notes, ROADMAP, "stale"), "{:?}", report.notes);
    building["airtightness"]["n50"] = if n50.fract() == 0.0 { json!(n50 as i64) } else { json!(n50) };
    put(&mut tree, BUILDING, &building);
    let report = check(&tree, &schemas);
    assert!(has(&report.notes, BALANCE, "current") && has(&report.notes, ROADMAP, "current"), "{:?}", report.notes);

    // A named document that is not there: the reader cannot tell, and says which is missing.
    tree.remove("Daten/energieberatung/settings.json");
    let report = check(&tree, &schemas);
    assert!(
        has(&report.notes, BALANCE, "cannot be told, not here: energieberatung/settings.json"),
        "{:?}",
        report.notes
    );
}

#[test]
fn a_share_holds_the_building_and_nothing_about_people_or_money() {
    let schemas = Schemas::new();
    let mut whole = house();
    // A store and a received file, which the example leaves out.
    whole.insert(".bauzertifikate/objects/ab/cdef".into(), b"{}".to_vec());
    whole.insert("Fotos/Kessel Typenschild.jpg".into(), b"JFIF".to_vec());
    whole.insert("Fotos/nicht verzeichnet.jpg".into(), b"JFIF".to_vec());
    whole.insert("Daten/aufmass/angebot.json".into(), b"{}".to_vec());

    let shared = share(&whole, &schemas, &Sharing::default());
    let names: Vec<&str> = shared.keys().map(String::as_str).collect();
    for kept in [
        "Haus am Hang.bzfproj",
        "Daten/project.json",
        "Daten/received.json",
        BUILDING,
        "Daten/energieberatung/settings.json",
        BALANCE,
        ROADMAP,
        "Ergebnisse/Energieberatung/Energieausweis/ergebnis.energieberater.jws",
    ] {
        assert!(names.contains(&kept), "{kept} is not in the share: {names:?}");
    }
    assert!(names.iter().any(|name| name.starts_with("Daten/roadmaps/")));
    assert!(names.iter().any(|name| name.starts_with("Daten/consumption/")));
    // People, money, the issues (they name whom a document went to), the store, a file no record lists, and an
    // app's document whose class the root does not give.
    for left in ["Daten/parties/", "Daten/costs/", "Versendet/", ".bauzertifikate/", "Fotos/", "Daten/aufmass/"] {
        assert!(!names.iter().any(|name| name.starts_with(left)), "{left} is in the share");
    }
    assert!(whole.keys().any(|name| name.starts_with("Daten/parties/")));
    assert!(whole.keys().any(|name| name.starts_with("Daten/costs/")));

    // The share is a project: valid, its results current and its signature holding.
    let report = check(&shared, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    assert!(has(&report.notes, BALANCE, "current") && has(&report.notes, BALANCE, "signed"), "{:?}", report.notes);

    // Photos go only when chosen, and never one no record lists.
    let with_photos = share(&whole, &schemas, &Sharing { photos: true, covers: None });
    assert!(with_photos.contains_key("Fotos/Kessel Typenschild.jpg"));
    assert!(!with_photos.contains_key("Fotos/nicht verzeichnet.jpg"));

    // A snapshot is everything but the store.
    let snap = snapshot(&whole);
    assert_eq!(snap.len(), whole.len() - 1);
    assert!(snap.contains_key("Versendet/2026-10-20 Energieausweis/versand.json"));
}

/// A received file goes into a share where its class is `building` and it may be passed on, as the newest entry of its
/// name says; a consent limits the share to what it covers.
#[test]
fn a_share_keeps_what_may_not_be_passed_on() {
    let schemas = Schemas::new();
    let mut whole = house();
    let mut received = json_of(&whole, "Daten/received.json");
    let hash = "a".repeat(64);
    let mut add = |folder: &str, name: &str, more: Value| {
        let mut file = json!({"id": "019a5e00-0000-7000-8000-0000000000aa", "name": name, "folder": folder,
            "sha256": hash, "received": "2026-12-01T10:00:00+01:00"});
        file.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        received["files"].as_array_mut().unwrap().push(file);
        whole.entry(format!("{folder}/{name}")).or_insert(b"%PDF".to_vec());
    };
    let conflict = |values: Value| json!({"$conflict": {"values": values}});
    add("Dokumente", "Grundriss.pdf", json!({}));
    add("Dokumente", "Vertrag.pdf", json!({"type": "contract"}));
    add("Dokumente", "Rechnung.pdf", json!({"type": "bill"}));
    add("Dokumente", "Heizkosten.pdf", json!({"type": "bill", "class": "building"}));
    add("Dokumente", "Vollmacht.pdf", json!({"class": "party"}));
    add("Dokumente", "Preise.pdf", json!({"class": "de:geheim"}));
    add("Dokumente", "innen.jpg", json!({"type": "photo"}));
    // The newest entry of a name decides, the name in whatever case or Unicode form.
    add("Dokumente", "Statik.pdf", json!({"mayPassOn": true}));
    add("Dokumente", "Statik.pdf", json!({"mayPassOn": false}));
    add("Dokumente", "Pr\u{fc}fung.pdf", json!({}));
    add("Dokumente", "pru\u{308}fung.PDF", json!({"class": "commercial"}));
    // What is not settled does not go.
    add("Dokumente", "Offen 1.pdf", json!({"mayPassOn": conflict(json!([false, true]))}));
    add("Dokumente", "Offen 2.pdf", json!({"type": conflict(json!(["contract", "plan"]))}));
    add("Dokumente", "Offen 3.pdf", json!({}));
    add("Dokumente", "Umbenannt.pdf", json!({"name": conflict(json!(["Umbenannt.pdf", "Offen 3.pdf"]))}));
    // An entry cannot name a file of another kind into a share.
    add("Daten/parties", "geheim.json", json!({}));
    add("Daten/costs", "kosten.json", json!({}));
    add("Versendet/2026-10-20 Energieausweis", "versand.json", json!({}));
    add(".bauzertifikate", "x", json!({}));
    put(&mut whole, "Daten/received.json", &received);
    let files = |tree: &Tree| -> Vec<String> { tree.keys().filter(|k| k.starts_with("Dokumente/")).cloned().collect() };
    assert_eq!(
        files(&share(&whole, &schemas, &Sharing::default())),
        ["Dokumente/Grundriss.pdf", "Dokumente/Heizkosten.pdf"]
    );
    let shared = share(&whole, &schemas, &Sharing { photos: true, covers: None });
    for left in ["Daten/parties/", "Daten/costs/", "Versendet/", ".bauzertifikate/"] {
        assert!(!shared.keys().any(|name| name.starts_with(left)), "{left} is in the share");
    }
    assert!(shared.contains_key("Dokumente/innen.jpg"));

    // By a consent: the example's covers what it names, and nothing else goes but the project's root.
    const PARTY: &str = "Daten/parties/019a5e00-0000-7000-8000-000000000030.json";
    const CONSENT: &str = "019a5e00-0000-7000-8000-000000000031";
    let mut party = json_of(&whole, PARTY);
    party["consents"][0]["documents"] = json!(["buildings/", "roadmaps"]);
    party["consents"][0].as_object_mut().unwrap().remove("until");
    put(&mut whole, PARTY, &party);
    let covers = consented(&whole, CONSENT, "2026-12-22").unwrap();
    let shared = share(&whole, &schemas, &Sharing { photos: true, covers });
    let names: Vec<&str> = shared.keys().map(String::as_str).collect();
    let roadmap = "Daten/roadmaps/019a5e00-0000-7000-8000-00000000002c.json";
    assert_eq!(names, [BUILDING, "Daten/project.json", roadmap, "Haus am Hang.bzfproj"]);

    // A received file goes by its own path, not by the list that names it.
    for (covers, held) in [("received.json", 0), ("Dokumente/", 2), ("Dokumente/Grundriss.pdf", 1)] {
        let shared = share(&whole, &schemas, &Sharing { photos: false, covers: Some(vec![covers.into()]) });
        assert_eq!(files(&shared).len(), held, "{covers}");
    }

    for (field, value) in [
        ("documents", conflict(json!([["buildings/"], ["roadmaps/"]]))),
        ("withdrawn", conflict(json!([null, "2026-12-01T10:00:00+01:00"]))),
        ("until", conflict(json!(["2027-12-01", "2026-01-01"]))),
    ] {
        let mut unsettled = party.clone();
        unsettled["consents"][0][field] = value;
        put(&mut whole, PARTY, &unsettled);
        assert!(consented(&whole, CONSENT, "2026-12-22").is_err(), "{field}");
    }
    put(&mut whole, PARTY, &party);
    assert!(consented(&whole, "019a5e00-0000-7000-8000-000000000032", "2026-12-22").is_err());
    party["consents"][0]["until"] = json!("2026-12-22");
    put(&mut whole, PARTY, &party);
    assert!(consented(&whole, CONSENT, "2026-12-22").is_ok(), "its last day belongs to it");
    assert!(consented(&whole, CONSENT, "2026-12-23").is_err());
    party["consents"][0]["withdrawn"] = json!("2026-12-01T10:00:00+01:00");
    put(&mut whole, PARTY, &party);
    assert!(consented(&whole, CONSENT, "2026-12-02").is_err());
}

/// The example project as one file, as `bzf pack --share` writes it. The file in the repository is compared by what
/// it holds, not by its octets, which another version of the compression may write differently.
#[test]
fn the_example_file_is_the_example_folders_share() {
    let schemas = Schemas::new();
    let file = examples().join("Haus am Hang.bzf");
    let packed = archive::read(&fs::read(&file).unwrap(), LIMIT).unwrap();
    assert_eq!(
        packed,
        share(&house(), &schemas, &Sharing::default()),
        "run: bzf pack --share examples/haus-am-hang 'examples/Haus am Hang.bzf'"
    );
    let report = check(&packed, &schemas);
    assert!(report.errors.is_empty(), "{:?}", report.errors);
}

fn bzf(args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_bzf")).args(args).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    (output.status.code(), text)
}

#[test]
fn the_program_packs_unpacks_checks_and_verifies() {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("program");
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).unwrap();
    let path = |name: &str| scratch.join(name).to_string_lossy().into_owned();
    let folder = examples().join("haus-am-hang").to_string_lossy().into_owned();

    let (code, text) = bzf(&["check", &folder]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("valid (") && text.contains("0 errors"), "{text}");

    // A snapshot under another name, unpacked: the project file takes the file's name, and the folder checks.
    let (code, text) = bzf(&["pack", &folder, &path("Musterhaus.bzf")]);
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = bzf(&["check", &path("Musterhaus.bzf")]);
    assert_eq!(code, Some(0), "{text}");
    let (code, text) = bzf(&["unpack", &path("Musterhaus.bzf"), &path("unpacked")]);
    assert_eq!(code, Some(0), "{text}");
    assert!(scratch.join("unpacked/Musterhaus.bzfproj").is_file());
    assert!(!scratch.join("unpacked/Haus am Hang.bzfproj").exists());
    let mut expected = snapshot(&house());
    let marker = expected.remove("Haus am Hang.bzfproj").unwrap();
    expected.insert("Musterhaus.bzfproj".into(), marker);
    assert_eq!(read_folder(&scratch.join("unpacked")).unwrap(), expected);

    // A file is never changed in place, and a folder with something in it is not unpacked into.
    assert_eq!(bzf(&["pack", &folder, &path("Musterhaus.bzf")]).0, Some(2));
    assert_eq!(bzf(&["unpack", &path("Musterhaus.bzf"), &path("unpacked")]).0, Some(2));
    assert_eq!(bzf(&["pack", "--share", "--history", &folder, &path("x.bzf")]).0, Some(2));
    assert_eq!(bzf(&["pack", "--photos", &folder, &path("x.bzf")]).0, Some(2));
    assert_eq!(bzf(&["pack", "--share", "--consent", "nobody", &folder, &path("x.bzf")]).0, Some(2));
    assert_eq!(bzf(&["pack", &path("unpacked/Daten"), &path("y.bzf")]).0, Some(2));

    // The hash a result names a document by.
    let (code, text) = bzf(&["hash", &format!("{folder}/{BUILDING}")]);
    let named = json_of(&house(), BALANCE)["inputs"][BUILDING.strip_prefix("Daten/").unwrap()].clone();
    assert_eq!((code, json!(text.trim())), (Some(0), named));

    // The example's signature holds; once the record changes, verify and check end with 1.
    let record = path(&format!("unpacked/{BALANCE}"));
    let (code, text) = bzf(&["verify", &record]);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains("energieberater: signed by "), "{text}");
    let changed = fs::read_to_string(&record).unwrap().replace("\"primaryEnergy\": 270", "\"primaryEnergy\": 150");
    fs::write(&record, changed).unwrap();
    let (code, text) = bzf(&["verify", &record]);
    assert_eq!(code, Some(1), "{text}");
    let (code, text) = bzf(&["check", &path("unpacked")]);
    assert_eq!(code, Some(1), "{text}");
    assert!(text.contains("error  ") && text.contains("not valid"), "{text}");

    // An archive whose entry leaves the folder is not unpacked at all.
    let bad = {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("Haus.bzfproj", options).unwrap();
        writer.write_all(b"{\"format\":\"bzf/1\"}").unwrap();
        writer.start_file("../escaped.json", options).unwrap();
        writer.write_all(b"{}").unwrap();
        writer.finish().unwrap().into_inner()
    };
    fs::write(scratch.join("Slip.bzf"), bad).unwrap();
    let (code, text) = bzf(&["unpack", &path("Slip.bzf"), &path("slipped/into")]);
    assert_eq!(code, Some(2), "{text}");
    assert!(!scratch.join("slipped").exists() && !scratch.join("escaped.json").exists());
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn the_program_gives_a_buildings_solids() {
    // Run from the repository's root, a building document's path is the one the expected solids name it by, and the
    // program writes the file as published.
    let root = examples().join("..");
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_bzf")).current_dir(&root).args(args).output().unwrap();
        (output.status.code(), String::from_utf8_lossy(&output.stdout).into_owned())
    };
    for (name, id) in [("haus-am-hang", "019a5e00"), ("werkstatt-am-bach", "019a5e01"), ("anbau-mit-gaube", "019a5e02")]
    {
        let document = format!("examples/{name}/Daten/buildings/{id}-0000-7000-8000-000000000002.json");
        let (code, text) = run(&["solids", &document]);
        assert_eq!(code, Some(0), "{text}");
        assert_eq!(text, fs::read_to_string(examples().join(format!("solids/{name}.json"))).unwrap(), "{name}");
    }
    // In a project the document is named by its path in the project.
    let (code, text) = bzf(&["solids", &examples().join("Haus am Hang.bzf").to_string_lossy()]);
    assert_eq!(code, Some(0), "{text}");
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["building"], BUILDING);
    assert!(file["solids"].as_array().is_some_and(|s| !s.is_empty()));
    let folder = examples().join("werkstatt-am-bach").to_string_lossy().into_owned();
    let (code, text) = bzf(&["solids", &folder, "--building", "Daten/buildings/none.json"]);
    assert_eq!(code, Some(2), "{text}");
}
