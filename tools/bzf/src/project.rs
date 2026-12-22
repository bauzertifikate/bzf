// SPDX-License-Identifier: Apache-2.0 OR MIT
//! A project as its files, from a folder or a `.bzf` file, and what can be told of it without the program that
//! wrote it: whether its documents are valid, whether its results are current, who signed them.

use crate::canonical::{hash, names_twice};
use crate::schemas::{Schemas, schema_of};
use crate::{signature, variant, way_back};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

/// A project's files by their paths in the folder, with `/` between the parts.
pub type Tree = BTreeMap<String, Vec<u8>>;

/// The store's directory.
pub const STORE: &str = ".bauzertifikate/";

/// The files of the folder `dir`. Links are not followed, and hidden files other than the store are left out (a
/// system's `.DS_Store` is no part of a project).
pub fn read_folder(dir: &Path) -> Result<Tree, String> {
    fn walk(dir: &Path, prefix: &str, tree: &mut Tree) -> Result<(), String> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .and_then(|entries| entries.collect::<Result<Vec<_>, _>>())
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{prefix}{name}");
            let kind = entry.file_type().map_err(|e| format!("{path}: {e}"))?;
            if name.starts_with('.') && format!("{path}/") != STORE {
                continue;
            }
            if kind.is_dir() {
                walk(&entry.path(), &format!("{path}/"), tree)?;
            } else if kind.is_file() {
                tree.insert(path.clone(), fs::read(entry.path()).map_err(|e| format!("{path}: {e}"))?);
            }
        }
        Ok(())
    }
    let mut tree = Tree::new();
    walk(dir, "", &mut tree)?;
    Ok(tree)
}

/// The project files at the folder's root: `<Name>.bzfproj`, and `<Name>.bzf` as edition 0.1 named it (JSON, where
/// an archive starts with `PK`).
pub fn project_files(tree: &Tree) -> Vec<&str> {
    let is_project_file = |(name, bytes): &(&String, &Vec<u8>)| {
        !name.contains('/') && (name.ends_with(".bzfproj") || (name.ends_with(".bzf") && bytes.first() == Some(&b'{')))
    };
    tree.iter().filter(is_project_file).map(|(name, _)| name.as_str()).collect()
}

/// The documents under `Daten/` that are JSON, by their paths there.
pub fn documents(tree: &Tree) -> BTreeMap<String, Value> {
    let under = tree.iter().filter_map(|(path, bytes)| Some((path.strip_prefix("Daten/")?, bytes)));
    under.filter_map(|(path, bytes)| Some((path.to_string(), serde_json::from_slice(bytes).ok()?))).collect()
}

/// The inputs of a result or an issue that are no longer the project's documents: changed since, or not there. A
/// result is current while there are none, whatever else in the project changed.
pub fn not_current(record: &Value, documents: &BTreeMap<String, Value>) -> Vec<String> {
    let inputs = record["inputs"].as_object().into_iter().flatten();
    let changed = inputs.filter(|(path, named)| documents.get(*path).map(hash).as_deref() != named.as_str());
    changed.map(|(path, _)| path.clone()).collect()
}

/// Where an issue does not state the result it names: a figure the issue states for a state is the result's figure
/// for it, the result's inputs are among the issue's, and both name the same method, basis and kernel version.
pub fn not_as_calculated(issue: &Value, result: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let calculated = |state: &Value| result["figures"].as_array().into_iter().flatten().find(|f| &f["state"] == state);
    for issued in issue["figures"].as_array().into_iter().flatten() {
        let Some(figures) = calculated(&issued["state"]) else {
            errors.push(format!("the result has no figures for {}", issued["state"]));
            continue;
        };
        for (key, value) in issued.as_object().into_iter().flatten() {
            if figures.get(key) != Some(value) {
                errors.push(format!("{} {key}: issued {value}, calculated {:?}", issued["state"], figures.get(key)));
            }
        }
    }
    for (path, named) in result["inputs"].as_object().into_iter().flatten() {
        if issue["inputs"].get(path) != Some(named) {
            errors.push(format!("the result was made from another {path}"));
        }
    }
    for key in ["method", "basis", "kernelVersion"] {
        if issue.get(key).is_some() && result.get(key).is_some() && issue[key] != result[key] {
            errors.push(format!("{key}: issued {}, calculated {}", issue[key], result[key]));
        }
    }
    errors
}

