//! The names the last released edition typed stay in the schemas. For every schema of edition 0.5.0, as released
//! (`tests/edition-0.5.0/`, copied unchanged from the tag `v0.5.0`), every name under `properties` and `$defs` at every
//! path and every `enum` value is still at the same path of the current schema, and no `required` list of the release
//! has gained a name. A schema keeps the fields it does not know, so a name taken out by mistake still lets every
//! document validate; only this comparison notices.
//!
//! A deliberate removal is recorded in `REMOVED` with its reason, and in CHANGELOG.md.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// The last released edition, whose schemas are kept in `tests/edition-<RELEASED>/`. A patch edition changes no schema
/// (VERSIONING.md), so this stays on its x.y.0: 0.4.1 has the schemas of 0.4.0.
const RELEASED: &str = "0.5.0";

/// Deliberate removals: (file, path, name, reason). A name here may be missing from the current schema; a `required`
/// list may gain the name too.
const REMOVED: [(&str, &str, &str, &str); 2] = [
    (
        "building.json",
        "/$defs/condition/anyOf/1/required",
        "kind",
        "a condition of a newer kind names it: without this, `{}` and a known kind in a wrong shape were valid",
    ),
    ("building.json", "/$defs/roof/anyOf/1/required", "kind", "a roof of a newer kind names it, as a condition does"),
];

fn released() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/edition-{RELEASED}"))
}

fn current() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schema/bzf/1")
}

fn read(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn allowed(file: &str, path: &str, name: &str) -> bool {
    REMOVED.iter().any(|(f, p, n, _)| *f == file && *p == path && *n == name)
}

/// A JSON pointer one step further down.
fn down(path: &str, key: &str) -> String {
    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
}

/// What of the released schema `old` the current schema `new` of the same file has lost, one message each, naming the
/// file, the path in the released schema (a JSON pointer) and the name. The walk follows the keywords that hold
/// schemas, so a property that happens to be called `enum` or `properties` is a name, not a keyword. The branches of
/// `allOf`, `anyOf` and `oneOf` have no order: a released branch is compared with the current branch that keeps most of
/// it, so a branch added in between moves the others without losing anything.
///
/// A schema may move what it types behind its version guard (`then`) and there into a definition of its own (0.6 did so
/// with received.json, versand.json and result.json), so the current schema is compared as [`opened`].
fn lost(file: &str, old: &Value, new: &Value) -> Vec<String> {
    let mut messages = Vec::new();
    // Where the release already had the definition, the walk compares it among the `$defs`.
    let new = if old["then"]["$ref"].is_string() { new.clone() } else { opened(new) };
    walk(file, "", old, Some(&new), &mut messages);
    messages
}

/// `schema` with the definition its `then` refers to in the reference's place, and that definition's properties among
/// the root's own: what a document of this major version is held to.
fn opened(schema: &Value) -> Value {
    let mut schema = schema.clone();
    let target = schema["then"]["$ref"].as_str().and_then(|r| r.strip_prefix('#')).map(str::to_owned);
    if let Some(target) = target.and_then(|t| schema.pointer(&t).cloned()) {
        schema["then"] = target;
    }
    let typed = schema["then"]["properties"].as_object().cloned().unwrap_or_default();
    if let Some(root) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        for (name, sub) in typed {
            root.entry(name).or_insert(sub);
        }
    }
    schema
}

