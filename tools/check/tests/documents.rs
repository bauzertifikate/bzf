//! The BZF schemas: valid JSON Schema 2020-12, open by design, and checked against positive and negative fixtures.
//! The example projects are always checked. Implementations can additionally provide generated documents through
//! BZF_DOCUMENTS: building/, project/, plan-state/ and plan-import/ contain JSON documents, result/ result records
//! where an implementation writes them; folders/ contains
//! project folders with their project file (.bzfproj, or .bzf as edition 0.1 named it), a .bauzertifikate store,
//! Daten/received.json and Versendet/ issue records.
//!
//! In the examples, the result records under Ergebnisse/ and the issues are also checked against the documents they
//! name by hash. Canonical JSON, the hashes and the rules between documents are the `bzf` library's (../bzf), the
//! same code the `bzf` program checks a project with.

use bzf::canonical::{canonical, hash};
use bzf::project::{dangling, inconsistent, later_state, not_as_calculated, not_current as stale, not_the_roadmaps};
use bzf::{variant, way_back};
use jsonschema::{Draft, Registry, Validator};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const BASE: &str = "https://bauzertifikate.de/schema/bzf/1/";

/// The schemas with their status and, for the documents under `Daten/` and the result records, their class; the
/// stable ones first.
const SCHEMAS: [(&str, &str, Option<&str>); 16] = [
    ("bzf", "stable", None),
    ("revision", "stable", None),
    ("received", "stable", Some("building")),
    ("versand", "stable", None),
    ("project", "stable", Some("building")),
    ("common", "stable", None),
    ("building", "draft", Some("building")),
    ("plan-state", "draft", Some("building")),
    ("plan-import", "draft", Some("building")),
    ("roadmap", "draft", Some("building")),
    ("consumption", "draft", Some("building")),
    ("costs", "draft", Some("commercial")),
    ("party", "draft", Some("party")),
    ("result", "draft", Some("building")),
    ("variant", "draft", Some("building")),
    ("item-values", "draft", Some("building")),
];

/// The schema of a document under `Daten/` by its path, as a reader finds it; none for the apps' own documents.
fn schema_of(path: &str) -> Option<&'static str> {
    let folders =
        [("buildings/", "building"), ("plans/", "plan-state"), ("imports/", "plan-import"), ("roadmaps/", "roadmap")]
            .into_iter()
            .chain([("costs/", "costs"), ("consumption/", "consumption"), ("parties/", "party")])
            .chain([("variants/", "variant")]);
    match path {
        "project.json" => Some("project"),
        "received.json" => Some("received"),
        _ => folders.into_iter().find(|(folder, _)| path.starts_with(folder)).map(|(_, schema)| schema),
    }
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/bzf/1")
}

fn read(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A head or an object of the store, if it is all there: one a sync is still writing is not JSON yet, and the store
/// waits for it as for one that is missing.
fn arrived(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Every schema, registered under its `$id`, so references resolve without the network.
fn registry() -> Registry<'static> {
    let mut registry = Registry::new();
    for (name, _, _) in SCHEMAS {
        registry = registry.add(format!("{BASE}{name}.json"), read(&dir().join(format!("{name}.json")))).unwrap();
    }
    registry.prepare().unwrap()
}

/// Validators by what they validate: a schema's name, or `revision#/$defs/head`.
struct Schemas {
    validators: BTreeMap<String, Validator>,
}

impl Schemas {
    fn new() -> Schemas {
        let registry = registry();
        let mut validators = BTreeMap::new();
        let targets = SCHEMAS
            .iter()
            .map(|(name, _, _)| name.to_string())
            .chain(["revision#/$defs/head", "revision#/$defs/device"].map(String::from));
        for target in targets {
            let url = match target.split_once('#') {
                Some((name, pointer)) => format!("{BASE}{name}.json#{pointer}"),
                None => format!("{BASE}{target}.json"),
            };
            let validator = jsonschema::options()
                .with_draft(Draft::Draft202012)
                .with_registry(&registry)
                .should_validate_formats(true)
                .build(&json!({ "$ref": url }))
                .unwrap_or_else(|e| panic!("{target}: {e}"));
            validators.insert(target, validator);
        }
        Schemas { validators }
    }

    /// What is wrong with `doc` as a `target`, once each conflict two writers left in it is settled by its first value
    /// (as the apps read it).
    fn errors(&self, target: &str, doc: &Value) -> Vec<String> {
        let doc = settled(doc.clone());
        self.validators[target].iter_errors(&doc).map(|e| format!("{}: {e}", e.instance_path())).collect()
    }
}

/// `value` with every `{"$conflict": {"values": [a, …]}}` replaced by `a`; a member settled by `null` left out.
fn settled(value: Value) -> Value {
    // A conflict: settled by the model's value where a re-import named it, else by the first.
    fn first(value: &Value) -> Option<Value> {
        let conflict = value.get("$conflict")?.as_object()?;
        conflict.get("model").cloned().or_else(|| conflict.get("values")?.as_array()?.first().cloned())
    }
    // Settled by a removed value: the member or entry is left out.
    let removed = |v: &Value| first(v).is_some_and(|f| f.is_null());
    if let Some(f) = first(&value) {
        return settled(f);
    }
    match value {
        Value::Object(map) => {
            Value::Object(map.into_iter().filter(|(_, v)| !removed(v)).map(|(k, v)| (k, settled(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().filter(|v| !removed(v)).map(settled).collect()),
        other => other,
    }
}

#[test]
fn the_schemas_are_valid_and_open() {
    for (name, status, class) in SCHEMAS {
        let schema = read(&dir().join(format!("{name}.json")));
        jsonschema::meta::validate(&schema).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(schema["$schema"], "https://json-schema.org/draft/2020-12/schema", "{name}");
        assert_eq!(schema["$id"], format!("{BASE}{name}.json"), "{name}: named by its place");
        assert_eq!(schema["x-bzf-status"], status, "{name}");
        assert_eq!(schema.get("x-bzf-class").and_then(Value::as_str), class, "{name}: where it may go");
        // Open by design: every object that lists properties keeps the ones it doesn't list.
        let mut closed = Vec::new();
        walk(&schema, &mut String::new(), &mut |pointer, s| {
            if s.get("type") == Some(&json!("object"))
                && s.get("properties").is_some()
                && s.get("additionalProperties") != Some(&json!(true))
            {
                closed.push(pointer.to_string());
            }
        });
        assert!(closed.is_empty(), "{name}: objects without additionalProperties: true at {closed:?}");
    }
    let names: Vec<String> =
        fs::read_dir(dir()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    assert_eq!(names.len(), SCHEMAS.len(), "no schema left unchecked: {names:?}");
    Schemas::new();
}

/// Calls `f` on every subschema of `schema` with its JSON pointer.
fn walk(schema: &Value, pointer: &mut String, f: &mut impl FnMut(&str, &Value)) {
    match schema {
        Value::Object(map) => {
            f(pointer, schema);
            for (key, value) in map {
                let len = pointer.len();
                pointer.push('/');
                pointer.push_str(key);
                walk(value, pointer, f);
                pointer.truncate(len);
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                let len = pointer.len();
                pointer.push_str(&format!("/{i}"));
                walk(item, pointer, f);
                pointer.truncate(len);
            }
        }
        _ => {}
    }
}

const ID: &str = "0193a1b2-7c4d-7e5f-8a9b-0c1d2e3f4a5b";
const HASH: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

fn building(storey: Value) -> Value {
    json!({"schema": "1.0", "id": ID, "parts": [{"id": ID, "storeys": [storey]}]})
}

/// A roadmap of one step with one measure making `change`.
fn roadmap(change: Value) -> Value {
    json!({"schema": "1.0", "id": ID, "building": ID, "steps": [{"id": ID, "measures": [{"id": ID, "changes": [change]}]}]})
}

#[test]
fn known_values_are_checked_and_newer_ones_kept() {
    let s = Schemas::new();
    let wall = |extra: Value| {
        let mut wall = json!({"id": ID, "line": [[0, 0], [10000, 0]]});
        wall.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        building(json!({"id": ID, "level": 0, "walls": [wall]}))
    };
    let space =
        |condition: Value| building(json!({"id": ID, "level": 0, "spaces": [{"id": ID, "condition": condition}]}));
    let valid = [
        ("building", wall(json!({}))),
        // Values and fields a newer writer added.
        (
            "building",
            wall(json!({"phase": "planned", "placement": {"sense": "centre", "reference": "core"}, "fire": "F90"})),
        ),
        ("building", space(json!({"kind": "heated", "zone": "Wohnen", "profile": "Wohnen 2030"}))),
        ("building", space(json!({"kind": "semiHeated", "temperature": 15}))),
        ("building", space(json!({"kind": "unheated", "space": "wintergarten"}))),
        // A conflict is checked once settled.
        ("building", wall(json!({"exterior": {"$conflict": {"base": false, "values": [true, false]}}}))),
        // A document of a newer major version only says which.
        ("building", json!({"schema": "2.0", "walls": "elsewhere"})),
        (
            "project",
            json!({"schema": "1.0", "id": ID, "frame": {"north": 74.29, "crs": "EPSG:25832", "epoch": 2016.0}}),
        ),
        ("bzf", json!({"format": "bzf/1", "project": ID, "created": "2026-11-06T10:12:00+01:00"})),
        ("bzf", json!({"format": "bzf/2", "project": "anything a newer store calls an id"})),
        ("revision", json!({"format": "bzf/1.4", "tree": {"buildings/b.json": HASH}, "parents": [], "signature": {}})),
        ("revision", json!({"format": "bzf/2.0", "objects": {}})),
        // A revision that carried a roadmap step into the building names it.
        ("revision", json!({"format": "bzf/1", "tree": {"buildings/b.json": HASH}, "appliedSteps": [ID]})),
        // The parts a renovation roadmap and an energy performance certificate take, a newer change and system kept.
        (
            "building",
            json!({"schema": "1.1", "id": ID, "systems": [{"id": ID, "kind": "fuelCell", "carrier": "hydrogen"}]}),
        ),
        ("roadmap", roadmap(json!({"op": "split", "target": ID}))),
        ("roadmap", roadmap(json!({"op": "set", "target": ID, "field": "phase", "value": "demolished"}))),
        // A result: figures per state, the documents it was made from, what was assumed; a newer kind of result kept.
        (
            "result",
            json!({"schema": "1.0", "time": "2026-11-06T10:00:00+01:00", "type": "daylight", "figures": [{"state": "current", "energyNeed": 131}],
                "inputs": {"buildings/b.json": HASH}, "choices": [{"id": "partial-heating", "value": false}],
                "assumptions": [{"quantity": "Verschattungsfaktor der Fenster", "value": "0,9", "item": ID}]}),
        ),
        ("result", json!({"schema": "2.0", "figures": "elsewhere"})),
        // An issue names the result it issued, and a head the documents a result file was made from.
        (
            "versand",
            json!({"revision": HASH, "to": "x", "time": "2026-11-06T10:00:00+01:00", "files": [], "result": HASH}),
        ),
        (
            "revision#/$defs/head",
            json!({"device": "d", "app": "aufmass", "results": {"Aufmass/mengen.xlsx": {"sha256": HASH, "revision": HASH, "inputs": {"buildings/b.json": HASH}}}}),
        ),
    ];
    for (target, doc) in valid {
        let errors = s.errors(target, &doc);
        assert!(errors.is_empty(), "{target} {doc}: {errors:?}");
    }
    let invalid = [
        ("building", wall(json!({"line": [[0, 0]]}))),
        ("building", wall(json!({"line": [[0, 0], [1000.5, 0]]}))),
        ("building", wall(json!({"id": "EG-W07"}))),
        ("building", wall(json!({"exterior": "ja"}))),
        ("building", wall(json!({"phase": 3}))),
        ("building", space(json!({"kind": "heated", "zone": 3}))),
        ("building", space(json!({"kind": "unheated"}))),
        ("building", json!({"schema": "1.0"})),
        ("building", json!({"schema": "eins", "id": ID})),
        ("project", json!({"schema": "1.0", "id": ID})),
        ("plan-state", json!({"schema": "1.0", "id": ID, "files": [{"hash": "eg.dwg", "name": "eg.dwg"}]})),
        ("bzf", json!({"format": "bzf/1", "project": ID})),
        ("bzf", json!({"format": "zip", "project": ID})),
        ("revision", json!({"format": "bzf/1", "parents": []})),
        ("revision", json!({"format": "bzf/1", "tree": {"a.json": "x"}})),
        ("revision", json!({"format": "bzf/1", "tree": {"buildings/b.json": HASH}, "appliedSteps": ["Schritt 1"]})),
        ("received", json!({"files": [{"id": ID, "name": "eg.dwg", "folder": "Zeichnungen"}]})),
        ("versand", json!({"revision": HASH, "to": "Familie Müller", "time": "gestern", "files": []})),
        (
            "versand",
            json!({"revision": HASH, "to": "x", "time": "2026-11-06T10:00:00+01:00", "files": [], "figures": [{"class": "D"}]}),
        ),
        ("building", json!({"schema": "1.1", "id": ID, "systems": [{"id": ID, "carrier": "naturalGas"}]})),
        ("building", json!({"schema": "1.1", "id": ID, "systems": [{"id": ID, "kind": "boiler", "coverage": 1.5}]})),
        ("result", json!({"schema": "1.0", "time": "2026-11-06T10:00:00+01:00", "figures": [{"state": "current"}]})),
        (
            "result",
            json!({"schema": "1.0", "time": "2026-11-06T10:00:00+01:00", "figures": [{"energyNeed": 131}], "inputs": {}}),
        ),
        (
            "result",
            json!({"schema": "1.0", "time": "2026-11-06T10:00:00+01:00", "figures": [], "inputs": {"buildings/b.json": "b"}}),
        ),
        (
            "result",
            json!({"schema": "1.0", "time": "2026-11-06T10:00:00+01:00", "figures": [], "inputs": {}, "assumptions": [{"value": "0,9"}]}),
        ),
        (
            "versand",
            json!({"revision": HASH, "to": "x", "time": "2026-11-06T10:00:00+01:00", "files": [], "result": "Bilanz"}),
        ),
        ("roadmap", roadmap(json!({"op": "set", "target": ID, "value": 1}))),
        ("roadmap", roadmap(json!({"op": "add", "into": ID, "list": "systems", "item": {"kind": "heatPump"}}))),
        ("costs", json!({"schema": "1.0", "id": ID, "measures": []})),
        ("party", json!({"schema": "1.0", "id": ID, "consents": [{"id": ID, "to": "Zimmerei"}]})),
        (
            "consumption",
            json!({"schema": "1.0", "id": ID, "building": ID, "periods": [{"from": "2025-01-01", "to": "2025-12-31", "amount": 1}]}),
        ),
    ];
    for (target, doc) in invalid {
        assert!(!s.errors(target, &doc).is_empty(), "{target} {doc} passed");
    }
}

/// A building with one construction of `layers`.
fn construction(layers: Value) -> Value {
    json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "layers": layers}]})
}

/// A consumption document with one period of gas from the meter `ID`, with `extra` fields.
fn period(extra: Value) -> Value {
    let mut period = json!({"meter": ID, "from": "2025-01-01", "to": "2025-12-31", "amount": 2105, "unit": "m3"});
    period.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    json!({"schema": "1.1", "id": ID, "building": ID,
        "meters": [{"id": ID, "carrier": "naturalGas", "services": ["heating", "hotWater"]}], "periods": [period]})
}

/// A costs document with one measure's costs.
fn costs(measure: Value) -> Value {
    json!({"schema": "1.1", "id": ID, "roadmap": ID, "measures": [measure]})
}

/// The additions of edition 0.4: the change op `app`, a source on money and on funding, the consumption period's
/// calorific basis and value, wood type and hot-water share, and a layer's parts, air and μ.
#[test]
fn the_additions_of_0_4_are_checked() {
    let s = Schemas::new();
    let app = |app: Value, change: Value| roadmap(json!({"op": "app", "app": app, "change": change}));
    let rafters = json!([
        {"material": {"name": "Dachziegel und Lattung"}, "thickness": 0.06, "air": "wellVentilated"},
        {"material": {"name": "Unterdeckbahn", "mu": 1}, "thickness": 0.0005},
        {"material": {"name": "Sparren mit Mineralwolle"}, "thickness": 0.18, "parts": [
            {"fraction": 0.88, "material": {"name": "Mineralwolle WLS 035", "lambda": 0.035, "mu": 1}},
            {"fraction": 0.12, "material": {"name": "Konstruktionsvollholz", "lambda": 0.13, "density": 500, "mu": [20, 50]}}
        ]},
        {"material": {"name": "Luftschicht der Installationsebene"}, "thickness": 0.04, "air": "slightlyVentilated", "airOpenings": 800},
        {"material": {"name": "Holzbalken"}, "thickness": 0.18, "parts": [
            {"fraction": 0.1, "material": {"name": "Holzbalken", "lambda": 0.13}},
            {"fraction": 0.9, "material": {"name": "Luft"}, "air": "unventilated"}
        ]},
        {"material": {"name": "Gipskarton", "lambda": 0.25, "mu": 8}, "thickness": 0.0125}
    ]);
    let valid = [
        ("roadmap", app(json!("energieberatung"), json!({"change": "setPlant", "slot": "heatingDistribution"}))),
        // An app the reader does not know, and a payload of any shape the app gives it.
        ("roadmap", app(json!("kalkulation"), json!({}))),
        // A newer op is still kept.
        ("roadmap", roadmap(json!({"op": "move", "target": ID, "by": [0, 50]}))),
        (
            "costs",
            costs(json!({"measure": ID,
                "investment": {"amount": 32000, "source": {"file": HASH, "note": "Angebot vom 28.10.2026"}},
                "anywayCosts": {"amount": 9000, "source": {"note": "geschätzt"}},
                "funding": [{"programme": "BEG EM", "rate": 0.2, "amount": {"amount": 4600},
                    "source": {"note": "BEG EM, Richtlinie vom 17.07.2026"}}]})),
        ),
        ("consumption", period(json!({"calorificBasis": "gross", "calorificValue": 10.64}))),
        ("consumption", period(json!({"calorificBasis": "net"}))),
        ("consumption", period(json!({"unit": "kWh", "amount": 22400, "calorificBasis": "gross", "hotWater": 3100}))),
        ("consumption", period(json!({"unit": "l", "amount": 2100, "hotWater": 2950, "hotWaterUnit": "kWh"}))),
        ("consumption", period(json!({"unit": "rm", "amount": 8, "woodType": "hardwood"}))),
        // Values a newer writer added.
        ("consumption", period(json!({"calorificBasis": "de:brennwert-2027", "woodType": "birch"}))),
        ("building", construction(rafters)),
        ("building", construction(json!([{"material": {"name": "Luft"}, "thickness": 0.02, "air": "partlyClosed"}]))),
        // Walls between parts, roof openings and dormers, plus newer open values.
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{
                "id": ID,
                "storeys": [{"id": ID, "level": 0, "walls": [
                    {"id": ID, "line": [[0, 0], [5000, 0]], "exterior": false, "between": ID}
                ]}],
                "roofOpenings": [
                    {"id": ID, "host": ID, "at": [2000, 3000], "width": 780, "height": 1400, "kind": "roofWindow",
                     "uValue": 1.3, "gValue": 0.55, "lightTransmittance": 0.72, "glazing": "triple", "frame": "wood", "shading": "externalBlinds"},
                    {"id": ID, "at": [5000, 3000], "width": 1000, "height": 1000, "angle": 45, "kind": "smokeVent"}
                ],
                "dormers": [
                    {"id": ID, "kind": "shed", "outline": [[1000, 500], [3000, 500], [3000, 2500], [1000, 2500]],
                     "eaves": 4800, "top": 5200, "host": ID, "frontConstruction": ID, "cheekConstruction": ID, "roofConstruction": ID,
                     "openings": [{"id": ID, "side": "front", "offset": 400, "bottom": 3600, "width": 1200, "height": 1000, "uValue": 1.1}]},
                    {"id": ID, "kind": "hip", "outline": [[4000, 500], [6000, 500], [6000, 2500], [4000, 2500]],
                     "bottom": 3200, "eaves": 4800, "top": 5500, "hipRun": 800},
                    {"id": ID, "kind": "barrel", "outline": [[7000, 500], [9000, 500], [9000, 2500], [7000, 2500]], "eaves": 4800,
                     "openings": [{"id": ID, "side": "back", "offset": 100, "bottom": 3500, "width": 500, "height": 500}]}
                ]
            }]}),
        ),
    ];
    for (target, doc) in valid {
        let errors = s.errors(target, &doc);
        assert!(errors.is_empty(), "{target} {doc}: {errors:?}");
    }
    let layer = |layer: Value| construction(json!([layer]));
    let invalid = [
        // An app change names its app and carries an object.
        ("roadmap", roadmap(json!({"op": "app", "change": {}}))),
        ("roadmap", app(json!(""), json!({}))),
        ("roadmap", app(json!("energieberatung/energy.json"), json!({}))),
        ("roadmap", app(json!(".bauzertifikate"), json!({}))),
        ("roadmap", app(json!("energieberatung"), json!("addLayers"))),
        ("roadmap", roadmap(json!({"op": "app", "app": "energieberatung"}))),
        ("costs", costs(json!({"measure": ID, "investment": {"amount": 900, "source": "Angebot"}}))),
        (
            "costs",
            costs(json!({"measure": ID, "funding": [{"programme": "BEG EM", "source": {"file": "Richtlinie.pdf"}}]})),
        ),
        ("consumption", period(json!({"calorificValue": 10.64}))),
        ("consumption", period(json!({"calorificBasis": "gross", "calorificValue": 0}))),
        ("consumption", period(json!({"calorificBasis": true}))),
        ("consumption", period(json!({"woodType": 3}))),
        ("consumption", period(json!({"hotWater": -1}))),
        ("consumption", period(json!({"hotWaterUnit": "kWh"}))),
        ("building", layer(json!({"material": {"name": "Holz", "mu": 0.5}, "thickness": 0.1}))),
        ("building", layer(json!({"material": {"name": "Holz", "mu": [20]}, "thickness": 0.1}))),
        ("building", layer(json!({"material": {"name": "Holz", "mu": [20, 50, 80]}, "thickness": 0.1}))),
        ("building", layer(json!({"material": {"name": "Holz", "mu": "20/50"}, "thickness": 0.1}))),
        (
            "building",
            layer(
                json!({"material": {"name": "Sparren"}, "thickness": 0.18, "parts": [{"fraction": 1, "material": {"name": "Holz"}}]}),
            ),
        ),
        (
            "building",
            layer(
                json!({"material": {"name": "Sparren"}, "thickness": 0.18, "parts": [{"fraction": 0.9, "material": {"name": "Holz"}}, {"material": {"name": "Luft"}}]}),
            ),
        ),
        (
            "building",
            layer(
                json!({"material": {"name": "Sparren"}, "thickness": 0.18, "parts": [{"fraction": 0, "material": {"name": "Holz"}}, {"fraction": 1, "material": {}}]}),
            ),
        ),
        ("building", layer(json!({"material": {"name": "Luft"}, "thickness": 0.04, "air": 1}))),
        ("building", layer(json!({"material": {"name": "Luft"}, "thickness": 0.04, "airOpenings": 800}))),
        (
            "building",
            layer(
                json!({"material": {"name": "Luft"}, "thickness": 0.04, "air": "slightlyVentilated", "airOpenings": -1}),
            ),
        ),
        // Invalid wall.between, roofOpenings and dormers.
        (
            "building",
            building(
                json!({"id": ID, "level": 0, "walls": [{"id": ID, "line": [[0, 0], [5000, 0]], "between": "W2"}]}),
            ),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "roofOpenings": [{"id": ID, "width": 780, "height": 1400}]}]}),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "roofOpenings": [{"id": ID, "at": [1000, 2000], "width": 780, "height": 1400, "uValue": 0}]}]}),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "roofOpenings": [{"id": ID, "at": [1000, 2000], "width": 780.5, "height": 1400}]}]}),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "dormers": [{"id": ID, "kind": "shed", "eaves": 4800}]}]}),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "dormers": [{"id": ID, "kind": "hip", "outline": [[0, 0], [2000, 0], [2000, 2000], [0, 2000]], "eaves": 4800, "top": 5500, "hipRun": 0}]}]}),
        ),
        (
            "building",
            json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "dormers": [{"id": ID, "kind": "flat", "outline": [[0, 0], [2000, 0], [2000, 2000], [0, 2000]], "eaves": 4800,
                "openings": [{"id": ID, "offset": 400, "width": 1000, "height": 1000}]}]}]}),
        ),
    ];
    for (target, doc) in invalid {
        assert!(!s.errors(target, &doc).is_empty(), "{target} {doc} passed");
    }
}