/// Where a result of a roadmap is not that roadmap's: the roadmap is one of its inputs, a state it has figures for is
/// the building as it stands, the target, one of the roadmap's steps or a variant (since 0.4), and it was calculated by
/// the method the roadmap rests on.
pub fn not_the_roadmaps(result: &Value, documents: &BTreeMap<String, Value>) -> Vec<String> {
    let Some(id) = result.get("roadmap").and_then(Value::as_str) else { return Vec::new() };
    let path = format!("roadmaps/{id}.json");
    if result["inputs"].get(&path).is_none() {
        return vec![format!("{path} is not among its inputs")];
    }
    // A roadmap that is not here (a share without it) cannot be compared; the result is then not current anyway.
    let Some(roadmap) = documents.get(&path) else { return Vec::new() };
    let mut errors = Vec::new();
    let steps: Vec<&Value> = roadmap["steps"].as_array().into_iter().flatten().map(|step| &step["id"]).collect();
    for figures in result["figures"].as_array().into_iter().flatten() {
        let state = &figures["state"];
        let variant = state.as_str().is_some_and(|id| documents.contains_key(&crate::variant::path_of(id)));
        if state != "current" && state != "target" && !steps.contains(&state) && !variant {
            errors.push(format!("figures for {state}, which is no step of the roadmap"));
        }
    }
    let planned = &roadmap["assumptions"]["method"];
    if planned.is_string() && result.get("method").is_some() && planned != &result["method"] {
        errors.push(format!("calculated by {}, the roadmap rests on {planned}", result["method"]));
    }
    errors
}

/// Calls `f` with every value in `value`, at any depth.
pub(crate) fn each(value: &Value, f: &mut impl FnMut(&Value)) {
    f(value);
    match value {
        Value::Object(map) => map.values().for_each(|item| each(item, f)),
        Value::Array(items) => items.iter().for_each(|item| each(item, f)),
        _ => {}
    }
}

/// The ids of every item in `documents`.
pub(crate) fn ids<'a>(documents: impl Iterator<Item = &'a Value>) -> HashSet<String> {
    let mut ids = HashSet::new();
    for doc in documents {
        each(doc, &mut |value| {
            if let Some(id) = value.get("id").and_then(Value::as_str) {
                ids.insert(id.to_string());
            }
        });
    }
    ids
}

/// The items a planned step adds that a building document already holds. The building is the building as it stands,
/// so what a planned step is still to add is not in it.
pub fn later_state(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let held = ids(documents.iter().filter(|(path, _)| path.starts_with("buildings/")).map(|(_, doc)| doc));
    let mut found = Vec::new();
    for (path, doc) in documents.iter().filter(|(p, _)| p.starts_with("roadmaps/")) {
        // A step is planned where its status is left out.
        let planned = |step: &&Value| step.get("status").is_none_or(|s| s.as_str() == Some("planned"));
        for step in doc["steps"].as_array().into_iter().flatten().filter(planned) {
            let measures = step["measures"].as_array().into_iter().flatten();
            for change in measures.flat_map(|m| m["changes"].as_array().into_iter().flatten()) {
                let added = change["item"]["id"].as_str().filter(|_| change["op"] == "add");
                if let Some(id) = added.filter(|id| held.contains(*id)) {
                    found.push(format!("{path}: a planned step adds {id}, which a building already holds"));
                }
            }
        }
    }
    found
}

/// The ids roadmaps and costs refer to that no document of the project has.
pub fn dangling(documents: &BTreeMap<String, Value>) -> Vec<String> {
    // What only a variant adds is in no state a roadmap's steps or costs can name.
    let ids = ids(documents.iter().filter(|(p, _)| !p.starts_with("variants/")).map(|(_, doc)| doc));
    let mut found = Vec::new();
    for (path, doc) in documents.iter().filter(|(p, _)| p.starts_with("roadmaps/") || p.starts_with("costs/")) {
        let mut refs = Vec::new();
        for step in doc["steps"].as_array().into_iter().flatten() {
            for measure in step["measures"].as_array().into_iter().flatten() {
                refs.extend(measure["affects"].as_array().into_iter().flatten().cloned());
                for change in measure["changes"].as_array().into_iter().flatten() {
                    refs.extend([&change["target"], &change["into"]].into_iter().filter(|v| v.is_string()).cloned());
                }
            }
        }
        refs.extend([&doc["building"], &doc["roadmap"]].into_iter().filter(|v| v.is_string()).cloned());
        for measure in doc["measures"].as_array().into_iter().flatten() {
            refs.push(measure["measure"].clone());
        }
        for id in refs.iter().filter_map(Value::as_str) {
            if !ids.contains(id) {
                found.push(format!("{path} refers to {id}, which no document has"));
            }
        }
    }
    found
}