fn walk(file: &str, path: &str, old: &Value, new: Option<&Value>, messages: &mut Vec<String>) {
    let Some(schema) = old.as_object() else { return };
    let get = |keyword: &str| new.and_then(|n| n.get(keyword));
    for keyword in ["properties", "$defs"] {
        let Some(names) = schema.get(keyword).and_then(Value::as_object) else { continue };
        let at = down(path, keyword);
        for (name, sub) in names {
            let now = get(keyword).and_then(|n| n.get(name));
            if now.is_none() && !allowed(file, &at, name) {
                messages.push(format!("{file}: {at}: `{name}` is gone"));
            }
            walk(file, &down(&at, name), sub, now, messages);
        }
    }
    for keyword in ["patternProperties", "dependentSchemas"] {
        for (key, sub) in schema.get(keyword).and_then(Value::as_object).into_iter().flatten() {
            walk(file, &down(&down(path, keyword), key), sub, get(keyword).and_then(|n| n.get(key)), messages);
        }
    }
    for (i, sub) in schema.get("prefixItems").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let now = get("prefixItems").and_then(|n| n.get(i));
        walk(file, &down(&down(path, "prefixItems"), &i.to_string()), sub, now, messages);
    }
    for keyword in ["allOf", "anyOf", "oneOf"] {
        let branches = get(keyword).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        for (i, sub) in schema.get(keyword).and_then(Value::as_array).into_iter().flatten().enumerate() {
            let at = down(&down(path, keyword), &i.to_string());
            // The same place first, so that a tie keeps the branch where it was.
            let candidates = branches.get(i).into_iter().chain(branches.iter());
            let best = candidates
                .map(|now| {
                    let mut found = Vec::new();
                    walk(file, &at, sub, Some(now), &mut found);
                    found
                })
                .min_by_key(Vec::len);
            match best {
                Some(found) => messages.extend(found),
                None => walk(file, &at, sub, None, messages),
            }
        }
    }
    for keyword in [
        "items",
        "additionalProperties",
        "unevaluatedProperties",
        "unevaluatedItems",
        "contains",
        "propertyNames",
        "not",
        "if",
        "then",
        "else",
    ] {
        if let Some(sub) = schema.get(keyword) {
            walk(file, &down(path, keyword), sub, get(keyword), messages);
        }
    }
    if let Some(values) = schema.get("enum").and_then(Value::as_array) {
        let now = get("enum").and_then(Value::as_array);
        let at = down(path, "enum");
        for value in values {
            let name = value.to_string();
            if !now.is_some_and(|now| now.contains(value)) && !allowed(file, &at, &name) {
                messages.push(format!("{file}: {at}: {name} is gone"));
            }
        }
    }
    let required = |schema: Option<&Value>| -> Vec<String> {
        schema
            .and_then(|s| s.get("required"))
            .and_then(Value::as_array)
            .map(|r| r.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default()
    };
    let before = required(Some(old));
    let at = down(path, "required");
    for name in required(new) {
        if !before.contains(&name) && !allowed(file, &at, &name) {
            messages.push(format!("{file}: {at}: `{name}` is newly required"));
        }
    }
}

/// Every schema file of the release is still there and has lost nothing.
#[test]
fn the_released_names_stay() {
    let mut files: Vec<_> = fs::read_dir(released())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".json"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 16, "edition {RELEASED} released 16 schema files: {files:?}");
    let mut messages = Vec::new();
    for file in &files {
        let new = current().join(file);
        assert!(new.exists(), "{file} of edition {RELEASED} is gone");
        messages.extend(lost(file, &read(&released().join(file)), &read(&new)));
    }
    assert!(messages.is_empty(), "what edition {RELEASED} typed is gone or newly required:\n{}", messages.join("\n"));
    for (file, path, name, reason) in REMOVED {
        assert!(!reason.trim().is_empty(), "{file}: {path}: `{name}` is removed without a reason");
    }
}

/// The guard catches what happened once: a system that lost `feeds` (and the like) while other fields were added.
#[test]
fn the_guard_catches_a_lost_name() {
    let old = read(&released().join("building.json"));
    let mut new = read(&current().join("building.json"));
    assert!(lost("building.json", &old, &new).is_empty());

    for name in ["feeds", "serves", "location", "on", "product", "values"] {
        let mut taken = new.clone();
        let properties = taken.pointer_mut("/$defs/system/properties").unwrap().as_object_mut().unwrap();
        assert!(properties.remove(name).is_some(), "no system {name}");
        assert_eq!(
            lost("building.json", &old, &taken),
            [format!("building.json: /$defs/system/properties: `{name}` is gone")]
        );
    }

    // A name added to a released `required` list, a value taken out of an enum, a definition taken out.
    let mut taken = new.clone();
    taken.pointer_mut("/$defs/system/required").unwrap().as_array_mut().unwrap().push("feeds".into());
    assert_eq!(
        lost("building.json", &old, &taken),
        ["building.json: /$defs/system/required: `feeds` is newly required"]
    );

    let (path, value) = first_enum(&old, "").expect("an enum in building.json");
    let mut taken = new.clone();
    taken.pointer_mut(&path).unwrap().as_array_mut().unwrap().retain(|v| *v != value);
    assert_eq!(lost("building.json", &old, &taken), [format!("building.json: {path}: {value} is gone")]);

    new.pointer_mut("/$defs").unwrap().as_object_mut().unwrap().remove("system");
    assert!(lost("building.json", &old, &new).contains(&"building.json: /$defs: `system` is gone".to_owned()));
}

/// The first `enum` of a schema in the walk's order, with one of its values.
fn first_enum(schema: &Value, path: &str) -> Option<(String, Value)> {
    let object = schema.as_object()?;
    if let Some(value) = object.get("enum").and_then(Value::as_array).and_then(|v| v.first()) {
        return Some((down(path, "enum"), value.clone()));
    }
    for keyword in ["$defs", "properties"] {
        for (name, sub) in object.get(keyword).and_then(Value::as_object).into_iter().flatten() {
            if let Some(found) = first_enum(sub, &down(&down(path, keyword), name)) {
                return Some(found);
            }
        }
    }
    for (i, sub) in object.get("anyOf").and_then(Value::as_array).into_iter().flatten().enumerate() {
        if let Some(found) = first_enum(sub, &down(&down(path, "anyOf"), &i.to_string())) {
            return Some(found);
        }
    }
    None
}