/// What a reader of the released edition `name` finds wrong with a document, by that edition's schemas as they were frozen
/// (`tests/edition-<name>/`): none, where it keeps what it does not know and reads on.
fn edition(name: &str) -> impl Fn(&str, &Value) -> Vec<String> {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/edition-{name}"));
    let mut registry = Registry::new();
    for entry in fs::read_dir(&old).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        registry = registry.add(format!("{BASE}{name}"), read(&old.join(&name))).unwrap();
    }
    let registry = registry.prepare().unwrap();
    move |schema: &str, doc: &Value| {
        let validator = jsonschema::options()
            .with_draft(Draft::Draft202012)
            .with_registry(&registry)
            .should_validate_formats(true)
            .build(&json!({ "$ref": format!("{BASE}{schema}.json") }))
            .unwrap();
        validator.iter_errors(doc).map(|e| format!("{}: {e}", e.instance_path())).collect()
    }
}

/// The addition of edition 0.5: a roof as drawn with its slopes (`roofSlopes`), which a system's `on` may name.
#[test]
fn the_roof_slopes_of_0_5_are_checked() {
    let s = Schemas::new();
    let gable =
        json!({"kind": "gable", "rect": {"x": [0, 10000], "y": [0, 8000]}, "ridge": "x", "eaves": 2750, "top": 5875});
    let part = |slopes: Value| {
        json!({"schema": "1.3", "id": ID, "parts": [{"id": ID, "roof": gable, "roofSlopes": slopes}],
            "systems": [{"id": ID, "kind": "photovoltaic", "peakPower": 5, "on": "019a5e00-0000-7000-8000-0000000000f2"}]})
    };
    let south = json!({"id": "019a5e00-0000-7000-8000-0000000000f2", "plane": {"points": [[0, 0, 2750], [10000, 0, 2750], [0, 4000, 5875]]}});
    let valid = [
        part(json!([south])),
        part(json!([south, {"id": "019a5e00-0000-7000-8000-0000000000f3",
            "plane": {"points": [[0, 8000, 2750], [0, 4000, 5875], [10000, 8000, 2750]]}}])),
        // A field a newer writer added to a slope is kept.
        part(
            json!([{"id": "019a5e00-0000-7000-8000-0000000000f2", "plane": {"points": [[0, 0, 2750], [10000, 0, 2750], [0, 4000, 5875]]}, "label": "Süd"}]),
        ),
        part(json!([])),
    ];
    // A reader of edition 0.4.0 keeps the slopes as fields it does not know: the documents are valid under its schemas.
    let released = edition("0.4.0");
    for doc in valid {
        let errors = s.errors("building", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
        let errors = released("building", &doc);
        assert!(errors.is_empty(), "{doc} under 0.4.0: {errors:?}");
    }
    let invalid = [
        part(json!([{"id": "019a5e00-0000-7000-8000-0000000000f2"}])),
        part(json!([{"plane": {"points": [[0, 0, 2750], [10000, 0, 2750], [0, 4000, 5875]]}}])),
        part(json!([{"id": "S1", "plane": {"points": [[0, 0, 2750], [10000, 0, 2750], [0, 4000, 5875]]}}])),
        part(
            json!([{"id": "019a5e00-0000-7000-8000-0000000000f2", "plane": {"points": [[0, 0, 2750], [10000, 0, 2750]]}}]),
        ),
        part(
            json!([{"id": "019a5e00-0000-7000-8000-0000000000f2", "plane": {"points": [[0, 0, 2750.5], [10000, 0, 2750], [0, 4000, 5875]]}}]),
        ),
        part(json!({"id": "019a5e00-0000-7000-8000-0000000000f2"})),
    ];
    for doc in invalid {
        assert!(!s.errors("building", &doc).is_empty(), "{doc} passed");
    }
}

/// A building with one storey holding `spaces`, and one construction whose single layer is `layer`.
fn facts(spaces: Value, layer: Value) -> Value {
    json!({"schema": "1.2", "id": ID,
        "parts": [{"id": ID, "storeys": [{"id": ID, "level": 0, "spaces": spaces}]}],
        "constructions": [{"id": ID, "layers": [layer]}]})
}

/// The facts of 0.4 that one building feeds an energy balance and a life-cycle assessment with: a product's
/// declarations by their datasets, a layer's id, evidence and classifications on any item, the stated space, a
/// construction's documented U-value and its row of the Bek. 2020, a shaft (installation or lift, a newer kind kept).
#[test]
fn the_facts_of_0_4_are_checked() {
    let s = Schemas::new();
    let wool = |declarations: Value| {
        let layer = json!({"material": {"name": "Mineralwolle",
            "product": {"name": "Klemmfilz 040", "epd": "https://example.org/epd", "declarations": declarations}},
            "thickness": 0.14});
        facts(json!([]), layer)
    };
    let plain = json!({"id": ID, "material": {"name": "Beton"}, "thickness": 0.2});
    let space = |extra: Value| {
        let mut space = json!({"id": ID});
        space.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        facts(json!([space]), plain.clone())
    };
    let evidence = |entries: Value| space(json!({"area": 12.5, "evidence": entries}));
    let valid = [
        // A dataset by its UUID with every field, one by its code, and one of a database a newer writer knows.
        wool(json!([
            {"database": "de:oekobaudat", "uuid": "6f1c2a90-4b3e-4d7a-9c55-2e8b1d0a7f31", "version": "00.03.000",
             "release": "2024-I", "standard": "EN 15804+A2", "unit": "m3", "amount": 1, "url": "https://example.org/epd",
             "file": HASH},
            {"database": "de:qng-rechenwerte", "code": "3.4.", "release": "v1.3", "standard": "EN 15804+A1", "unit": "m3"},
            {"database": "se:boverket", "code": "10000000001", "standard": "EN 15804+A3"}
        ])),
        json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "layers": [plain],
            "classifications": [{"scheme": "de:din276:2018-12", "value": "331"}],
            "evidence": [{"fields": ["/layers/0/thickness"], "kind": "measured", "note": "Bohrkern"}]}]}),
        // Drawn, bounded and stated spaces with their uses; a stated space within a bounded one.
        facts(
            json!([
                {"id": ID, "seed": [2000, 1500], "use": "NUF 2",
                 "classifications": [{"scheme": "de:din18599-10:2025-10", "value": "1"}, {"scheme": "de:bwz", "value": "1310"}]},
                {"id": ID, "outline": [[0, 0], [4000, 0], [4000, 3000]], "classifications": [{"scheme": "de:din18599-10:2025-10", "value": "3"}]},
                {"id": ID, "area": 140.0, "within": ID, "use": "NUF 2"},
                {"id": ID, "area": 1180.0, "classifications": [{"scheme": "office:raumschluessel", "value": "B-03"}]}
            ]),
            plain.clone(),
        ),
        // Every kind of evidence, a newer one, a pointer that escapes `~` and `/`, and one for the whole item.
        evidence(json!([
            {"fields": ["/area"], "kind": "document", "file": HASH, "note": "Raumprogramm"},
            {"fields": ["/area"], "kind": "model"}, {"fields": ["/area"], "kind": "delivered"},
            {"fields": ["/area"], "kind": "measured"}, {"fields": ["/area"], "kind": "product"},
            {"fields": ["/a~1b", "/c~0d"], "kind": "statement"}, {"kind": "witnessed"}
        ])),
        // Classifications and evidence on items of every kind.
        json!({"schema": "1.2", "id": ID, "classifications": [{"scheme": "de:bwz", "value": "1310"}],
            "evidence": [{"fields": ["/year"], "kind": "document"}], "year": 1995,
            "parts": [{"id": ID, "classifications": [], "evidence": [],
                "storeys": [{"id": ID, "level": 0, "classifications": [], "evidence": [],
                    "walls": [{"id": ID, "line": [[0, 0], [5000, 0]], "classifications": [{"scheme": "de:din276", "value": "331"}],
                        "evidence": [{"fields": ["/line"], "kind": "measured"}]}],
                    "slabs": [{"id": ID, "outline": [[0, 0], [1, 0], [1, 1]], "top": 0, "classifications": [], "evidence": []}],
                    "openings": [{"id": ID, "host": ID, "offset": 0, "width": 1, "height": 1, "classifications": [], "evidence": []}],
                    "elements": [{"id": ID, "classifications": [], "evidence": []}]}],
                "roofs": [{"id": ID, "plate": {"plane": {"points": [[0, 0, 0], [1, 0, 0], [0, 1, 0]]}, "outline": [[0, 0], [1, 0], [1, 1]]},
                    "classifications": [], "evidence": []}]}],
            "systems": [{"id": ID, "kind": "boiler", "classifications": [], "evidence": [{"fields": ["/output"], "kind": "product"}]}]}),
        // A construction's documented U-value with its proof, and its row of the Bek. 2020, a newer one kept.
        json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "layers": [plain], "uValue": 1.4,
            "classifications": [{"scheme": "de:bek2020", "value": "wand_hochlochziegel"}],
            "evidence": [{"fields": ["/uValue"], "kind": "document", "note": "Nachweis 1994"}]}]}),
        json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "uValue": 0.35,
            "classifications": [{"scheme": "de:bek2020", "value": "wand_lehmstein"}]}]}),
        // Shafts: drawn, stated, with and without their DIN 277 group, a newer kind kept.
        facts(
            json!([
                {"id": ID, "outline": [[0, 0], [2000, 0], [2000, 2200], [0, 2200]], "shaft": "lift", "use": "VF"},
                {"id": ID, "area": 0.6, "shaft": "installation", "use": "TF"},
                {"id": ID, "seed": [500, 500], "shaft": "installation"},
                {"id": ID, "seed": [900, 900], "shaft": "lightWell"}
            ]),
            plain.clone(),
        ),
    ];
    for doc in valid {
        let errors = s.errors("building", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
    }
    let invalid = [
        // A dataset reference names its database and exactly one of `uuid` and `code`, as text.
        wool(json!([{"uuid": "6f1c2a90-4b3e-4d7a-9c55-2e8b1d0a7f31"}])),
        wool(json!([{"database": "de:oekobaudat"}])),
        wool(json!([{"database": "de:oekobaudat", "uuid": "6f1c2a90-4b3e-4d7a-9c55-2e8b1d0a7f31", "code": "3.4."}])),
        wool(json!([{"database": "de:qng-rechenwerte", "code": 3.4}])),
        wool(json!([{"database": "de:qng-rechenwerte", "code": ""}])),
        wool(json!([{"database": "de:oekobaudat", "uuid": "6f1c2a90"}])),
        wool(json!([{"database": "de:oekobaudat", "code": "x", "amount": 1}])),
        wool(json!([{"database": "de:oekobaudat", "code": "x", "unit": "m3", "amount": 0}])),
        wool(json!([{"database": "de:oekobaudat", "code": "x", "file": "Klemmfilz.pdf"}])),
        wool(json!({"database": "de:oekobaudat", "code": "x"})),
        // A layer's id is an id.
        facts(json!([]), json!({"id": "Schicht 1", "material": {"name": "Beton"}, "thickness": 0.2})),
        // A classification names its scheme and value.
        space(json!({"seed": [0, 0], "classifications": [{"scheme": "de:din18599-10"}]})),
        space(json!({"seed": [0, 0], "classifications": [{"scheme": "", "value": "1"}]})),
        space(json!({"seed": [0, 0], "classifications": [{"scheme": "de:din18599-10", "value": 1}]})),
        // A construction's U-value is above zero.
        json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "uValue": 0}]}),
        json!({"schema": "1.2", "id": ID, "constructions": [{"id": ID, "uValue": "1,4"}]}),
        // Evidence has a kind, and its fields are pointers.
        evidence(json!([{"fields": ["/area"]}])),
        evidence(json!([{"fields": ["area"], "kind": "document"}])),
        evidence(json!([{"fields": [""], "kind": "document"}])),
        evidence(json!([{"fields": ["/a~2"], "kind": "document"}])),
        evidence(json!([{"fields": [], "kind": "document"}])),
        evidence(json!([{"fields": ["/area"], "kind": "document", "file": "Raumprogramm.pdf"}])),
        evidence(json!({"kind": "document"})),
        // A stated area only on a stated space, and only a stated space lies within another.
        space(json!({"seed": [0, 0], "area": 12.5})),
        space(json!({"outline": [[0, 0], [1, 0], [1, 1]], "area": 12.5})),
        space(json!({"area": 0})),
        space(json!({"within": ID})),
        space(json!({"seed": [0, 0], "within": ID})),
        // A shaft's kind is text.
        space(json!({"seed": [0, 0], "shaft": true})),
        space(json!({"seed": [0, 0], "shaft": 1})),
    ];
    for doc in invalid {
        assert!(!s.errors("building", &doc).is_empty(), "{doc} passed");
    }
}