/// A wall as the openings of a pair are judged on it: its line, its storey's level and the openings it hosts.
type Host<'a> = ([[f64; 2]; 2], f64, Vec<&'a Value>);

/// What a document says against itself that its schema cannot catch: the parts of an inhomogeneous layer that do not
/// add up to the whole layer, a pair of μ values whose first is the higher, a hot-water share larger than the amount
/// it is part of, an unpaired `between` wall, one that says `exterior`, two openings of a pair over the same stretch, a
/// roof opening or dormer naming a missing host plate, a dormer whose outline is no rectangle, or a dormer whose `top`
/// contradicts its `kind` and `eaves`; and what a building document says against itself about evidence, layer ids,
/// stated spaces and classifications ([`crate::facts::contradictions`]), and about its inventory: components, constituents,
/// amounts as installed and kept solids ([`crate::inventory::contradictions`]).
pub fn inconsistent(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = crate::facts::contradictions(documents);
    found.extend(crate::inventory::contradictions(documents));
    found.extend(crate::shape::contradictions(documents));
    for (path, doc) in documents.iter().filter(|(path, _)| schema_of(path).is_some()) {
        each(doc, &mut |value| {
            let layers = value.get("layers").and_then(Value::as_array).into_iter().flatten();
            for layer in layers {
                let parts = layer.get("parts").and_then(Value::as_array);
                let fractions: Vec<f64> = parts.into_iter().flatten().filter_map(|p| p["fraction"].as_f64()).collect();
                let sum: f64 = fractions.iter().sum();
                if !fractions.is_empty() && (sum - 1.0).abs() > 1e-6 {
                    found.push(format!("{path}: the parts of a layer add up to {sum}, not 1"));
                }
                let materials =
                    std::iter::once(&layer["material"]).chain(parts.into_iter().flatten().map(|p| &p["material"]));
                for material in materials {
                    if let Some([lower, upper]) = material["mu"].as_array().map(Vec::as_slice)
                        && lower.as_f64() > upper.as_f64()
                    {
                        found.push(format!("{path}: {} has μ {lower}/{upper}, the lower value last", material["name"]));
                    }
                }
            }
        });
        if path.starts_with("buildings/") {
            let parts = doc["parts"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            let mut walls: BTreeMap<&str, (usize, Option<&str>)> = BTreeMap::new();
            // Each wall's line, its storey's level and the openings it hosts, for the openings of a pair.
            let mut hosts: BTreeMap<&str, Host> = BTreeMap::new();
            for (pi, part) in parts.iter().enumerate() {
                for st in part["storeys"].as_array().into_iter().flatten() {
                    let level = st["level"].as_f64().unwrap_or(0.0);
                    for w in st["walls"].as_array().into_iter().flatten() {
                        let Some(id) = w["id"].as_str() else { continue };
                        walls.insert(id, (pi, w["between"].as_str()));
                        if w["between"].is_string() && w["exterior"] == true {
                            found.push(format!(
                                "{path}: wall {id} stands between two parts and says exterior: it faces the other part"
                            ));
                        }
                        let p = |k: usize| [0, 1].map(|c| w["line"][k][c].as_f64().unwrap_or(0.0));
                        let openings: Vec<&Value> = (st["openings"].as_array().into_iter().flatten())
                            .filter(|o| o["host"].as_str() == Some(id))
                            .collect();
                        hosts.insert(id, ([p(0), p(1)], level, openings));
                    }
                }
            }
            // An opening between two parts is recorded once, in one half: the box of each, along the first half's line
            // and over ±0,00.
            let boxes = |id: &str, along: ([f64; 2], [f64; 2])| -> Vec<(String, [f64; 4])> {
                let Some((line, level, openings)) = hosts.get(id) else { return Vec::new() };
                let len = ((line[1][0] - line[0][0]).powi(2) + (line[1][1] - line[0][1]).powi(2)).sqrt().max(1.0);
                let u = [(line[1][0] - line[0][0]) / len, (line[1][1] - line[0][1]) / len];
                let at = |s: f64| {
                    let q = [line[0][0] + u[0] * s, line[0][1] + u[1] * s];
                    (q[0] - along.0[0]) * along.1[0] + (q[1] - along.0[1]) * along.1[1]
                };
                (openings.iter())
                    .map(|o| {
                        let (offset, width) = (o["offset"].as_f64().unwrap_or(0.0), o["width"].as_f64().unwrap_or(0.0));
                        let z0 = level + o["sill"].as_f64().unwrap_or(0.0);
                        let (s0, s1) = (at(offset), at(offset + width));
                        (o["id"].to_string(), [s0.min(s1), s0.max(s1), z0, z0 + o["height"].as_f64().unwrap_or(0.0)])
                    })
                    .collect()
            };
            for (&id, &(_, between)) in &walls {
                let Some(partner) = between.filter(|p| *p > id) else { continue };
                let Some((line, ..)) = hosts.get(id) else { continue };
                let len = ((line[1][0] - line[0][0]).powi(2) + (line[1][1] - line[0][1]).powi(2)).sqrt().max(1.0);
                let along = (line[0], [(line[1][0] - line[0][0]) / len, (line[1][1] - line[0][1]) / len]);
                for (a, ra) in boxes(id, along) {
                    for (b, rb) in boxes(partner, along) {
                        if ra[0] < rb[1] && rb[0] < ra[1] && ra[2] < rb[3] && rb[2] < ra[3] {
                            found.push(format!(
                                "{path}: openings {a} and {b} both stand in the wall between {id} and {partner}: an \
                                 opening between two parts is recorded once, in one half"
                            ));
                        }
                    }
                }
            }
            for (&id, &(pi, between)) in &walls {
                let Some(partner) = between else { continue };
                match walls.get(partner) {
                    None => found
                        .push(format!("{path}: wall {id} names between {partner}, which is no wall of the building")),
                    Some(&(other_pi, _)) if other_pi == pi => {
                        found.push(format!("{path}: wall {id} names between {partner} in the same part"));
                    }
                    Some(&(_, back)) if back != Some(id) => {
                        found.push(format!("{path}: wall {id} names between {partner}, which does not name it back"));
                    }
                    Some(_) => {}
                }
            }
            for part in parts {
                let roof_ids: HashSet<&str> =
                    part["roofs"].as_array().into_iter().flatten().filter_map(|r| r["id"].as_str()).collect();
                for ro in part["roofOpenings"].as_array().into_iter().flatten() {
                    if let Some(host) = ro["host"].as_str()
                        && !roof_ids.contains(host)
                    {
                        found.push(format!(
                            "{path}: roof opening {} names host {host}, which is no roof plate of its part",
                            ro["id"]
                        ));
                    }
                }
                for d in part["dormers"].as_array().into_iter().flatten() {
                    if let Some(host) = d["host"].as_str()
                        && !roof_ids.contains(host)
                    {
                        found.push(format!(
                            "{path}: dormer {} names host {host}, which is no roof plate of its part",
                            d["id"]
                        ));
                    }
                    let corners: Vec<[f64; 2]> = (d["outline"].as_array().into_iter().flatten())
                        .map(|p| [p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0)])
                        .collect();
                    if let [p0, p1, p2, p3] = corners.as_slice() {
                        let (f, r) = ([p1[0] - p0[0], p1[1] - p0[1]], [p2[0] - p1[0], p2[1] - p1[1]]);
                        let w = (f[0] * f[0] + f[1] * f[1]).sqrt();
                        let fourth = [p0[0] + r[0], p0[1] + r[1]];
                        let square = w >= 1.0 && (f[0] * r[0] + f[1] * r[1]).abs() / w <= 1.0;
                        if !square || ((p3[0] - fourth[0]).powi(2) + (p3[1] - fourth[1]).powi(2)).sqrt() > 1.0 {
                            found.push(format!(
                                "{path}: dormer {} has an outline that is no rectangle, for which SOLIDS.md has no rule",
                                d["id"]
                            ));
                        }
                    }
                    if let (Some(kind), Some(eaves), Some(top)) =
                        (d["kind"].as_str(), d["eaves"].as_i64(), d["top"].as_i64())
                    {
                        let bad = match kind {
                            "flat" => top != eaves,
                            "shed" => top < eaves,
                            "gable" | "hip" => top <= eaves,
                            _ => false,
                        };
                        if bad {
                            found.push(format!(
                                "{path}: dormer {} ({kind}) has top {top} against eaves {eaves}",
                                d["id"]
                            ));
                        }
                    }
                }
            }
        }
        if !path.starts_with("consumption/") {
            continue;
        }
        for period in doc["periods"].as_array().into_iter().flatten() {
            let (Some(amount), Some(share)) = (period["amount"].as_f64(), period["hotWater"].as_f64()) else {
                continue;
            };
            let same_unit = period.get("hotWaterUnit").is_none_or(|unit| unit == &period["unit"]);
            if same_unit && share > amount {
                found.push(format!(
                    "{path}: the period from {} has a hot-water share of {share}, more than its amount {amount}",
                    period["from"]
                ));
            }
        }
    }
    found
}

/// The result records of a project by their paths, with the signature files beside each by their names.
pub fn results(tree: &Tree) -> Vec<(&str, Vec<(&str, &str)>)> {
    let records = tree.keys().filter(|path| path.starts_with("Ergebnisse/") && path.ends_with("/ergebnis.json"));
    let beside = |record: &str| {
        let folder = record.strip_suffix("ergebnis.json").unwrap_or(record);
        let files = tree.keys().filter_map(move |path| Some((path.as_str(), path.strip_prefix(folder)?)));
        files.filter_map(|(path, file)| Some((signature::name_of(file)?, path))).collect()
    };
    records.map(|record| (record.as_str(), beside(record))).collect()
}

/// What checking a project found: what is wrong with it, and what a reader should know of it.
#[derive(Debug, Default)]
pub struct Report {
    /// What breaks a rule of the format.
    pub errors: Vec<String>,
    /// What is as the format allows and still worth knowing: a result that is no longer current, who signed.
    pub notes: Vec<String>,
    /// How many documents and records were checked against a schema.
    pub checked: usize,
}

/// Checks a project's files against the format: its project file, the documents under `Daten/`, the references
/// between them, the result records with their inputs and signatures, and the issues.
pub fn check(tree: &Tree, schemas: &Schemas) -> Report {
    let mut report = Report::default();
    let parsed =
        |path: &str| serde_json::from_slice::<Value>(&tree[path]).map_err(|e| format!("{path}: not JSON: {e}"));
    // A name twice in one object: the document has no hash every reader agrees on (HASHES.md).
    let twice = |path: &str| -> Vec<String> {
        let names = names_twice(&tree[path]).unwrap_or_default();
        names.iter().map(|name| format!("{path}: the name \"{name}\" twice in one object")).collect()
    };
    let validate = |report: &mut Report, schema: &str, path: &str, doc: &Value| {
        report.checked += 1;
        report.errors.extend(schemas.errors(schema, doc).into_iter().map(|e| format!("{path} as {schema}: {e}")));
    };

    match project_files(tree)[..] {
        [file] => {
            match parsed(file) {
                Ok(doc) => validate(&mut report, "bzf", file, &doc),
                Err(e) => report.errors.push(e),
            }
            if !file.ends_with(".bzfproj") {
                report.notes.push(format!("{file}: the project file has its name of edition 0.1 (now <Name>.bzfproj)"));
            }
        }
        [] => report.errors.push("no project file <Name>.bzfproj at the root".into()),
        _ => report.errors.push("more than one project file at the root".into()),
    }

    let root = tree.contains_key("Daten/project.json").then(|| parsed("Daten/project.json").ok()).flatten();
    for path in tree.keys().filter(|path| path.starts_with("Daten/")) {
        let name = &path["Daten/".len()..];
        match (schema_of(name), parsed(path)) {
            (Some(schema), Ok(doc)) => validate(&mut report, schema, path, &doc),
            (Some(_), Err(e)) => report.errors.push(e),
            // A program's own document is not described here. As a document of the project it is still JSON.
            (None, Err(e)) if path.ends_with(".json") => report.errors.push(e),
            (None, _) => {
                let class = schemas.class(name, root.as_ref());
                let class =
                    class.map_or("no class, so it stays with its organisation".into(), |c| format!("class {c}"));
                report.notes.push(format!("{path}: an app's own document ({class}), not checked against a schema"));
            }
        }
        report.errors.extend(twice(path));
    }
    let documents = documents(tree);
    report.errors.extend(dangling(&documents));
    report.errors.extend(later_state(&documents));
    report.errors.extend(inconsistent(&documents));
    report.notes.extend(crate::facts::notes(&documents));
    report.notes.extend(crate::inventory::notes(&documents));
    report.notes.extend(crate::shape::notes(&documents));
    let (errors, notes) = crate::outcome::check(&documents);
    report.errors.extend(errors);
    report.notes.extend(notes);
    report.errors.extend(variant::errors(&documents));
    report.notes.extend(variant::notes(&documents, &[], schemas));

    let mut held = BTreeMap::new();
    for (path, signatures) in results(tree) {
        let doc = match parsed(path) {
            Ok(doc) => doc,
            Err(e) => {
                report.errors.push(e);
                continue;
            }
        };
        validate(&mut report, "result", path, &doc);
        report.errors.extend(twice(path));
        report.errors.extend(not_the_roadmaps(&doc, &documents).into_iter().map(|e| format!("{path}: {e}")));
        report.errors.extend(crate::shape::not_one_building(&doc).into_iter().map(|e| format!("{path}: {e}")));
        report.errors.extend(variant::not_among_inputs(&doc, &documents).into_iter().map(|e| format!("{path}: {e}")));
        report.errors.extend(way_back::not_as_named(tree, path, &doc));
        report.errors.extend(way_back::not_its_stage(&doc, &documents).into_iter().map(|e| format!("{path}: {e}")));
        // The tables of values per item beside it (README, "Values back into the source model").
        let named: Vec<String> = way_back::named(path, &doc).into_iter().map(|(file, _)| file).collect();
        let folder = way_back::folder(path);
        let beside = tree.keys().filter(|file| file.strip_prefix(folder).is_some_and(way_back::is_table));
        for file in beside {
            let table = match parsed(file) {
                Ok(table) => table,
                Err(e) => {
                    report.errors.push(e);
                    continue;
                }
            };
            validate(&mut report, "item-values", file, &table);
            report.errors.extend(twice(file));
            if !named.contains(file) {
                report.notes.push(format!("{file}: not named by its result record, so no part of that result"));
                continue;
            }
            let current = not_current(&doc, &documents).is_empty();
            let (errors, notes) = way_back::check_table(&table, &doc, &documents, current);
            report.errors.extend(errors.into_iter().map(|e| format!("{file}: {e}")));
            report.notes.extend(notes.into_iter().map(|n| format!("{file}: {n}")));
        }
        held.insert(hash(&doc), doc.clone());
        if doc["inputs"].as_object().is_none_or(|inputs| inputs.is_empty()) {
            report.notes.push(format!("{path}: names no documents, so it is current only at its revision"));
        } else {
            let changed = not_current(&doc, &documents);
            let (gone, changed): (Vec<_>, Vec<_>) = changed.into_iter().partition(|p| !documents.contains_key(p));
            match (changed.is_empty(), gone.is_empty()) {
                (true, true) => report.notes.push(format!("{path}: current")),
                (false, _) => report.notes.push(format!("{path}: stale, changed since: {}", changed.join(", "))),
                (true, false) => report.notes.push(format!("{path}: cannot be told, not here: {}", gone.join(", "))),
            }
        }
        for (name, file) in signatures {
            let text = String::from_utf8_lossy(&tree[file]);
            match signature::verify(&doc, &text) {
                Ok(signer) => {
                    let own =
                        if signer.issuer == signer.subject { ", by a certificate of the signer's own" } else { "" };
                    let late = if signer.in_validity { "" } else { ", at a time outside the certificate's validity" };
                    report.notes.push(format!("{path}: signed ({name}) by {}{own}{late}", signer.subject));
                }
                Err(signature::Failure::Unsupported(algorithm)) => {
                    report.notes.push(format!("{file}: signed with {algorithm}, which this program does not verify"))
                }
                Err(failure) => report.errors.push(format!("{file}: {failure}")),
            }
        }
    }

    let issues = tree.keys().filter(|path| path.starts_with("Versendet/") && path.ends_with("/versand.json"));
    for path in issues.filter(|path| path.matches('/').count() == 2) {
        let doc = match parsed(path) {
            Ok(doc) => doc,
            Err(e) => {
                report.errors.push(e);
                continue;
            }
        };
        validate(&mut report, "versand", path, &doc);
        // An issue states the figures of the result it names. One whose result was replaced since is as it was
        // issued: the store keeps that result, and this program does not read the store.
        match doc.get("result").and_then(Value::as_str).map(|named| held.get(named)) {
            Some(Some(result)) => {
                let differs = not_as_calculated(&doc, result);
                report.errors.extend(differs.into_iter().map(|e| format!("{path}: {e}")));
            }
            Some(None) => {
                let note = "the result it issued has been replaced since (the store keeps it)";
                report.notes.push(format!("{path}: {note}"));
            }
            None => {}
        }
    }
    if tree.keys().any(|path| path.starts_with(STORE)) {
        report.notes.push("the store (.bauzertifikate/) is not checked by this program".into());
    }
    report
}