/// The facts of 0.4 a balance by zones takes from a non-residential building: a space's occupancy and hot-water use,
/// the types of lamps, cooling units, fan coils, water heaters and steam generators, a lighting system's light
/// distribution and control, a ventilation unit's coils, humidification, humidity requirement and airflow control, a
/// cooling unit's or a cooling heat pump's output, compressor, its control, condenser and chilled water, an opening's
/// shading control, light redirection and solar-control glazing; a heating plant's balancing, pump control, circulation,
/// room temperature control, radiator placement and its generators' load sharing and order; a hall heater and a hall's
/// own emitters.
#[test]
fn the_zone_facts_of_0_4_are_checked() {
    let s = Schemas::new();
    let space = |extra: Value| {
        let mut space = json!({"id": ID, "seed": [1000, 1000]});
        space.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        building(json!({"id": ID, "level": 0, "spaces": [space]}))
    };
    let system = |extra: Value| {
        let mut sys = json!({"id": ID});
        sys.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        json!({"schema": "1.2", "id": ID, "systems": [sys]})
    };
    let opening = |extra: Value| {
        let mut o = json!({"id": ID, "host": ID, "offset": 500, "width": 1200, "height": 1400});
        o.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let mut roof = o.clone();
        roof.as_object_mut().unwrap().remove("offset");
        roof["at"] = json!([1000, 1000]);
        let mut dormer = o.clone();
        dormer.as_object_mut().unwrap().remove("host");
        dormer["bottom"] = json!(200);
        json!({"schema": "1.2", "id": ID, "parts": [{"id": ID,
            "storeys": [{"id": ID, "level": 0, "openings": [o]}], "roofOpenings": [roof],
            "dormers": [{"id": ID, "kind": "shed", "outline": [[0, 0], [2000, 0], [2000, 2000], [0, 2000]], "eaves": 4800,
                "top": 5500, "openings": [dormer]}]}]})
    };
    let valid = [
        // Occupancy and the hot-water use, newer ones kept.
        space(json!({"occupancy": "medium", "hotWaterUse": "showers"})),
        space(json!({"occupancy": "veryHigh", "hotWaterUse": "spa"})),
        space(
            json!({"classifications": [{"scheme": "de:din18599-10:2025-10", "value": "14"}], "hotWaterUse": "largeKitchenDishwasher"}),
        ),
        // Types are open text: lamps, cooling units, fan coils, hot-water heaters, a steam generator.
        system(json!({"kind": "lighting", "type": "ledBand", "power": 1.2})),
        system(json!({"kind": "coolingUnit", "type": "multiSplit", "output": 14.0, "compressorControl": "inverter"})),
        system(json!({"kind": "coolingUnit", "type": "chiller", "output": 42, "chilledWaterTemperature": 6,
            "compressor": "pistonScroll", "compressorControl": "stages", "condenser": "air"})),
        system(
            json!({"kind": "coolingUnit", "type": "chiller", "compressor": "magneticBearing", "condenser": "seaWater",
            "compressorControl": "hotGasBypass"}),
        ),
        system(
            json!({"kind": "emitters", "type": "fanCoil", "services": ["cooling"], "chilledWaterTemperature": 16.5}),
        ),
        system(json!({"kind": "electricHeater", "type": "instantaneousHydraulic", "services": ["hotWater"]})),
        system(json!({"kind": "electricHeater", "type": "steam", "carrier": "electricity"})),
        // A heat pump that also cools, with its cooling facts; a changeover network states both temperatures.
        system(json!({"kind": "heatPump", "type": "outdoorAir", "services": ["heating", "cooling"], "output": 30,
            "coolingOutput": 24, "seer": 4.4, "compressor": "pistonScroll", "condenser": "air", "chilledWaterTemperature": 16})),
        system(json!({"kind": "distribution", "services": ["heating", "cooling"], "flowTemperature": 35,
            "chilledWaterTemperature": 16})),
        // A lighting system's distribution and control, every member, none, and newer ones kept.
        system(json!({"kind": "lighting", "type": "led", "lightDistribution": "directIndirect",
            "lightingControl": {"daylight": "dimmedOffLatched", "presence": true, "constantLight": false, "separateDaylit": true}})),
        system(json!({"kind": "lighting", "lightingControl": {}})),
        system(json!({"kind": "lighting", "lightDistribution": "wallWasher",
            "lightingControl": {"daylight": "scene", "dali": true}})),
        // A unit's coils, humidification, humidity requirement and airflow control; newer values kept.
        system(
            json!({"kind": "ventilationUnit", "type": "supplyAndExhaust", "heatingCoil": true, "coolingCoil": false,
            "humidification": "evaporativeControlled", "humidityRequirement": "withTolerance", "airflowControl": "C3R",
            "variableAirflow": true}),
        ),
        system(json!({"kind": "ventilationUnit", "humidification": "ultrasonic", "humidityRequirement": "dewPoint",
            "airflowControl": "C7"})),
        // A heating plant: its distribution's balancing, pump and circulation, its emitters' room control and
        // placement, its generators' load sharing and order; newer values kept.
        system(
            json!({"kind": "distribution", "services": ["heating", "hotWater"], "balancing": "staticPerRadiatorAndGroup",
            "pumpControl": "variablePressure", "circulation": true}),
        ),
        system(json!({"kind": "distribution", "balancing": "byFlowMeters", "pumpControl": "proportionalPressure",
            "circulation": false})),
        system(json!({"kind": "emitters", "type": "radiators", "radiatorPlacement": "opaqueWall",
            "roomTemperatureControl": {"kind": "piControllerOptimised", "certified": true}})),
        system(json!({"kind": "emitters", "radiatorPlacement": "underWindow",
            "roomTemperatureControl": {"kind": "weatherAndRoom", "band": 1}})),
        system(json!({"kind": "emitters", "roomTemperatureControl": {}})),
        system(json!({"kind": "boiler", "sharing": "sequence", "switchingOrder": 1})),
        system(json!({"kind": "heatPump", "sharing": "bivalent", "switchingOrder": 2})),
        system(json!({"kind": "chp", "sharing": "cascade"})),
        // A hall heater of every listed type with its facts, and a newer one kept; a hall's own emitters.
        system(json!({"kind": "hallHeater", "type": "warmAir", "services": ["heating"], "carrier": "naturalGas",
            "output": 45, "count": 3, "condensing": true, "modulating": true, "fan": "radial", "airCirculation": "pi",
            "lowOutlet": false})),
        system(json!({"kind": "hallHeater", "type": "warmAir", "carrier": "heatingOil", "fan": "axial",
            "airCirculation": "none", "outlet": "horizontal", "lowOutlet": true})),
        system(json!({"kind": "hallHeater", "type": "darkRadiator", "carrier": "naturalGas", "output": 32, "count": 8,
            "condensing": false, "modulating": false, "grade": "improved"})),
        system(json!({"kind": "hallHeater", "type": "luminousRadiator", "carrier": "lpg", "radiationFactor": 0.62})),
        system(json!({"kind": "hallHeater", "type": "luminousIndirect", "carrier": "biomethane", "grade": "standard"})),
        system(json!({"kind": "hallHeater", "type": "catalyticRadiator", "fan": "crossFlow", "airCirculation": "vav",
            "outlet": "swirl", "grade": "premium"})),
        system(json!({"kind": "emitters", "type": "airHeater", "services": ["heating"], "count": 6, "outlet": "top",
            "airCirculation": "twoPoint", "lowOutlet": true, "motor": "ec"})),
        system(json!({"kind": "emitters", "type": "ceilingRadiantPanel", "grade": "simple", "wallDistance": true})),
        system(json!({"kind": "emitters", "type": "ceilingRadiantPanel", "grade": "standard", "wallDistance": false,
            "motor": "dc"})),
        // Shading, its control, light redirection and solar-control glazing on every kind of opening.
        opening(json!({"shading": "externalBlinds", "shadingControl": "daylightTracking", "lightRedirecting": true,
            "solarControl": true, "gValue": 0.3})),
        opening(json!({"shading": "internalBlinds", "shadingControl": "motorised", "lightRedirecting": false})),
        opening(json!({"shading": "rollerShutter", "shadingControl": "manual", "solarControl": false})),
        opening(json!({"shadingControl": "byWeatherStation"})),
        // The glazing's own U-value on every kind of opening, beside the opening's or alone.
        opening(json!({"uValue": 1.3, "glazingUValue": 0.7})),
        opening(json!({"glazingUValue": 1.1})),
    ];
    for doc in valid {
        let errors = s.errors("building", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
    }
    let invalid = [
        space(json!({"occupancy": 2})),
        space(json!({"hotWaterUse": 11})),
        space(json!({"hotWaterUse": ["showers"]})),
        system(json!({"kind": "lighting", "lightDistribution": 1})),
        system(json!({"kind": "lighting", "lightingControl": "presence"})),
        system(json!({"kind": "lighting", "lightingControl": {"presence": "ja"}})),
        system(json!({"kind": "lighting", "lightingControl": {"daylight": 3}})),
        system(json!({"kind": "lighting", "lightingControl": {"constantLight": 1}})),
        system(json!({"kind": "lighting", "lightingControl": {"separateDaylit": "nein"}})),
        system(json!({"kind": "ventilationUnit", "heatingCoil": "ja"})),
        system(json!({"kind": "ventilationUnit", "coolingCoil": 0})),
        system(json!({"kind": "ventilationUnit", "humidification": false})),
        system(json!({"kind": "ventilationUnit", "humidityRequirement": 50})),
        system(json!({"kind": "ventilationUnit", "airflowControl": 4})),
        system(json!({"kind": "ventilationUnit", "variableAirflow": "C2"})),
        system(json!({"kind": "coolingUnit", "compressor": ["screw"]})),
        system(json!({"kind": "coolingUnit", "compressorControl": 3})),
        system(json!({"kind": "coolingUnit", "condenser": true})),
        system(json!({"kind": "coolingUnit", "chilledWaterTemperature": "6/12"})),
        system(json!({"kind": "heatPump", "coolingOutput": -1})),
        system(json!({"kind": "heatPump", "coolingOutput": "24 kW"})),
        system(json!({"kind": "distribution", "balancing": true})),
        system(json!({"kind": "distribution", "pumpControl": 2})),
        system(json!({"kind": "distribution", "circulation": "ja"})),
        system(json!({"kind": "emitters", "roomTemperatureControl": "pController"})),
        system(json!({"kind": "emitters", "roomTemperatureControl": {"kind": 1}})),
        system(json!({"kind": "emitters", "roomTemperatureControl": {"certified": "ja"}})),
        system(json!({"kind": "emitters", "radiatorPlacement": ["glass"]})),
        system(json!({"kind": "boiler", "sharing": 1})),
        system(json!({"kind": "boiler", "switchingOrder": 0})),
        system(json!({"kind": "boiler", "switchingOrder": 1.5})),
        system(json!({"kind": "boiler", "switchingOrder": "1"})),
        system(json!({"kind": "hallHeater", "condensing": "ja"})),
        system(json!({"kind": "hallHeater", "modulating": 2})),
        system(json!({"kind": "hallHeater", "fan": true})),
        system(json!({"kind": "hallHeater", "airCirculation": false})),
        system(json!({"kind": "hallHeater", "outlet": ["top"]})),
        system(json!({"kind": "hallHeater", "lowOutlet": "ja"})),
        system(json!({"kind": "hallHeater", "grade": 2})),
        system(json!({"kind": "hallHeater", "radiationFactor": 0})),
        system(json!({"kind": "hallHeater", "radiationFactor": 1.2})),
        system(json!({"kind": "hallHeater", "radiationFactor": "0,55"})),
        system(json!({"kind": "emitters", "motor": 1})),
        system(json!({"kind": "emitters", "wallDistance": "ja"})),
        opening(json!({"shadingControl": true})),
        opening(json!({"lightRedirecting": "ja"})),
        opening(json!({"solarControl": "ja"})),
        opening(json!({"glazingUValue": 0})),
        opening(json!({"glazingUValue": "0,7"})),
    ];
    for doc in invalid {
        assert!(!s.errors("building", &doc).is_empty(), "{doc} passed");
    }

    // `bzf check` judges a system's field by the kinds the schema lists: its list is the schema's.
    let schema = read(&dir().join("building.json"));
    let listed = &schema["$defs"]["system"]["properties"]["kind"]["anyOf"][0]["enum"];
    assert_eq!(listed, &json!(bzf::facts::KINDS), "bzf::facts::KINDS is not the schema's list of kinds");
}

/// A building of one storey holding `extra` (components, walls, slabs) and a construction `ID`, with `top` at its
/// top level (installed, systems).
fn inventory(storey: Value, top: Value) -> Value {
    let mut storey_doc = json!({"id": ID, "level": 0});
    storey_doc.as_object_mut().unwrap().extend(storey.as_object().unwrap().clone());
    let mut doc = json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "storeys": [storey_doc]}],
        "constructions": [{"id": ID, "layers": [{"material": {"name": "Gipskarton"}, "thickness": 0.0125}]}]});
    doc.as_object_mut().unwrap().extend(top.as_object().unwrap().clone());
    doc
}