/// What of a project is a snapshot: everything but the store.
pub fn snapshot(tree: &Tree) -> Tree {
    tree.iter()
        .filter(|(path, _)| !path.starts_with(STORE))
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect()
}

/// What the person who shares a project chose (README, "Passing on").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sharing {
    /// The photos go too: they show people's homes, so they go only when chosen.
    pub photos: bool,
    /// What the owner's consent covers (party.json, a consent's `documents`): paths or their prefixes, of a document
    /// from `Daten/` on (`buildings/`), of a received file or a result from the project folder on (`Dokumente/`,
    /// `Ergebnisse/`). Everything a share may hold where there is none.
    pub covers: Option<Vec<String>>,
}

impl Sharing {
    fn covers(&self, path: &str) -> bool {
        self.covers.as_ref().is_none_or(|covered| covered.iter().any(|c| path == c || prefix_of(c, path)))
    }
}

/// Whether the path prefix `prefix` leads to `path`: `buildings/` and `buildings` to what lies in that folder.
fn prefix_of(prefix: &str, path: &str) -> bool {
    path.strip_prefix(prefix).is_some_and(|rest| prefix.ends_with('/') || rest.starts_with('/'))
}

/// What the consent `id` of one of the project's parties lets a share hold on `today` (`YYYY-MM-DD`); an error where
/// there is none of that id, it was withdrawn or holds no longer, or something of it is in conflict, which a person
/// has to settle before anyone relies on it.
pub fn consented(tree: &Tree, id: &str, today: &str) -> Result<Option<Vec<String>>, String> {
    let documents = documents(tree);
    let parties = documents.iter().filter(|(path, _)| path.starts_with("parties/")).map(|(_, doc)| doc);
    let consents = parties.flat_map(|doc| doc["consents"].as_array().into_iter().flatten());
    let Some(consent) = consents.into_iter().find(|c| c["id"].as_str() == Some(id)) else {
        return Err(format!("no party of the project gave a consent {id}"));
    };
    if conflicting(consent) {
        return Err(format!("the consent {id} holds a conflict nobody has settled"));
    }
    match &consent["withdrawn"] {
        Value::Null => {}
        withdrawn => return Err(format!("the consent {id} was withdrawn: {withdrawn}")),
    }
    match &consent["until"] {
        Value::Null => {}
        Value::String(until) if until.as_str() >= today => {}
        until => return Err(format!("the consent {id} held until {until}")),
    }
    match &consent["documents"] {
        Value::Null => Ok(None),
        Value::Array(paths) => Ok(Some(paths.iter().filter_map(Value::as_str).map(String::from).collect())),
        _ => Err(format!("the consent {id} does not say which documents it covers")),
    }
}