/// The inventory beyond layered items of 0.4: components and their bodies, curtain walls, constituents, a material's
/// source name, amounts as installed, building services, the kept solid on every item.
#[test]
fn the_inventory_of_0_4_is_checked() {
    let s = Schemas::new();
    let extrusion = json!({"kind": "extrusion", "profile": [[0, 0], [300, 0], [300, 300], [0, 300]], "at": [0, 0, 0], "length": 3000});
    let component = |extra: Value| {
        let mut c = json!({"id": ID, "kind": "column"});
        c.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        inventory(json!({"components": [c]}), json!({}))
    };
    let constituent =
        |c: Value| component(json!({"material": {"name": "Stahlbeton", "density": 2400, "constituents": [c]}}));
    let system = |extra: Value| {
        let mut sys = json!({"id": ID});
        sys.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        inventory(json!({}), json!({"systems": [sys]}))
    };
    let installed = |extra: Value| {
        let mut e = json!({"id": ID, "material": {"name": "Betonstahl B500B"}, "amount": 84200, "unit": "kg"});
        e.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        inventory(json!({}), json!({"installed": [e]}))
    };
    let valid = [
        // Every known kind, and a newer one; a component with nothing but its kind.
        component(json!({})),
        component(json!({"kind": "de:fertigteilbalkon"})),
        component(json!({"body": extrusion, "material": {"name": "Stahlbeton C30/37"}, "of": ID, "solid": ID,
            "quantities": [{"quantity": "netVolume", "value": 0.27, "unit": "m3"}, {"quantity": "weight", "value": 1, "unit": "lb"}],
            "classifications": [{"scheme": "de:din276:2018-12", "value": "343"}],
            "evidence": [{"fields": ["/quantities/0"], "kind": "document"}], "phase": "new", "year": 2027,
            "product": {"name": "Fertigteilstütze"}, "source": {"kind": "ifc", "ids": ["2O2Fr$t4X7Zf8NOew3FLOH"]},
            "sourceType": {"kind": "ifc", "ids": ["1Tp0StStb30x30Aa0Bb1Cc"], "texts": ["Stütze rechteckig:STB 30x30"]}})),
        // A body swept down, across or of a newer kind; a hollow section; a body as a string.
        component(json!({"body": {"kind": "extrusion", "profile": [[0, 0], [400, 0], [400, 400]], "at": [0, 0, -500],
            "direction": [0, 0, -1], "length": 6000}})),
        component(
            json!({"kind": "member", "body": {"kind": "extrusion", "profile": [[0, 0], [50, 0], [50, 150], [0, 150]],
            "holes": [[[3, 3], [3, 147], [47, 147], [47, 3]]], "at": [0, 0, 0], "direction": [1, 0, 0], "length": 7900}}),
        ),
        component(json!({"body": {"kind": "sweep", "path": []}})),
        component(json!({"body": "Revolve"})),
        component(json!({"kind": "covering", "construction": ID, "of": ID,
            "body": {"kind": "extrusion", "profile": [[0, 0], [1000, 0], [1000, 1000]], "at": [0, 0, 2600], "length": 13}})),
        // Components on a part.
        json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "components": [{"id": ID, "kind": "stair", "solid": ID}]}]}),
        // A curtain wall, and a newer facade; kept solids on walls, slabs, openings and roof plates.
        inventory(
            json!({"walls": [{"id": ID, "line": [[0, 0], [8000, 0]], "facade": "curtainWall", "construction": ID, "solid": ID},
                                   {"id": ID, "line": [[0, 0], [1, 0]], "facade": "de:doppelfassade"}],
                         "slabs": [{"id": ID, "outline": [[0, 0], [1, 0], [1, 1]], "top": 0, "solid": ID}],
                         "openings": [{"id": ID, "host": ID, "offset": 0, "width": 1, "height": 1, "solid": ID}]}),
            json!({}),
        ),
        json!({"schema": "1.2", "id": ID, "parts": [{"id": ID, "roofs": [{"id": ID, "solid": ID,
            "plate": {"plane": {"points": [[0, 0, 0], [1, 0, 0], [0, 1, 0]]}, "outline": [[0, 0], [1, 0], [1, 1]]}}]}]}),
        // Constituents by mass per volume or by fraction; a material's source name.
        constituent(json!({"material": {"name": "Betonstahl B500B"}, "massPerVolume": 160})),
        constituent(json!({"material": {"name": "Stahlfasern"}, "massFraction": 0.02})),
        // A share of no stated basis, or none stated; a material that is only its constituents; a reinforcement of a
        // component.
        constituent(json!({"material": {"name": "Holz"}, "fraction": 0.15})),
        constituent(json!({"material": {"name": "B500B"}, "massPerVolume": 120, "role": "reinforcement"})),
        constituent(json!({"material": {"name": "Fasern"}, "role": "de:fasern"})),
        installed(json!({"role": "reinforcement", "covers": {"items": [ID]}})),
        constituent(json!({"material": {"name": "Betonstahl"}})),
        component(json!({"material": {"constituentsOnly": true, "constituents": [
            {"material": {"name": "Beton C30/37"}}, {"material": {"name": "Betonstahl B500B"}}]}})),
        component(json!({"material": {"name": "Stahlbeton", "constituentsOnly": false, "constituents": []}})),
        component(json!({"kind": "reinforcement", "of": ID, "material": {"name": "B500B"},
            "quantities": [{"quantity": "mass", "value": 12.4, "unit": "kg"}, {"quantity": "count", "value": 8, "unit": "piece"}]})),
        component(
            json!({"material": {"name": "Akustikplatte", "source": {"kind": "ifc", "texts": ["MF-Akustik 15 mm"]}}}),
        ),
        // Installed amounts, covering items and kinds, or nothing.
        installed(json!({"covers": {"items": [ID], "kinds": ["column", "beam"]},
            "evidence": [{"kind": "delivered", "file": HASH, "note": "Lieferscheine"}]})),
        installed(json!({"unit": "lfm"})),
        // A lift, an escalator, a tank, a refrigerant, a PV array's ownership and connection, and newer values.
        system(
            json!({"kind": "lift", "type": "traction", "usageCategory": "2", "efficiencyClass": "B", "ratedLoad": 630,
            "speed": 1.0, "stops": 5, "travel": 14000}),
        ),
        system(json!({"kind": "escalator", "speed": 0.5, "travel": 4500})),
        system(json!({"kind": "tank", "type": "heatingOil", "volume": 6000})),
        system(json!({"kind": "heatPump", "refrigerant": {"substance": "R290", "charge": 2.4}})),
        system(json!({"kind": "coolingUnit", "refrigerant": {"substance": "R32"}})),
        // Generation outside the plot, in a list of its own; known and newer values.
        inventory(
            json!({}),
            json!({"offSiteGeneration": [{"id": ID, "kind": "photovoltaic", "peakPower": 20, "share": 0.01,
            "ownership": "coOwned", "connection": "grid", "year": 2027}]}),
        ),
        inventory(
            json!({}),
            json!({"offSiteGeneration": [{"id": ID, "kind": "wind", "output": 3000, "ownership": "de:genossenschaft",
            "connection": "direct"}]}),
        ),
    ];
    for doc in valid {
        let errors = s.errors("building", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
    }
    let invalid = [
        // A component has an id and a kind, and a material or a construction, never both.
        inventory(json!({"components": [{"kind": "column"}]}), json!({})),
        inventory(json!({"components": [{"id": ID}]}), json!({})),
        component(json!({"material": {"name": "Beton"}, "construction": ID})),
        component(json!({"of": "Wand 1"})),
        // An extrusion has its profile, place and length; a direction of some length; integer millimetres.
        component(json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0]}})),
        component(json!({"body": {"kind": "extrusion", "at": [0, 0, 0], "length": 1}})),
        component(json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0]], "at": [0, 0, 0], "length": 1}})),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 0}}),
        ),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1.5}}),
        ),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0], "length": 1}}),
        ),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1,
            "direction": [0, 0, 0]}}),
        ),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1,
            "direction": [0.5, 0, 1]}}),
        ),
        component(
            json!({"body": {"kind": "extrusion", "profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1,
            "holes": [[[0, 0], [1, 0]]]}}),
        ),
        component(json!({"body": {"profile": [[0, 0], [1, 0], [1, 1]], "at": [0, 0, 0], "length": 1}})),
        // A quantity has its kind, value and unit.
        component(json!({"quantities": [{"quantity": "netVolume", "value": 0.27}]})),
        // A component's source type is a source, its ids a list.
        component(json!({"sourceType": "Stütze rechteckig:STB 30x30"})),
        component(json!({"sourceType": {"ids": "1Tp0StStb30x30Aa0Bb1Cc"}})),
        component(json!({"quantities": [{"quantity": "netVolume", "value": -1, "unit": "m3"}]})),
        component(json!({"quantities": [{"value": 1, "unit": "m3"}]})),
        // A constituent is at most one of a mass per volume, a mass fraction and a fraction, and has its material.
        constituent(json!({"material": {"name": "Betonstahl"}, "massPerVolume": 160, "massFraction": 0.06})),
        constituent(json!({"material": {"name": "Betonstahl"}, "massFraction": 0.06, "fraction": 0.06})),
        constituent(json!({"material": {"name": "Betonstahl"}, "massPerVolume": 160, "fraction": 0.06})),
        constituent(json!({"material": {"name": "Betonstahl"}, "fraction": 1.2})),
        constituent(json!({"material": {"name": "Betonstahl"}, "fraction": 0})),
        // A material only of its constituents has them, and says so by a boolean.
        component(json!({"material": {"name": "Stahlbeton", "constituentsOnly": true}})),
        component(json!({"material": {"constituentsOnly": true, "constituents": []}})),
        component(json!({"material": {"constituentsOnly": true, "constituents": [{"material": {"name": "Beton"}}]}})),
        constituent(json!({"material": {"name": "B500B"}, "role": 1})),
        installed(json!({"role": 1})),
        component(json!({"material": {"constituentsOnly": "yes", "constituents": []}})),
        constituent(json!({"massPerVolume": 160})),
        constituent(json!({"material": {"name": "Betonstahl"}, "massFraction": 1.2})),
        constituent(json!({"material": {"name": "Betonstahl"}, "massPerVolume": 0})),
        // An installed amount has its material, amount and unit; covers names ids.
        inventory(json!({}), json!({"installed": [{"id": ID, "amount": 1, "unit": "kg"}]})),
        installed(json!({"amount": 0})),
        installed(json!({"unit": ""})),
        installed(json!({"covers": {"items": ["Bodenplatte"]}})),
        installed(json!({"covers": {"kinds": [""]}})),
        // The new system fields.
        system(json!({"kind": "lift", "stops": 1})),
        system(json!({"kind": "lift", "travel": 3.5})),
        system(json!({"kind": "lift", "ratedLoad": 0})),
        system(json!({"kind": "heatPump", "refrigerant": {"charge": 2.4}})),
        system(json!({"kind": "heatPump", "refrigerant": {"substance": "R290", "charge": 0}})),
        system(json!({"kind": "lift", "usageCategory": 2})),
        // Generation outside the plot has an id and a kind; its share is a fraction.
        inventory(json!({}), json!({"offSiteGeneration": [{"id": ID}]})),
        inventory(json!({}), json!({"offSiteGeneration": [{"kind": "photovoltaic"}]})),
        inventory(json!({}), json!({"offSiteGeneration": [{"id": ID, "kind": "photovoltaic", "share": 1.5}]})),
        inventory(json!({}), json!({"offSiteGeneration": {"id": ID, "kind": "photovoltaic"}})),
        // A kept solid is a key.
        inventory(json!({"walls": [{"id": ID, "line": [[0, 0], [1, 0]], "solid": 1}]}), json!({})),
    ];
    for doc in invalid {
        assert!(!s.errors("building", &doc).is_empty(), "{doc} passed");
    }
}

/// A plan state of the model `project`, with `extra` fields.
fn plan_state(extra: Value) -> Value {
    let mut state = json!({"schema": "1.1", "id": ID, "files": [{"hash": HASH, "name": "Index b.ifc"}]});
    state.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    state
}

/// A table of values per item with `rows`.
fn table(rows: Value) -> Value {
    json!({"schema": "1.0", "model": {"scheme": "ifc", "project": "1hT4m$Qp9Bv0yXc2LrW8sN"}, "planState": ID, "rows": rows})
}

/// The additions around the building of edition 0.4: a plan state's stage and model, the variant, the table of values
/// per item for the source model, and the result record's stage and files.
#[test]
fn stages_variants_and_the_way_back_are_checked() {
    let s = Schemas::new();
    let model = json!({"scheme": "ifc", "project": "1hT4m$Qp9Bv0yXc2LrW8sN", "application": "ArchiModell 2026"});
    let variant = |extra: Value| {
        let mut v = json!({"schema": "1.0", "id": ID, "building": ID, "changes": [{"op": "set", "target": ID, "field": "construction", "value": ID}]});
        v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        v
    };
    let result = |extra: Value| {
        let mut r =
            json!({"schema": "1.1", "time": "2026-11-30T15:10:00+01:00", "figures": [{"state": ID}], "inputs": {}});
        r.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        r
    };
    let value = json!({"value": 112.4, "unit": "kg CO2e", "kind": "result"});
    let valid = [
        ("plan-state", plan_state(json!({"stage": "design", "model": model}))),
        ("plan-state", plan_state(json!({"stage": "asBuilt"}))),
        // A national stage, a newer model scheme, kept.
        ("plan-state", plan_state(json!({"stage": "de:hoai-lph-5", "model": {"scheme": "step", "project": "P-17"}}))),
        ("variant", variant(json!({}))),
        (
            "variant",
            variant(json!({"label": "Holz", "base": ID, "status": "adopted", "affects": [ID],
                "changes": [{"op": "app", "app": "lca-beispiel", "change": {"assign": ID}}, {"op": "move", "target": ID}]})),
        ),
        ("variant", variant(json!({"status": "parked"}))),
        ("variant", json!({"schema": "2.0", "variant": "elsewhere"})),
        ("item-values", table(json!([]))),
        (
            "item-values",
            json!({"schema": "1.0", "model": model, "planState": ID, "revision": null, "stage": "bid", "state": ID,
                "rows": [
                    {"row": "element", "item": ID, "keys": ["2O2Fr$t4X7Zf8NOew3FLOH"], "share": "own", "values": {"bzf:gwpA1A3": value,
                        "bzf:rebarRatio": {"value": 160, "unit": "kg/m3", "kind": "fact", "evidence": "document"}}},
                    {"row": "element", "item": ID, "keys": ["2O2Fr$t4X7Zf8NOew3FLOJ"], "share": "byVolume"},
                    {"row": "element", "item": ID, "keys": ["2O2Fr$t4X7Zf8NOew3FLOK"], "share": "byLength"},
                    {"row": "element", "item": ID, "keys": ["2O2Fr$t4X7Zf8NOew3FLOI"], "share": "whole"},
                    {"row": "element", "item": ID},
                    {"row": "type", "name": "Basiswand:AW", "values": {"bzf:uValue": {"value": 0.21, "unit": "W/(m2K)", "kind": "result"}}},
                    {"row": "type", "construction": ID, "keys": ["0w9Kz"]},
                    {"row": "type", "components": [ID, ID], "keys": ["1Tp0St"], "name": "Stütze rechteckig:STB 30x30"},
                    {"row": "material", "name": "EPS", "values": {"bzf:dataset": {"value": "de:qng-rechenwerte 9.9.01 (2023 v1.3)", "kind": "choice",
                        "dataset": {"database": "de:qng-rechenwerte", "code": "9.9.01", "release": "2023 v1.3", "note": "Beispiel, erfunden"}}}},
                    {"row": "material", "name": "Beton", "values": {"bzf:dataset": {"varies": true, "kind": "choice"},
                        "beispiel:preis": {"value": "x", "kind": "estimate"}}},
                    {"row": "opening", "anything": 1}
                ],
                "mapping": {"bzf:gwpA1A3": {"application": {"parameter": "BZ_GWP", "binding": "instance"},
                    "ifc": {"set": "Pset_EnvironmentalImpactValues", "property": "ClimateChange"}, "other": {}}}}),
        ),
        ("result", result(json!({"stage": "design", "files": {"bauteilwerte.json": HASH, "Bericht.pdf": HASH}}))),
        ("result", result(json!({"stage": "de:hoai-lph-8", "planState": ID}))),
        ("revision", json!({"format": "bzf/1", "tree": {"buildings/b.json": HASH}, "appliedVariants": [ID]})),
    ];
    for (target, doc) in valid {
        let errors = s.errors(target, &doc);
        assert!(errors.is_empty(), "{target} {doc}: {errors:?}");
    }
    let invalid = [
        ("plan-state", plan_state(json!({"stage": 5}))),
        ("plan-state", plan_state(json!({"model": {"scheme": "ifc"}}))),
        ("plan-state", plan_state(json!({"model": {"project": "1hT4m"}}))),
        ("plan-state", plan_state(json!({"model": {"scheme": "ifc", "project": ""}}))),
        ("variant", variant(json!({"building": "B1"}))),
        ("variant", variant(json!({"base": "Schritt 2"}))),
        ("variant", variant(json!({"changes": [{"op": "set", "target": ID}]}))),
        ("variant", variant(json!({"changes": [{"op": "app", "app": "lca-beispiel"}]}))),
        ("variant", variant(json!({"status": 1}))),
        ("variant", json!({"schema": "1.0", "id": ID, "building": ID})),
        ("item-values", json!({"schema": "1.0", "planState": ID, "rows": []})),
        ("item-values", table(json!([{"row": "element", "keys": ["a"]}]))),
        ("item-values", table(json!([{"row": "element", "item": ID, "share": 0}]))),
        ("item-values", table(json!([{"row": "element", "item": ID, "share": 0.5}]))),
        (
            "item-values",
            table(
                json!([{"row": "material", "name": "Beton", "values": {"bzf:dataset": {"varies": true, "value": "x", "kind": "choice"}}}]),
            ),
        ),
        (
            "item-values",
            table(
                json!([{"row": "element", "item": ID, "values": {"bzf:rebarRatio": {"value": 160, "kind": "fact", "evidence": 3}}}]),
            ),
        ),
        (
            "item-values",
            table(
                json!([{"row": "material", "name": "EPS", "values": {"bzf:dataset": {"value": "x", "kind": "choice", "dataset": {"database": "de:oekobaudat"}}}}]),
            ),
        ),
        ("item-values", table(json!([{"row": "type", "construction": ID}]))),
        ("item-values", table(json!([{"row": "type", "components": [ID]}]))),
        ("item-values", table(json!([{"row": "type", "components": [], "keys": ["1Tp0St"]}]))),
        ("item-values", table(json!([{"row": "type", "components": ["Stütze S1"], "keys": ["1Tp0St"]}]))),
        ("item-values", table(json!([{"row": "type", "construction": ID, "components": [ID], "keys": ["1Tp0St"]}]))),
        ("item-values", table(json!([{"row": "material", "keys": ["a"]}]))),
        ("item-values", table(json!([{"row": "element", "item": ID, "values": {"gwp": value}}]))),
        ("item-values", table(json!([{"row": "element", "item": ID, "values": {"bzf:gwpA1A3": {"value": 1}}}]))),
        ("item-values", table(json!([{"row": "element", "item": ID, "values": {"bzf:gwpA1A3": {"kind": "result"}}}]))),
        (
            "item-values",
            table(json!([{"row": "element", "item": ID, "values": {"bzf:zone": {"value": ["a"], "kind": "result"}}}])),
        ),
        ("item-values", table(json!([{"values": {}}]))),
        (
            "item-values",
            json!({"schema": "1.0", "model": {"scheme": "ifc", "project": "p"}, "planState": ID, "rows": [], "mapping": {"bzf:uValue": {"ifc": {"set": "Pset_WallCommon"}}}}),
        ),
        (
            "item-values",
            json!({"schema": "1.0", "model": {"scheme": "ifc", "project": "p"}, "planState": ID, "rows": [], "mapping": {"bzf:uValue": {"application": {"binding": "type"}}}}),
        ),
        ("result", result(json!({"stage": false}))),
        ("result", result(json!({"planState": "Index b"}))),
        ("revision", json!({"format": "bzf/1", "tree": {"buildings/b.json": HASH}, "appliedVariants": ["Variante 1"]})),
        ("result", result(json!({"files": {"bauteilwerte.json": "abc"}}))),
        ("result", result(json!({"files": {"../bauteilwerte.json": HASH}}))),
        ("result", result(json!({"files": {"tabellen/bauteilwerte.json": HASH}}))),
        ("result", result(json!({"files": {".bauteilwerte.json": HASH}}))),
        ("result", result(json!({"files": {"ergebnis.json": HASH}}))),
        ("result", result(json!({"files": {"ergebnis.pruefer.jws": HASH}}))),
    ];
    for (target, doc) in invalid {
        assert!(!s.errors(target, &doc).is_empty(), "{target} {doc} passed");
    }
}