/// Whether `value` holds a conflict, at any depth.
fn conflicting(value: &Value) -> bool {
    match value {
        Value::Object(map) => map.contains_key("$conflict") || map.values().any(conflicting),
        Value::Array(list) => list.iter().any(conflicting),
        _ => false,
    }
}

/// The class of a received file (received.json `class`): stated, or `commercial` for a contract or a bill, else
/// `building`.
fn class_of_file(file: &Value) -> &str {
    let money = file["type"] == "contract" || file["type"] == "bill";
    let by_type = if money { "commercial" } else { "building" };
    file.get("class").map_or(by_type, |class| class.as_str().unwrap_or_default())
}

/// The folders of a project that hold received files, and no other: a file listed in another stays behind.
const RECEIVED: [&str; 3] = ["Zeichnungen", "Fotos", "Dokumente"];

/// A file's name as names are compared (received.json `name`): NFC-normalised, without regard to case.
fn same_name(name: &str) -> String {
    name.nfc().flat_map(char::to_lowercase).nfc().collect()
}

/// The texts `value` is or, in conflict, may turn out to be.
fn texts(value: &Value) -> Vec<&str> {
    let either = value["$conflict"]["values"].as_array().into_iter().flatten().filter_map(Value::as_str);
    value.as_str().into_iter().chain(either).collect()
}