/// The energy a balance delivers (0.4): an energy balance's record with `delivered`, `generation` (with the day's demand
/// of a self-use) and `reference` per state, a refused reference with its reason, newer values of a part or technology
/// kept, a district heating station by its system kind's name; invalid where a month is missing or below zero, a
/// system is no id, the calorific basis is no text, the ratio of the calorific values is below 1, a battery stores
/// nothing, the day's demand lacks a member or has a factor out of range, or a reference has both or neither of its
/// figures and a refusal, or a refusal without its reason. QNG's modified reference building of a non-residential
/// building (`qngNwReference`) per state with its delivered energy, zones and assumptions, a newer ventilation kept;
/// invalid without its edition or its delivered energy, with a delivered entry `delivered` would refuse, a zone without
/// its id or with a profile that is no number, or an assumption without its quantity.
#[test]
fn the_energy_a_balance_delivers_is_checked() {
    let s = Schemas::new();
    let months = json!([10, 9, 8, 6, 3, 1, 0, 0, 2, 5, 8, 10]);
    let gas = |extra: Value| {
        let mut d = json!({"state": "current", "system": ID, "carrier": "naturalGas", "service": "heating", "part": "generator",
            "technology": "condensing", "months": months, "year": 62, "calorificBasis": "gross", "hsHi": 1.11});
        d.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        d
    };
    let pv = |extra: Value| {
        let mut g = json!({"state": "current", "system": ID, "peak": 9.8, "months": months, "year": 62});
        g.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        g
    };
    let result = |extra: Value| {
        let mut r = json!({"schema": "1.1", "time": "2026-12-04T10:00:00+01:00", "figures": [{"state": "current"}], "inputs": {}});
        r.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        r
    };
    let day = |extra: Value| {
        let mut d = json!({"instantaneous": months, "instantaneousFactor": 0.8, "heatPump": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            "heatPumpFactor": 1, "stores": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "storesFactor": 1});
        d.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        d
    };
    let valid = [
        result(json!({
            "delivered": [
                gas(json!({})),
                {"state": "current", "system": ID, "carrier": "districtHeating", "service": "hotWater", "part": "generator",
                    "technology": "districtHeatingStation", "months": months, "year": 62, "hsHi": 1},
                {"state": "current", "system": null, "carrier": "electricity", "service": "lighting", "part": "lighting",
                    "technology": "other", "months": months, "year": 62, "hsHi": 1},
                gas(json!({"part": "flueGasFan", "technology": "fuelCell", "carrier": "hydrogen", "calorificBasis": "net"}))
            ],
            "generation": [
                pv(json!({})),
                pv(json!({"system": null, "mean": 8.5, "battery": {"usable": 7.5, "efficiency": 0.92, "depthOfDischarge": 0.83},
                    "limit": "Speicher außerhalb von Gl. 86"})),
                pv(json!({"dayDemand": day(json!({"heatPump": months, "heatPumpFactor": 2.4}))}))
            ],
            "reference": [{"state": "current", "qp": 112.4, "qpReference": 140.2, "qpReferenceHighest": 146.0}]
        })),
        result(json!({"reference": [
            {"state": "current", "refused": {"reason": "Anlage 1 des GModG 2027 nicht hinterlegt", "input": "regime"}},
            {"state": ID, "refused": {"reason": "mehrere Zonen"}, "note": "a newer member"}
        ]})),
        result(
            json!({"delivered": [gas(json!({"state": ID, "months": [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "year": 0}))]}),
        ),
        result(json!({"qngNwReference": [
            {"state": "current", "edition": "DIN/TS 18599:2025-10", "delivered": [
                gas(json!({"system": null})),
                {"state": "current", "system": null, "carrier": "electricity", "service": "lighting", "part": "lighting",
                    "technology": "other", "months": months, "year": 62, "hsHi": 1}
            ], "zones": [
                {"zone": "z1", "profile": 1, "shown": true, "cooled": false, "ventilation": "half"},
                {"zone": ID, "profile": 23, "shown": false, "cooled": false, "ventilation": "unchanged"},
                {"zone": "wohnen", "shown": true, "cooled": false, "ventilation": null},
                {"zone": "z4", "profile": 21, "shown": true, "cooled": true, "ventilation": "quarter"}
            ], "assumptions": [{"quantity": "QNG-Referenzgebäude (modifiziert)", "value": "Erdgas", "ref": "QNG Anhang 3.2.1.2 §2.2.1", "verified": false}]},
            {"state": ID, "edition": "DIN/TS 18599:2025-10", "delivered": []}
        ]})),
    ];
    for doc in valid {
        let errors = s.errors("result", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
    }
    let invalid = [
        result(json!({"delivered": [gas(json!({"months": [10, 9, 8]}))]})),
        result(json!({"delivered": [gas(json!({"months": [10, 9, 8, 6, 3, 1, 0, 0, 2, 5, 8, -1]}))]})),
        result(json!({"delivered": [gas(json!({"year": -1}))]})),
        result(json!({"delivered": [gas(json!({"system": "Kessel"}))]})),
        result(json!({"delivered": [gas(json!({"calorificBasis": 1}))]})),
        result(json!({"delivered": [gas(json!({"hsHi": 0.9}))]})),
        result(json!({"delivered": [gas(json!({"state": ""}))]})),
        result(
            json!({"delivered": [{"state": "current", "carrier": "naturalGas", "service": "heating", "months": months, "year": 62}]}),
        ),
        result(json!({"delivered": {"current": []}})),
        result(json!({"generation": [pv(json!({"peak": -1}))]})),
        result(
            json!({"generation": [pv(json!({"battery": {"usable": 0, "efficiency": 0.92, "depthOfDischarge": 0.83}}))]}),
        ),
        result(
            json!({"generation": [pv(json!({"battery": {"usable": 7.5, "efficiency": 1.2, "depthOfDischarge": 0.83}}))]}),
        ),
        result(json!({"generation": [pv(json!({"battery": {"usable": 7.5}}))]})),
        result(json!({"generation": [pv(json!({"limit": ""}))]})),
        result(json!({"generation": [{"state": "current", "months": months, "year": 62}]})),
        result(json!({"generation": [pv(json!({"dayDemand": day(json!({"instantaneousFactor": 0.9}))}))]})),
        result(json!({"generation": [pv(json!({"dayDemand": day(json!({"storesFactor": 0.5}))}))]})),
        result(
            json!({"generation": [pv(json!({"dayDemand": {"instantaneous": months, "instantaneousFactor": 0.8}}))]}),
        ),
        result(json!({"generation": [pv(json!({"dayDemand": day(json!({"heatPump": [1, 2, 3]}))}))]})),
        result(json!({"reference": [{"state": "current", "qp": 112.4}]})),
        result(json!({"reference": [{"state": "current", "qp": -1, "qpReference": 140.2}]})),
        result(json!({"reference": [{"state": "current"}]})),
        result(json!({"reference": [{"state": "current", "qp": 1, "qpReference": 2, "qpReferenceHighest": -1}]})),
        result(json!({"reference": [{"state": "current", "refused": {"input": "regime"}}]})),
        result(json!({"reference": [{"state": "current", "refused": {"reason": ""}}]})),
        result(json!({"reference": [{"state": "current", "refused": "Anlage 1"}]})),
        result(json!({"qngNwReference": [{"state": "current", "delivered": []}]})),
        result(json!({"qngNwReference": [{"state": "current", "edition": "DIN/TS 18599:2025-10"}]})),
        result(json!({"qngNwReference": [{"state": "", "edition": "DIN/TS 18599:2025-10", "delivered": []}]})),
        result(
            json!({"qngNwReference": [{"state": "current", "edition": "DIN/TS 18599:2025-10", "delivered": [gas(json!({"hsHi": 0.9}))]}]}),
        ),
        result(
            json!({"qngNwReference": [{"state": "current", "edition": "DIN/TS 18599:2025-10", "delivered": [], "zones": [{"profile": 1}]}]}),
        ),
        result(
            json!({"qngNwReference": [{"state": "current", "edition": "DIN/TS 18599:2025-10", "delivered": [], "zones": [{"zone": "z1", "profile": "Büro"}]}]}),
        ),
        result(
            json!({"qngNwReference": [{"state": "current", "edition": "DIN/TS 18599:2025-10", "delivered": [], "assumptions": [{"value": "Erdgas"}]}]}),
        ),
        result(json!({"qngNwReference": {"current": {}}})),
    ];
    for doc in invalid {
        assert!(!s.errors("result", &doc).is_empty(), "{doc} passed");
    }
}

/// A plan import's outcome (0.4): valid with every state and event, a newer one kept; invalid where an item is no id,
/// a state no text, a field no JSON Pointer, an orphan without keys, or an item to add back without its list.
#[test]
fn the_outcome_of_0_4_is_checked() {
    let s = Schemas::new();
    let import = |outcome: Value| json!({"schema": "1.1", "planState": ID, "reader": "r 1", "kernel": "1", "buildings": [], "outcome": outcome});
    let valid = [
        json!({}),
        json!({"keysCompared": false, "items": [{"item": ID, "state": "live", "event": "matchedByPlace", "formerKeys": ["a"]}]}),
        json!({"items": [
            {"item": ID, "state": "conflict", "event": "changed", "fields": ["/uValue", "/classifications/0/value"], "keys": ["k"]},
            {"item": ID, "state": "live", "event": "split", "from": [ID]},
            {"item": ID, "state": "live", "event": "new", "candidates": [ID, ID]},
            {"item": ID, "state": "excluded", "event": "changed", "fields": [""]},
            {"item": ID, "state": "gone", "event": "dropped"},
            {"item": ID, "state": "live", "event": "returned"},
            {"item": ID, "state": "live", "event": "merged", "from": [ID, ID]},
            {"item": ID, "state": "live", "event": "settled"},
            {"item": ID, "state": "de:pending", "event": "reviewed"}
        ]}),
        json!({"items": [{"item": ID, "state": "orphaned", "event": "dropped", "keys": ["k"]}],
            "orphaned": [{"item": ID, "keys": ["k"], "additions": {"material": {"constituents": []}}, "base": {},
                "items": [{"into": ID, "list": "openings", "item": {"id": ID}}]}]}),
        json!({"items": [{"item": ID, "state": "excluded", "event": "dropped"}, {"item": ID, "state": "live", "event": "matchedByName"}],
            "orphaned": [{"item": ID, "keys": []}], "references": [{"item": ID, "field": "/construction", "to": ID}]}),
    ];
    for outcome in valid {
        let doc = import(outcome);
        assert!(s.errors("plan-import", &doc).is_empty(), "{doc}: {:?}", s.errors("plan-import", &doc));
    }
    let invalid = [
        json!({"items": [{"item": "Stütze S3", "state": "live"}]}),
        json!({"items": [{"item": ID}]}),
        json!({"items": [{"item": ID, "state": 3}]}),
        json!({"items": [{"item": ID, "state": "live", "fields": ["uValue"]}]}),
        json!({"items": [{"item": ID, "state": "live", "from": ["S2"]}]}),
        json!({"keysCompared": "no"}),
        json!({"orphaned": [{"item": ID}]}),
        json!({"orphaned": [{"item": ID, "keys": ["k"], "additions": []}]}),
        json!({"references": [{"item": ID, "field": "host", "to": ID}]}),
        json!({"references": [{"item": ID, "to": ID}]}),
        json!({"orphaned": [{"item": ID, "keys": ["k"], "items": [{"into": ID, "item": {}}]}]}),
        json!([]),
    ];
    for outcome in invalid {
        let doc = import(outcome);
        assert!(!s.errors("plan-import", &doc).is_empty(), "{doc} passed");
    }
    // A person's settling of an orphan, recorded by the revision that does it.
    let revision = |settled: Value| json!({"format": "bzf/1", "tree": {}, "settledOrphans": settled});
    for ok in
        [json!([{"import": ID, "item": ID, "appliedTo": ID}]), json!([{"import": ID, "item": ID, "discarded": true}])]
    {
        assert!(s.errors("revision", &revision(ok.clone())).is_empty(), "{ok}");
    }
    for bad in [
        json!([{"import": ID, "item": ID}]),
        json!([{"import": ID, "item": ID, "appliedTo": ID, "discarded": true}]),
        json!([{"import": ID, "item": ID, "discarded": false}]),
        json!([{"import": "imports/x.json", "item": ID, "discarded": true}]),
    ] {
        assert!(!s.errors("revision", &revision(bad.clone())).is_empty(), "{bad} passed");
    }
    // A re-import's conflict names the model's value; it is checked once settled by it.
    let conflict = json!({"schema": "1.1", "planState": ID, "reader": {"$conflict": {"values": [3, "r 1"], "model": "r 1"}}, "kernel": "1", "buildings": []});
    assert!(s.errors("plan-import", &conflict).is_empty());
}

/// A reader of edition 0.3.0 still reads what 0.4 writes: every document of the examples that the additions touch is
/// valid against the schemas as 0.3.0 released them (`tests/edition-0.3.0/`, copied unchanged from the tag `v0.3.0`),
/// the `app` change as the newer kind of change that 0.3.0 keeps without knowing it, and the new fields as fields it
/// keeps. A document holding a conflict is read as 0.3.0 already said: settled by its first value.
#[test]
fn a_reader_of_0_3_reads_what_0_4_writes() {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/edition-0.3.0");
    let names = ["common", "building", "roadmap", "costs", "consumption", "plan-state", "plan-import", "result"];
    let mut registry = Registry::new();
    for name in names {
        registry = registry.add(format!("{BASE}{name}.json"), read(&old.join(format!("{name}.json")))).unwrap();
    }
    let registry = registry.prepare().unwrap();
    let validator = |name: &str| {
        jsonschema::options()
            .with_draft(Draft::Draft202012)
            .with_registry(&registry)
            .should_validate_formats(true)
            .build(&json!({ "$ref": format!("{BASE}{name}.json") }))
            .unwrap()
    };
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let documents = [
        ("roadmap", "haus-am-hang/Daten/roadmaps/019a5e00-0000-7000-8000-00000000002c.json"),
        ("costs", "haus-am-hang/Daten/costs/019a5e00-0000-7000-8000-00000000002d.json"),
        ("consumption", "haus-am-hang/Daten/consumption/019a5e00-0000-7000-8000-00000000002e.json"),
        ("building", "werkstatt-am-bach/Daten/buildings/019a5e01-0000-7000-8000-000000000002.json"),
        ("building", "anbau-mit-gaube/Daten/buildings/019a5e02-0000-7000-8000-000000000002.json"),
        ("building", "buero-am-kanal/Daten/buildings/019a5e03-0000-7000-8000-000000000002.json"),
        ("building", "conflicts/buero-am-kanal-index-b.json"),
        ("building", "buero-am-markt/Daten/buildings/019a5e04-0000-7000-8000-000000000002.json"),
        ("building", "buero-im-angebot/Daten/buildings/019a5e05-0000-7000-8000-000000000002.json"),
        ("building", "werkstatthalle-am-bach/Daten/buildings/019a5e06-0000-7000-8000-000000000002.json"),
        ("building", "logistikhalle/Daten/buildings/019a5e07-0000-7000-8000-000000000002.json"),
        ("plan-state", "buero-am-kanal/Daten/plans/019a5e03-0000-7000-8000-000000000011.json"),
        ("plan-import", "buero-am-kanal/Daten/imports/019a5e03-0000-7000-8000-000000000086.json"),
        ("result", "buero-am-kanal/Ergebnisse/Ökobilanz/Entwurf Index b/ergebnis.json"),
    ];
    for (name, path) in documents {
        let doc = settled(read(&examples.join(path)));
        let errors: Vec<String> =
            validator(name).iter_errors(&doc).map(|e| format!("{}: {e}", e.instance_path())).collect();
        assert!(errors.is_empty(), "{path} under 0.3.0: {errors:?}");
    }
    // A change of an app's own documents is a newer kind of change to it, kept.
    let mut roadmap = read(&examples.join(documents[0].1));
    roadmap["steps"][1]["measures"][0]["changes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"op": "app", "app": "energieberatung", "change": {"change": "setPlant"}}));
    assert!(validator("roadmap").is_valid(&roadmap));
    // The examples do use each addition, so this proves something.
    let text: String = documents.iter().map(|(_, path)| fs::read_to_string(examples.join(path)).unwrap()).collect();
    for field in [
        "\"source\"",
        "\"calorificBasis\"",
        "\"calorificValue\"",
        "\"parts\"",
        "\"mu\"",
        "\"between\"",
        "\"roofOpenings\"",
        "\"dormers\"",
        "\"declarations\"",
        "\"classifications\"",
        "\"evidence\"",
        "\"within\"",
        "\"stage\"",
        "\"model\"",
        "\"files\"",
        "\"components\"",
        "\"facade\"",
        "\"constituents\"",
        "\"installed\"",
        "\"refrigerant\"",
        "\"usageCategory\"",
        "\"offSiteGeneration\"",
        "\"solid\"",
        "\"outcome\"",
        "\"$conflict\"",
        "\"occupancy\"",
        "\"lightDistribution\"",
        "\"lightingControl\"",
        "\"heatingCoil\"",
        "\"coolingCoil\"",
        "\"humidification\"",
        "\"humidityRequirement\"",
        "\"airflowControl\"",
        "\"variableAirflow\"",
        "\"compressorControl\"",
        "\"shadingControl\"",
        "\"lightRedirecting\"",
        "\"solarControl\"",
        "\"glazingUValue\"",
        "\"instantaneousElectronic\"",
        "\"ledBand\"",
        "\"hallHeater\"",
        "\"darkRadiator\"",
        "\"airHeater\"",
        "\"condensing\"",
        "\"modulating\"",
        "\"grade\"",
        "\"airCirculation\"",
        "\"outlet\"",
        "\"motor\"",
    ] {
        assert!(text.contains(field), "no {field} in the examples");
    }
}

/// The additions of edition 0.6 and what it made stricter. Every valid document here, and every example, is valid under
/// the schemas of 0.5.0 too, so that a reader of that edition keeps what it does not know and reads on.
#[test]
fn the_additions_of_0_6_are_checked() {
    let s = Schemas::new();
    let building = |part: Value| json!({"schema": "1.4", "id": ID, "parts": [part]});
    let space = |space: Value| building(json!({"id": ID, "storeys": [{"id": ID, "level": 0, "spaces": [space]}]}));
    let opening = |outline: Value| {
        building(json!({"id": ID, "storeys": [{"id": ID, "level": 0, "openings": [
            {"id": ID, "host": ID, "offset": 0, "width": 1000, "height": 1000, "outline": outline}]}]}))
    };
    let surface = |surface: Value| building(json!({"id": ID, "surfaces": [surface]}));
    let system = |system: Value| json!({"schema": "1.4", "id": ID, "systems": [system]});
    let set = |extra: Value| {
        let mut change = json!({"op": "set", "target": ID, "field": "/layers/0/thickness", "value": 0.2});
        change.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        roadmap(change)
    };
    let ring = json!([[0, 0], [4000, 0], [4000, 3000], [0, 3000]]);
    let file = json!({"id": ID, "name": "Angebot.pdf", "folder": "Dokumente", "sha256": HASH, "received": "2026-12-22T10:00:00+01:00"});
    let mut classed = file.clone();
    classed["class"] = json!("commercial");
    let issue = json!({"revision": null, "to": "Zimmerei", "time": "2026-12-22T10:00:00+01:00", "files": []});
    let mut versioned = issue.clone();
    versioned["schema"] = json!("1.1");
    versioned["building"] = json!(ID);
    let valid = [
        (
            "building",
            surface(
                json!({"id": ID, "kind": "wall", "boundary": "outside", "area": 27.4, "azimuth": 20, "uValue": 1.1}),
            ),
        ),
        (
            "building",
            surface(json!({"id": ID, "kind": "cellarCeiling", "boundary": "unheated", "space": "cellar", "area": 56})),
        ),
        ("building", surface(json!({"id": ID, "kind": "at:Kniestock", "area": 3}))),
        (
            "building",
            json!({"schema": "1.4", "id": ID, "areas": {"netFloorArea": 126, "livingArea": 118}, "heatedVolume": 452}),
        ),
        ("building", space(json!({"id": ID, "outline": ring, "holes": [[[1000, 1000], [2000, 1000], [2000, 2000]]]}))),
        ("building", space(json!({"id": ID, "outline": ring, "openBelow": true}))),
        (
            "building",
            space(
                json!({"id": ID, "area": 12, "classifications": [{"scheme": "de:din277:2021-08", "value": "NUF 1"}]}),
            ),
        ),
        ("building", space(json!({"id": ID, "outline": ring, "condition": "partlyHeated"}))),
        ("building", space(json!({"id": ID, "outline": ring, "condition": {"kind": "partlyHeated", "share": 0.5}}))),
        ("building", opening(json!([[0, 0], [1000, 0], [500, 1000]]))),
        ("building", building(json!({"id": ID, "roof": {"kind": "barrel", "radius": 4000}, "roofConstruction": ID}))),
        (
            "building",
            building(
                json!({"id": ID, "airtightness": {"classifications": [{"scheme": "de:din18599-2", "value": "II"}]}}),
            ),
        ),
        ("building", system(json!({"id": ID, "kind": "boiler", "efficiency": 1.09, "calorificBasis": "net"}))),
        ("building", system(json!({"id": ID, "kind": "heatPump", "scop": 4.6, "seasonalPerformanceFactor": 3.7}))),
        ("building", system(json!({"id": ID, "kind": "heatPump", "muster:soundPower": 52}))),
        ("roadmap", set(json!({"was": 0.1}))),
        ("roadmap", set(json!({"was": null}))),
        ("received", json!({"files": [file]})),
        ("received", json!({"schema": "1.1", "files": [classed]})),
        ("versand", issue.clone()),
        ("versand", versioned),
    ];
    let released = edition("0.5.0");
    for (name, doc) in &valid {
        let errors = s.errors(name, doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
        let errors = released(name, doc);
        assert!(errors.is_empty(), "{doc} under 0.5.0: {errors:?}");
    }
    let mut without_files = issue.clone();
    without_files.as_object_mut().unwrap().remove("files");
    let invalid = [
        ("building", surface(json!({"id": ID, "kind": "wall"}))),
        ("building", surface(json!({"id": ID, "kind": "wall", "area": 0}))),
        ("building", surface(json!({"id": ID, "kind": "wall", "area": 3, "azimuth": 360}))),
        ("building", space(json!({"id": ID, "seed": [1, 1], "holes": [ring]}))),
        // A known kind in another shape, and an object that names no kind.
        ("building", space(json!({"id": ID, "outline": ring, "condition": "heated"}))),
        ("building", space(json!({"id": ID, "outline": ring, "condition": {}}))),
        ("building", space(json!({"id": ID, "outline": ring, "condition": {"kind": "unheated"}}))),
        ("building", building(json!({"id": ID, "roof": "gable"}))),
        ("building", building(json!({"id": ID, "roof": {"shape": "gable"}}))),
        ("building", opening(json!([[0, 0], [1000, 0]]))),
        ("received", json!({"schema": "1.1"})),
        ("received", json!({})),
        ("versand", without_files),
    ];
    for (name, doc) in invalid {
        assert!(!s.errors(name, &doc).is_empty(), "{name}: {doc} passed");
    }
    // A record of another major version is only required to say which.
    for name in ["received", "versand", "result"] {
        assert!(s.errors(name, &json!({"schema": "2.0"})).is_empty(), "{name} 2.0");
    }

    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut read_by_older = 0;
    for project in subfolders(&examples).into_iter().filter(|p| !project_files(p).is_empty()) {
        for file in all_files(&project).into_iter().filter(|f| f.extension().is_some_and(|e| e == "json")) {
            let path = file.strip_prefix(&project).unwrap().to_string_lossy().replace('\\', "/");
            let name = match path.strip_prefix("Daten/") {
                Some(document) => schema_of(document),
                None if path.ends_with("/ergebnis.json") => Some("result"),
                None if path.ends_with("/versand.json") => Some("versand"),
                None => None,
            };
            let Some(name) = name else { continue };
            let errors = released(name, &settled(read(&file)));
            assert!(errors.is_empty(), "{} under 0.5.0: {errors:?}", file.display());
            read_by_older += 1;
        }
    }
    assert!(read_by_older > 30, "{read_by_older} example documents");
}

/// The addition after edition 0.6: an opening behind a light well (`lightWell`), with the well's measures where they are
/// known.
#[test]
fn a_light_well_is_checked() {
    let s = Schemas::new();
    let released = edition("0.6.0");
    // A cellar window 1.01 m by 0.51 m, its sill 1.65 m over the cellar's floor and 0.60 m under the ground.
    let window = |well: Value| {
        json!({"schema": "1.5", "id": ID, "parts": [{"id": ID, "ground": -200, "storeys": [
            {"id": ID, "level": -2450, "height": 2450, "openings": [{"id": ID, "host": ID, "offset": 1200, "sill": 1650,
                "width": 1010, "height": 510, "lightWell": well}]}]}]})
    };
    let valid = [
        json!({}),
        json!({"width": 1250, "projection": 400}),
        json!({"projection": 600}),
        // A field a newer writer added to it is kept.
        json!({"width": 1000, "cover": "grating"}),
    ];
    for doc in valid.map(window) {
        let errors = s.errors("building", &doc);
        assert!(errors.is_empty(), "{doc}: {errors:?}");
        // A reader of edition 0.6 keeps it as a field it does not know.
        let errors = released("building", &doc);
        assert!(errors.is_empty(), "{doc} under 0.6.0: {errors:?}");
    }
    let invalid = [
        json!(true),
        json!("ACO 100 x 60"),
        json!([1000, 400]),
        json!({"width": 0}),
        json!({"projection": -400}),
        json!({"projection": 400.5}),
        json!({"width": "1,25 m"}),
    ];
    for doc in invalid.map(window) {
        assert!(!s.errors("building", &doc).is_empty(), "{doc} passed");
    }
}

/// The buildings of the vectors for which items count are building documents, so that a typed reader reads them.
#[test]
fn the_buildings_of_the_phase_vectors_are_valid() {
    let s = Schemas::new();
    let vectors = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vectors/phases.json"));
    for case in vectors["cases"].as_array().unwrap() {
        let errors = s.errors("building", &case["building"]);
        assert!(errors.is_empty(), "{}: {errors:?}", case["about"]);
    }
}

/// The office's building as the merge of Index b left it (examples/conflicts/), before a person settled the window's
/// U-value: valid as the apps read it, its one conflict naming the model's value first, and the project's building is
/// that document settled by the person's value, the manufacturer's declaration, with nothing else changed.
#[test]
fn the_office_as_the_merge_left_it() {
    let s = Schemas::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let merged = read(&root.join("conflicts/buero-am-kanal-index-b.json"));
    assert!(s.errors("building", &merged).is_empty(), "{:?}", s.errors("building", &merged));
    let window = "/parts/0/storeys/0/openings/0/uValue";
    let conflict = &merged.pointer(window).unwrap()["$conflict"];
    assert_eq!(conflict, &json!({"base": 1.3, "values": [1.1, 0.9], "model": 1.1}));
    assert_eq!(settled(merged.clone()).pointer(window), Some(&json!(1.1)));
    let mut by_hand = merged;
    *by_hand.pointer_mut(window).unwrap() = json!(0.9);
    let building = read(&root.join("buero-am-kanal/Daten/buildings/019a5e03-0000-7000-8000-000000000002.json"));
    assert_eq!(by_hand, building);
}

/// The example projects in examples, each a project folder as a reader sees it without the store: its project file,
/// the documents under `Daten/` by their path, and its issues. Every id a roadmap's measures and costs refer to is one
/// the project has, or one an earlier change added, and no building holds what a planned step is still to add. No
/// document says against itself what its schema cannot catch (a layer's parts adding up to more or less than it).
/// Nothing in an example changed after its results and issues were made, so each names its documents as they lie,
/// by the hash of their canonical JSON; and an issue that names a result states that result's figures.
#[test]
fn the_examples() {
    let s = Schemas::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut errors = Vec::new();
    let mut checked = 0;
    // The projects: the folders with a project file (bzf-epbd/ holds the EPBD proposal's files, tests/epbd.rs; solids/ the expected solids, tests/solids.rs).
    let projects = subfolders(&root).into_iter().filter(|p| !project_files(p).is_empty());
    for project in projects {
        let mut check = |target: &str, path: &Path, doc: &Value| {
            checked += 1;
            errors.extend(s.errors(target, doc).into_iter().map(|e| format!("{} as {target}: {e}", path.display())));
        };
        let mut unmatched = Vec::new();
        let markers = project_files(&project);
        for file in &markers {
            check("bzf", file, &read(file));
        }
        let daten = project.join("Daten");
        let mut documents = BTreeMap::new();
        for file in all_files(&daten) {
            let path = file.strip_prefix(&daten).unwrap().to_string_lossy().replace('\\', "/");
            let doc = read(&file);
            // A program's own document has no schema here; a result may still name it, by the same hash.
            match schema_of(&path) {
                Some(schema) => check(schema, &file, &doc),
                None => assert!(path.contains('/'), "{}: no schema for {path}", project.display()),
            }
            documents.insert(path, doc);
        }
        // The result records, by the hash an issue names them by.
        let mut results = BTreeMap::new();
        for file in all_files(&project.join("Ergebnisse")) {
            if file.file_name().is_some_and(|name| name == "ergebnis.json") {
                let doc = read(&file);
                check("result", &file, &doc);
                unmatched
                    .extend(stale(&doc, &documents).into_iter().map(|p| format!("{}: {p} changed", file.display())));
                unmatched
                    .extend(not_the_roadmaps(&doc, &documents).into_iter().map(|e| format!("{}: {e}", file.display())));
                unmatched.extend(
                    variant::not_among_inputs(&doc, &documents).into_iter().map(|e| format!("{}: {e}", file.display())),
                );
                // The tables of values per item it names beside it, by their hash.
                let folder = file.parent().unwrap();
                for (name, named) in doc["files"].as_object().into_iter().flatten() {
                    let table = read(&folder.join(name));
                    if way_back::is_table(name) {
                        check("item-values", &folder.join(name), &table);
                        let (wrong, _) = way_back::check_table(&table, &doc, &documents, true);
                        unmatched.extend(wrong.into_iter().map(|e| format!("{}/{name}: {e}", folder.display())));
                    }
                    if Some(hash(&table).as_str()) != named.as_str() {
                        unmatched.push(format!("{}/{name}: not the hash its record names", folder.display()));
                    }
                }
                results.insert(hash(&doc), doc);
            }
        }
        for issue in subfolders(&project.join("Versendet")) {
            let file = issue.join("versand.json");
            let doc = read(&file);
            check("versand", &file, &doc);
            unmatched.extend(stale(&doc, &documents).into_iter().map(|p| format!("{}: {p} changed", file.display())));
            if let Some(named) = doc.get("result").and_then(Value::as_str) {
                match results.get(named) {
                    Some(result) => unmatched.extend(
                        not_as_calculated(&doc, result).into_iter().map(|e| format!("{}: {e}", file.display())),
                    ),
                    None => unmatched.push(format!("{}: names a result the project does not hold", file.display())),
                }
            }
        }
        errors.extend(unmatched);
        // The examples are written as this edition says: one project file, under its current name.
        if markers.len() != 1 || markers[0].extension().is_none_or(|e| e != "bzfproj") {
            errors.push(format!("{}: not exactly one project file <Name>.bzfproj", project.display()));
        }
        errors.extend(dangling(&documents).into_iter().map(|e| format!("{}: {e}", project.display())));
        errors.extend(later_state(&documents).into_iter().map(|e| format!("{}: {e}", project.display())));
        errors.extend(inconsistent(&documents).into_iter().map(|e| format!("{}: {e}", project.display())));
        errors.extend(variant::errors(&documents).into_iter().map(|e| format!("{}: {e}", project.display())));
        // Every variant of an example is one a reader can derive.
        for (path, id, _) in variant::variants(&documents) {
            let state = variant::state(id, &documents, &[], &bzf::schemas::Schemas::new());
            if !matches!(state, variant::State::Open | variant::State::Adopted | variant::State::Dropped) {
                errors.push(format!("{}: {path} is {state:?}", project.display()));
            }
        }
    }
    assert!(errors.is_empty(), "{} invalid:\n{}", errors.len(), errors.join("\n"));
    assert!(checked > 0, "no examples");
}

/// Canonical JSON against the example of RFC 8785 (section 3.2.2 and 3.2.3) and the number forms a document meets.
#[test]
fn canonical_json_is_the_rfcs() {
    let source = r#"{
        "numbers": [333333333.33333329, 1E30, 4.50, 2e-3, 0.000000000000000000000000001],
        "string": "\u20ac$\u000F\u000aA'\u0042\u0022\u005c\\\"\/",
        "literals": [null, true, false]
    }"#;
    let expected = r#"{"literals":[null,true,false],"numbers":[333333333.3333333,1e+30,4.5,0.002,1e-27],"string":"€$\u000f\nA'B\"\\\\\"/"}"#;
    assert_eq!(canonical(&serde_json::from_str(source).unwrap()), expected);
    // Keys in UTF-16 order (RFC 8785, 3.2.3), not in UTF-8 order: U+10000 sorts before U+FB33.
    let keys = json!({"\u{20ac}": 1, "\r": 2, "\u{fb33}": 3, "1": 4, "\u{1f600}": 5, "\u{80}": 6, "\u{f6}": 7});
    assert_eq!(canonical(&keys), "{\"\\r\":2,\"1\":4,\"\u{80}\":6,\"ö\":7,\"€\":1,\"😀\":5,\"\u{fb33}\":3}");
    // A whole number is written without a fraction, however the document wrote it.
    let numbers = json!([6.0, 6, -0.0, 0.035, 1e21, 1e-7, 123456789012345680000.0, -2.5e-6, 5291300.0]);
    assert_eq!(canonical(&numbers), "[6,6,0,0.035,1e+21,1e-7,123456789012345680000,-0.0000025,5291300]");
}

/// A result is current while the documents it was made from are unchanged, whatever else in the project changes.
#[test]
fn a_result_is_stale_once_one_of_its_inputs_changes() {
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/haus-am-hang");
    let daten = project.join("Daten");
    let path = |file: &Path| file.strip_prefix(&daten).unwrap().to_string_lossy().replace('\\', "/");
    let documents: BTreeMap<String, Value> = all_files(&daten).iter().map(|file| (path(file), read(file))).collect();
    let balance = read(&project.join("Ergebnisse/Energieberatung/Energieausweis/ergebnis.json"));
    let roadmap = read(&project.join("Ergebnisse/Energieberatung/Sanierungsfahrplan/ergebnis.json"));
    let key = |folder: &str| documents.keys().find(|p| p.starts_with(folder)).unwrap().clone();
    assert!(stale(&balance, &documents).is_empty() && stale(&roadmap, &documents).is_empty());

    // A document neither was made from changes: both stay current.
    let mut later = documents.clone();
    later.get_mut(&key("consumption/")).unwrap()["note"] = json!("Zähler getauscht");
    assert!(stale(&balance, &later).is_empty() && stale(&roadmap, &later).is_empty());

    // The roadmap changes: its result is stale, the balance of the building as it stands is not.
    later.get_mut(&key("roadmaps/")).unwrap()["label"] = json!("Fahrplan 2027");
    assert!(stale(&balance, &later).is_empty());
    assert_eq!(stale(&roadmap, &later), [key("roadmaps/")]);

    // The building changes: both are stale and name the building.
    let mut later = documents.clone();
    later.get_mut(&key("buildings/")).unwrap()["airtightness"]["n50"] = json!(4.5);
    assert_eq!(stale(&balance, &later), [key("buildings/")]);
    assert_eq!(stale(&roadmap, &later), [key("buildings/")]);

    // The same document written another way (key order, 6.0 for 6) is the same input.
    let mut later = documents.clone();
    let building = later.get_mut(&key("buildings/")).unwrap();
    let mut keys: Vec<_> = building.as_object().unwrap().clone().into_iter().collect();
    keys.reverse();
    *building = Value::Object(keys.into_iter().collect());
    building["airtightness"]["n50"] = json!(6);
    assert!(stale(&balance, &later).is_empty());

    // A document that is gone makes its results stale.
    later.remove(&key("roadmaps/"));
    assert_eq!(stale(&roadmap, &later), [key("roadmaps/")]);
}

/// The project files directly in `dir`: `<Name>.bzfproj`, and `<Name>.bzf` as edition 0.1 named it. A `.bzf` that does
/// not start as a JSON object is a project in one file (an archive) and none of these.
fn project_files(dir: &Path) -> Vec<PathBuf> {
    let is_project_file = |file: &PathBuf| match file.extension().and_then(|e| e.to_str()) {
        Some("bzfproj") => true,
        Some("bzf") => fs::read(file).is_ok_and(|bytes| bytes.first() == Some(&b'{')),
        _ => false,
    };
    files(dir).into_iter().filter(is_project_file).collect()
}

/// Every file under `dir`, at any depth, sorted.
fn all_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = files(dir);
    for sub in subfolders(dir) {
        found.extend(all_files(&sub));
    }
    found.sort();
    found
}

/// Optional implementation-generated documents under `$BZF_DOCUMENTS`: the building model's documents by their schema's name, and the store tests' project folders,
/// whose own files are checked here (the project file, the revisions reachable from the heads, the heads, the devices'
/// records, `received.json`, `versand.json`). The store's tests stand any JSON in for a building, so the building
/// model's documents are checked from the separate document fixture directories.
#[test]
fn the_documents_our_tests_write() {
    let Some(root) = std::env::var_os("BZF_DOCUMENTS").map(PathBuf::from) else {
        eprintln!("BZF_DOCUMENTS is not set: skipping optional implementation-generated fixtures.");
        return;
    };
    let s = Schemas::new();
    let mut checked: BTreeMap<String, usize> = BTreeMap::new();
    let mut errors = Vec::new();
    let mut check = |target: &str, path: &Path, doc: &Value| {
        *checked.entry(target.to_string()).or_default() += 1;
        errors.extend(s.errors(target, doc).into_iter().map(|e| format!("{} as {target}: {e}", path.display())));
    };
    for target in ["building", "project", "plan-state", "plan-import", "result"] {
        for file in files(&root.join(target)) {
            check(target, &file, &read(&file));
        }
    }
    for project in projects(&root.join("folders")) {
        let store = project.join(".bauzertifikate");
        for file in project_files(&project) {
            check("bzf", &file, &read(&file));
        }
        let mut revisions = Vec::new();
        for file in files(&store.join("heads")) {
            let Some(head) = arrived(&file) else { continue };
            revisions.extend(head["revision"].as_str().map(String::from));
            check("revision#/$defs/head", &file, &head);
        }
        for file in files(&store.join("devices")) {
            check("revision#/$defs/device", &file, &read(&file));
        }
        // Where the object `hash` lies; nowhere for a name that isn't a hash.
        let object =
            |hash: &str| store.join("objects").join(hash.get(..2).unwrap_or("")).join(hash.get(2..).unwrap_or(""));
        let mut seen = std::collections::HashSet::new();
        while let Some(hash) = revisions.pop() {
            // A head may name objects a sync has not brought yet.
            let Some(revision) = arrived(&object(&hash)).filter(|_| seen.insert(hash.clone())) else { continue };
            check("revision", &object(&hash), &revision);
            let parents = revision["parents"].as_array().into_iter().flatten().filter_map(Value::as_str);
            revisions.extend(parents.map(String::from));
            if let Some(received) = revision["tree"]["received.json"].as_str().and_then(|h| arrived(&object(h))) {
                check("received", &object(revision["tree"]["received.json"].as_str().unwrap()), &received);
            }
        }
        let daten = project.join("Daten/received.json");
        if daten.is_file() {
            check("received", &daten, &read(&daten));
        }
        for issue in subfolders(&project.join("Versendet")) {
            check("versand", &issue.join("versand.json"), &read(&issue.join("versand.json")));
        }
    }
    eprintln!("checked: {checked:?}");
    assert!(errors.is_empty(), "{} invalid:\n{}", errors.len(), errors.join("\n"));
    for target in ["building", "project", "plan-state", "plan-import", "bzf", "revision", "received", "versand"] {
        assert!(checked.contains_key(target), "no {target} documents in the BZF_DOCUMENTS fixture directory");
    }
}

/// The files directly in `dir`, sorted; none where it doesn't exist.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.unwrap().path()).filter(|p| p.is_file()).collect(),
        Err(_) => Vec::new(),
    };
    files.sort();
    files
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries.map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect(),
        Err(_) => Vec::new(),
    };
    dirs.sort();
    dirs
}

/// The project folders under `dir`, at any depth: those with a store. (A test also puts a file named like a project
/// file beside them that is none, which the store refuses as foreign.)
fn projects(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for sub in subfolders(dir) {
        if sub.join(".bauzertifikate").is_dir() {
            found.push(sub);
        } else {
            found.extend(projects(&sub));
        }
    }
    found
}