/// The received files of `tree` that may leave the organisation by what `received` (received.json) says of them. A
/// name received again in place has a newer entry after the older, and the newest says what holds for the file. An
/// entry in conflict keeps its file back.
fn passed_on<'t>(tree: &'t Tree, received: &Value, sharing: &Sharing) -> Vec<&'t str> {
    let mut newest: BTreeMap<(&str, String), &Value> = BTreeMap::new();
    for file in received["files"].as_array().into_iter().flatten() {
        for folder in texts(&file["folder"]) {
            for name in texts(&file["name"]) {
                newest.insert((folder, same_name(name)), file);
            }
        }
    }
    let goes = |path: &str| {
        let Some((folder, name)) = path.split_once('/').filter(|(folder, _)| RECEIVED.contains(folder)) else {
            return false;
        };
        let Some(file) = newest.get(&(folder, same_name(name))) else { return false };
        let photo = folder == "Fotos" || file["role"] == "photos" || file["type"] == "photo";
        !conflicting(file)
            && class_of_file(file) == "building"
            && file["mayPassOn"] != false
            && (sharing.photos || !photo)
            && sharing.covers(path)
    };
    tree.keys().map(String::as_str).filter(|path| goes(path)).collect()
}

/// What of a project may leave its organisation (README, "Privacy" and "Passing on"): the project file, the documents
/// of the class `building`, the received files `received.json` lists that are of the class `building` and may be
/// passed on (`mayPassOn`), the photos among them only where chosen, and the result records with their signatures and
/// the files they name (`files`), each record whole or not at all. No store, no issues, no document about people or
/// money, no app's document whose class the root does not give, and nothing the consent given does not cover. A
/// document goes as it is: a share never takes something out of one, which would change its hash.
pub fn share(tree: &Tree, schemas: &Schemas, sharing: &Sharing) -> Tree {
    let documents = documents(tree);
    let root = documents.get("project.json");
    let mut names: HashSet<String> = project_files(tree).into_iter().map(String::from).collect();
    for path in tree.keys().filter_map(|path| path.strip_prefix("Daten/")) {
        if schemas.class(path, root).as_deref() == Some("building") && (path == "project.json" || sharing.covers(path))
        {
            names.insert(format!("Daten/{path}"));
        }
    }
    let received = documents.get("received.json");
    names.extend(received.into_iter().flat_map(|doc| passed_on(tree, doc, sharing)).map(String::from));
    for (record, signatures) in results(tree) {
        if !sharing.covers(record) {
            continue;
        }
        names.insert(record.to_string());
        names.extend(signatures.into_iter().map(|(_, file)| file.to_string()));
        if let Ok(doc) = serde_json::from_slice::<Value>(&tree[record]) {
            names.extend(way_back::named(record, &doc).into_iter().map(|(file, _)| file));
        }
    }
    tree.iter().filter(|(path, _)| names.contains(*path)).map(|(path, bytes)| (path.clone(), bytes.clone())).collect()
}
