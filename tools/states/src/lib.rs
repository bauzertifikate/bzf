// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The states of a building (README, "Changes over time" and "Variants"): the building as it stands, the state after a
//! roadmap's step, a roadmap's target and a variant's state, derived from the project's documents as they lie. One
//! function, [`derive()`], tells whether a state can be derived (or why it is broken, or why this reader cannot tell
//! it) and gives the building document of the state, so that every program that calculates a state calculates the same
//! building.
//!
//! A state is derived and never stored: the building document is the building as it stands; a roadmap's planned steps
//! and a variant are lists of changes over it (`set`, `add`, `remove` on the building document's items by id, `app` on
//! an app's own documents). [`derive()`] applies them in the order the documents state, on a copy. The documents are
//! never changed. Changes of the op `app` are not applied: they are handed back in the documents' order, each with the
//! variant or step it came from, for the program that knows the app.
//!
//! What a state's id names decides what is done with it, by the role the id has (the one table, [`rule`]):
//!
//! | Named | As the state asked for | As a variant's `base` | As an earlier step of the roadmap |
//! |---|---|---|---|
//! | the building as it stands | the building | — | — |
//! | an open variant (`status` left out or `open`) | its base's state, then its changes | the same | — |
//! | an adopted variant | none of its own: closed | the building as it stands (its changes are in it) | — |
//! | a dropped variant | none: closed | broken | — |
//! | a variant of a status this reader does not know | unknown | unknown | — |
//! | a planned step (`status` left out or `planned`) | the planned steps up to it, in order | the same | applied |
//! | a done step | none of its own: closed | the building as it stands (its changes are in it) | not applied |
//! | a declined step | none: closed | broken | not applied |
//! | a step of a status this reader does not know | unknown | unknown | unknown, and every later state |
//! | a roadmap's target | every planned step, in order | — | — |
//! | nothing of that id | broken | broken | — |
//! | a variant and a step, or steps of two roadmaps, of one id | broken | broken | — |
//! | a variant or a roadmap of another building | broken | broken | — |
//! | the variant itself, through its bases | — | broken | — |
//! | a variant or a roadmap of another major schema version | unknown | unknown | — |
//!
//! A building document of another major version gives no state, the building as it stands included (unknown). A
//! building, variant or roadmap whose `id` is not the id of its file, and a variant or roadmap whose members the
//! derivation reads are not of their schema's type (`changes`, `base`, `affects`, `steps`, `measures`), give no state
//! (broken: the document is not valid).
//!
//! Within one variant, and over one roadmap's steps up to the one asked for, anything this reader cannot tell makes the
//! state unknown, whatever else fails in it: a change of an op it does not know, an `app` change without its app or
//! its change, a step of a status it does not know, and a value or member the state's building holds at a place a
//! change wrote that the reader's edition of the building's schema does not name ([`Knowledge`]). Else the first change
//! that does not apply makes the state broken ([`Why`]): a `set` or `remove` whose target is not in the state, an
//! `add` into an item that is not, an id two items hold, an id the change brings that the state already holds or that
//! it brings twice, a `set` of an `id` (by name or by pointer), a pointer to a place the item does not have, a `set`
//! whose `was` is not the value the field has, a `remove` of the building. A state is broken, too, where a variant's `affects` names an item in neither its base
//! state nor its own, where it leaves a reference ([`REFERENCES`]) without its item that the building as it stands
//! does not leave, where an id is held by two items that the building as it stands does not hold twice, and where its
//! building breaks the building document's own rules as the reader checks them ([`Reader`]). Nothing is removed along
//! with an item that names a removed one; a removed item takes what it holds.
//!
//! The same is judged after each variant of a base chain and after each planned step, so that a step that breaks
//! breaks every later state, as a broken base breaks the variant over it. No result depends on the order of the
//! documents given or on the order of ids: only on the order the documents state. Where several reasons apply, the one
//! named is that of the earliest change, then of the smallest id.
//!
//! The documents are JSON values as parsed; the caller hands in I-JSON (HASHES.md, "What a document must be"): a
//! member named twice cannot be seen here.

mod phases;

pub use phases::{Counted, LeftOut, When, counted};

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

/// Which state of a building.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum State {
    /// The building as it stands: the building document.
    Current,
    /// The state after a roadmap's step, by the step's id.
    Step(String),
    /// A roadmap's target, by the roadmap's id: the state after its last planned step, the building as it stands where
    /// none is planned.
    Target(String),
    /// A variant's state, by the variant's id.
    Variant(String),
}

impl State {
    /// The state as a result's figures name it (result.json `figures[].state`): `current`, `target`, a step's or a
    /// variant's id.
    pub fn name(&self) -> &str {
        match self {
            State::Current => "current",
            State::Target(_) => "target",
            State::Step(id) | State::Variant(id) => id,
        }
    }
}

/// Where in the documents: a variant's or a roadmap's document, and in it a step, a measure and a change.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place {
    /// The document's path under `Daten/`: `variants/<id>.json`, `roadmaps/<id>.json`, `buildings/<id>.json`.
    pub document: String,
    /// The step, in a roadmap.
    pub step: Option<String>,
    /// The measure of the step, in a roadmap, where it has an id.
    pub measure: Option<String>,
    /// The change's index in its list (the variant's `changes`, the measure's `changes`); none for the document or the
    /// step as a whole.
    pub change: Option<usize>,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.document)?;
        if let Some(step) = &self.step {
            write!(f, ", step {step}")?;
        }
        if let Some(measure) = &self.measure {
            write!(f, ", measure {measure}")?;
        }
        if let Some(change) = self.change {
            write!(f, ", change {change}")?;
        }
        Ok(())
    }
}

/// A variant or a roadmap's step whose changes a state applied.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Applied {
    /// Its document's path under `Daten/`.
    pub document: String,
    /// The step, where it is a roadmap's.
    pub step: Option<String>,
}

/// An `app` change of a state, not applied.
#[derive(Clone, Debug, PartialEq)]
pub struct AppChange {
    /// The app, by its folder under `Daten/`: "andere-app".
    pub app: String,
    /// Where it stands: the variant or the step it came from.
    pub at: Place,
    /// The change as the app's own document model describes it (the change's `change`).
    pub change: Value,
}

/// A state, derived.
#[derive(Clone, Debug, PartialEq)]
pub struct Derived {
    /// The state asked for.
    pub state: State,
    /// The building document of the state.
    pub building: Value,
    /// The variants and steps whose changes it applied, in the order applied: a roadmap's planned steps, then the
    /// variants from the deepest base up. Empty for the building as it stands and over an adopted variant or a done step.
    pub chain: Vec<Applied>,
    /// The documents the derivation read and whose content decided the state, by their paths under `Daten/`, each once,
    /// in the order read: the building, every variant met through `base` (an adopted one too, not what lies under it),
    /// the roadmap of every step met. A result calculated on the state names exactly these among its `inputs`.
    pub read: Vec<String>,
    /// The state's `app` changes, not applied, in the order they come.
    pub app: Vec<AppChange>,
}

impl Derived {
    /// The apps whose changes the state holds, each once, in the order its first change comes. A reader that applies
    /// not all of them cannot tell the state (README, "Changes over time"), unless it takes the figures depending on
    /// those changes from a result of a program that applied them.
    pub fn apps(&self) -> Vec<&str> {
        let mut apps: Vec<&str> = Vec::new();
        for change in &self.app {
            if !apps.contains(&change.app.as_str()) {
                apps.push(&change.app);
            }
        }
        apps
    }
}

/// Why a state has no building.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Its changes do not apply to its base state, its base has no state, or a document it rests on is not valid: no
    /// figures are derived for it, and a reader says why (README, "Variants", rule 2).
    Broken {
        /// The change or the document that breaks it; none where the state asked for has none.
        at: Option<Box<Place>>,
        /// Why.
        why: Why,
    },
    /// This reader cannot tell it: what it holds is of a kind, status, version or value the reader does not know.
    Unknown {
        /// The change or the document it cannot tell.
        at: Option<Box<Place>>,
        /// Why.
        why: Why,
    },
    /// A variant adopted or dropped, a step done or declined: kept as the record, with no state of its own.
    Closed {
        /// The variant or step.
        state: String,
        /// What it is.
        status: Closed,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Broken { at: Some(at), why } => write!(f, "broken at {at}: {why}"),
            Error::Broken { at: None, why } => write!(f, "broken: {why}"),
            Error::Unknown { at: Some(at), why } => write!(f, "unknown at {at}: {why}"),
            Error::Unknown { at: None, why } => write!(f, "unknown: {why}"),
            Error::Closed { state, status } => write!(f, "{state} is {status:?}"),
        }
    }
}

/// A variant or a step that has no state of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// A variant chosen: its changes are in the building document.
    Adopted,
    /// A variant not chosen.
    Dropped,
    /// A step carried out: its changes are in the building document.
    Done,
    /// A step the owner declined.
    Declined,
}

/// What breaks a state, or keeps a reader from telling it.
#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    /// The building document (`buildings/<id>.json`) is not among the documents.
    NoBuilding,
    /// A document's `id` is not the id of its file.
    NotItsName {
        /// The document's path.
        path: String,
    },
    /// No variant, step or roadmap of this id (as the state asked for).
    NoSuchState(String),
    /// No variant or step of this id (as a base).
    BaseMissing(String),
    /// A variant and a step, or steps of two roadmaps, have this id.
    Ambiguous(String),
    /// This variant or the roadmap of this step is of another building.
    OtherBuilding(String),
    /// The base of this variant leads back to it.
    Cycle(String),
    /// The base is a dropped variant.
    BaseDropped(String),
    /// The base is a declined step.
    BaseDeclined(String),
    /// This variant or step has a status the reader does not know, as the document holds it.
    Status {
        /// The variant or step.
        of: String,
        /// Its status.
        status: Value,
    },
    /// The document is of a major schema version the reader does not read: its `schema`.
    Schema(String),
    /// A change of an op the reader does not know, as the change holds it.
    Op(Value),
    /// An `app` change that names no app or carries no change.
    App,
    /// A member the derivation reads is missing or not of its schema's type: the member's name, of the document or of
    /// the change `at` names.
    Malformed(&'static str),
    /// The item a `set` or `remove` names is not in the state.
    TargetMissing(String),
    /// The item an `add` adds into is not in the state.
    IntoMissing(String),
    /// Two items of the state hold this id.
    TwoItems(String),
    /// The state already holds this id, which the change brings.
    AlreadyHeld(String),
    /// The member an `add` adds to holds no list.
    NotAList {
        /// The item.
        into: String,
        /// The member.
        list: String,
    },
    /// A `set` names, by a JSON pointer, a place the item does not have, or a member without a name.
    NoPlace {
        /// The item.
        target: String,
        /// The field.
        field: String,
    },
    /// A `set` says what the field `was`, and the state holds another value there.
    Changed {
        /// The item.
        target: String,
        /// The field.
        field: String,
    },
    /// A `set` of an item's `id`, by name or by pointer.
    SetsId(String),
    /// A `remove` of the building itself.
    RemovesBuilding,
    /// The variant's `affects` names an item in neither its base state nor its own.
    AffectsMissing(String),
    /// An item names, by `field`, an item that is not in the state: `item` is the nearest item holding the reference.
    Dangling {
        /// The nearest item holding the reference.
        item: Option<String>,
        /// The field: "of", "construction".
        field: String,
        /// The id it names.
        target: String,
    },
    /// The state's building holds what the reader's edition of the schema does not name ([`Knowledge`]).
    Unread(String),
    /// The state's building breaks the building document's own rules, as the reader checks them ([`Reader`]).
    Breach(String),
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Why::NoBuilding => write!(f, "its building is not here"),
            Why::NotItsName { path } => write!(f, "{path} holds a document of another id"),
            Why::NoSuchState(id) => write!(f, "{id} is no variant, step or roadmap here"),
            Why::BaseMissing(id) => write!(f, "its base {id} is no roadmap step or variant here"),
            Why::Ambiguous(id) => write!(f, "{id} names more than one variant or step"),
            Why::OtherBuilding(id) => write!(f, "{id} is of another building"),
            Why::Cycle(id) => write!(f, "the base of {id} leads back to it"),
            Why::BaseDropped(id) => write!(f, "its base {id} is dropped"),
            Why::BaseDeclined(id) => write!(f, "its base {id} is a declined step"),
            Why::Status { of, status } => write!(f, "{of} has the status {status}"),
            Why::Schema(schema) => write!(f, "a document of schema {schema}"),
            Why::Op(op) => write!(f, "a change of the op {op}"),
            Why::App => write!(f, "a change of the app not named"),
            Why::Malformed(member) => write!(f, "its `{member}` is not as its schema says"),
            Why::TargetMissing(id) => write!(f, "it names {id}, which is not in its base state"),
            Why::IntoMissing(id) => write!(f, "it adds into {id}, which is not in its base state"),
            Why::TwoItems(id) => write!(f, "two items hold the id {id}"),
            Why::AlreadyHeld(id) => write!(f, "it adds {id}, which its base state already holds"),
            Why::NotAList { into, list } => write!(f, "`{list}` of {into} is no list"),
            Why::NoPlace { target, field } => write!(f, "{target} has no place {field}"),
            Why::Changed { target, field } => {
                write!(f, "`{field}` of {target} is no longer what the change says it was")
            }
            Why::SetsId(id) => write!(f, "it sets an id within {id}"),
            Why::RemovesBuilding => write!(f, "it removes the building"),
            Why::AffectsMissing(id) => write!(f, "it affects {id}, which is not in its base state"),
            Why::Dangling { item: Some(item), field, target } => {
                write!(f, "{item} names {target} in `{field}`, which is not in its state")
            }
            Why::Dangling { item: None, field, target } => {
                write!(f, "the building names {target} in `{field}`, which is not in its state")
            }
            Why::Unread(what) => write!(f, "{what}"),
            Why::Breach(what) => write!(f, "{what}"),
        }
    }
}

/// The fields by which an item of the building names another (building.json): a reference a state leaves without its
/// item breaks the state, where the building as it stands does not leave it so. Matched by name in every object of the
/// building, a string or a list of strings.
pub const REFERENCES: [&str; 15] = [
    "of",
    "host",
    "construction",
    "frontConstruction",
    "cheekConstruction",
    "roofConstruction",
    "floor",
    "within",
    "on",
    "location",
    "between",
    "serves",
    "feeds",
    "elements",
    "items",
];

/// How a reader reads a state's building: what of the building's schema it knows ([`Knowledge`]; none: it knows every
/// member and value), and the building document's own rules it checks (each breach one line; none: it checks none). A
/// finding the building as it stands has already counts against no state.
pub struct Reader<'a> {
    knows: Option<&'a Knowledge>,
    rules: Rules<'a>,
}

/// The building document's rules a reader checks: each breach of a building, one line.
type Rules<'a> = Box<dyn Fn(&Value) -> Vec<String> + 'a>;

impl<'a> Reader<'a> {
    /// A reader of the edition `knows`, checking `rules` on a state's building.
    pub fn new(knows: Option<&'a Knowledge>, rules: impl Fn(&Value) -> Vec<String> + 'a) -> Reader<'a> {
        Reader { knows, rules: Box::new(rules) }
    }

    /// A reader that knows every member and value and checks no rule of the building document.
    pub fn plain() -> Reader<'static> {
        Reader { knows: None, rules: Box::new(|_| Vec::new()) }
    }
}

/// What a reader knows of the building document: an edition of its schema (`building.json` and the `common.json` it
/// refers to). A member that no applicable `properties` names, and a value of a closed set that the set does not list
/// where the schema keeps a newer value (common.json `newerValue`), are unknown to it.
pub struct Knowledge {
    building: Value,
    common: Value,
}

/// Which schema document a node lies in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Doc {
    Building,
    Common,
}

impl Knowledge {
    /// The edition whose `building.json` and `common.json` are these.
    pub fn new(building: Value, common: Value) -> Knowledge {
        Knowledge { building, common }
    }

    fn root(&self, doc: Doc) -> &Value {
        match doc {
            Doc::Building => &self.building,
            Doc::Common => &self.common,
        }
    }

    /// `node` with every schema it applies through `$ref`, `anyOf`, `oneOf`, `allOf` and `then`, each with its document.
    fn branches<'k>(&'k self, doc: Doc, node: &'k Value, out: &mut Vec<(Doc, &'k Value)>, depth: usize) {
        if depth > 32 || !node.is_object() || out.iter().any(|(_, n)| std::ptr::eq(*n, node)) {
            return;
        }
        out.push((doc, node));
        if let Some(target) = node["$ref"].as_str() {
            let (file, pointer) = target.split_once('#').unwrap_or((target, ""));
            let doc = match file {
                "" => doc,
                "common.json" => Doc::Common,
                "building.json" => Doc::Building,
                _ => return,
            };
            if let Some(next) = self.root(doc).pointer(pointer) {
                self.branches(doc, next, out, depth + 1);
            }
        }
        for key in ["anyOf", "oneOf", "allOf"] {
            for branch in node[key].as_array().into_iter().flatten() {
                self.branches(doc, branch, out, depth + 1);
            }
        }
        if node.get("then").is_some() {
            self.branches(doc, &node["then"], out, depth + 1);
        }
    }

    /// What `building` holds that this edition does not name, one line each, naming the nearest item and the place in
    /// it.
    pub fn unknown(&self, building: &Value) -> BTreeSet<String> {
        let mut branches = Vec::new();
        self.branches(Doc::Building, &self.building, &mut branches, 0);
        let mut found = BTreeSet::new();
        self.walk(building, &branches, None, "", &mut found);
        found
    }

    fn walk(
        &self,
        value: &Value,
        schemas: &[(Doc, &Value)],
        item: Option<&str>,
        path: &str,
        found: &mut BTreeSet<String>,
    ) {
        let at = |path: &str| {
            format!("{} at `{}`", item.unwrap_or("the building"), if path.is_empty() { "/" } else { path })
        };
        match value {
            Value::Object(map) => {
                let (item, path) = match map.get("id").and_then(Value::as_str) {
                    Some(id) if !path.is_empty() => (Some(id), String::new()),
                    _ => (item, path.to_string()),
                };
                let named: Vec<&Map<String, Value>> =
                    schemas.iter().filter_map(|(_, s)| s["properties"].as_object()).collect();
                let more: Vec<(Doc, &Value)> = schemas
                    .iter()
                    .filter(|(_, s)| s["additionalProperties"].is_object())
                    .map(|(doc, s)| (*doc, &s["additionalProperties"]))
                    .collect();
                for (key, member) in map {
                    let mut child = Vec::new();
                    for (doc, schema) in schemas {
                        if let Some(sub) = schema["properties"].get(key) {
                            self.branches(*doc, sub, &mut child, 0);
                        }
                    }
                    if child.is_empty() {
                        for (doc, sub) in &more {
                            self.branches(*doc, sub, &mut child, 0);
                        }
                    }
                    let place = format!("{path}/{key}");
                    if child.is_empty() && !named.is_empty() && more.is_empty() {
                        let at = format!(
                            "{} at `{}`",
                            item.unwrap_or("the building"),
                            if path.is_empty() { "/" } else { &path }
                        );
                        found.insert(format!("{at} holds the member \"{key}\", which this reader does not know"));
                    } else if !child.is_empty() {
                        self.walk(member, &child, item, &place, found);
                    }
                }
            }
            Value::Array(list) => {
                for (i, member) in list.iter().enumerate() {
                    let mut child = Vec::new();
                    for (doc, schema) in schemas {
                        let sub = schema["prefixItems"].get(i).or_else(|| schema.get("items"));
                        if let Some(sub) = sub {
                            self.branches(*doc, sub, &mut child, 0);
                        }
                    }
                    if !child.is_empty() {
                        self.walk(member, &child, item, &format!("{path}/{i}"), found);
                    }
                }
            }
            Value::String(text) => {
                let newer = &self.common["$defs"]["newerValue"];
                let keeps_newer = schemas.iter().any(|(_, s)| std::ptr::eq(*s, newer));
                let listed = |s: &Value| s["enum"].as_array().is_some() || s.get("const").is_some();
                if keeps_newer && schemas.iter().any(|(_, s)| listed(s)) {
                    let known = schemas.iter().any(|(_, s)| {
                        s["enum"].as_array().is_some_and(|e| e.contains(value)) || s.get("const") == Some(value)
                    });
                    if !known {
                        found.insert(format!("{} is \"{text}\", a value this reader does not know", at(path)));
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether a line of [`Knowledge::unknown`] tells of a private member, `<vendor>:<name>` (README, "Private names"): its
/// vendor has three characters or more, since a prefix of two is a country's, and is not `bzf`, which is the format's.
/// Such a member is for its vendor to read, so it makes no state unknown.
pub fn private_member(line: &str) -> bool {
    let name = line.split_once(" holds the member \"").and_then(|(_, rest)| rest.split_once('"'));
    name.is_some_and(|(name, _)| private(name))
}

/// Whether `name` is a private one: `<vendor>:<name>`.
pub fn private(name: &str) -> bool {
    name.split_once(':').is_some_and(|(vendor, _)| vendor.chars().count() > 2 && vendor != "bzf")
}

/// The role an id has in a derivation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The state asked for.
    Asked,
    /// A variant's `base`.
    Base,
    /// A step of the roadmap up to the one asked for, or the steps of a roadmap's target.
    Earlier,
}

/// What a state's id names, as the documents hold it now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The building as it stands.
    Current,
    /// An open variant.
    Open,
    /// An adopted variant.
    Adopted,
    /// A dropped variant.
    Dropped,
    /// A variant of a status the reader does not know.
    VariantStatus,
    /// A planned step.
    Planned,
    /// A done step.
    Done,
    /// A declined step.
    Declined,
    /// A step of a status the reader does not know.
    StepStatus,
    /// A roadmap's target.
    Target,
    /// Nothing of that id.
    Missing,
    /// Two things of that id.
    Ambiguous,
    /// A variant or a roadmap of another building.
    OtherBuilding,
    /// The variant itself, through its bases.
    Cycle,
    /// A variant or roadmap of another major schema version.
    Schema,
}

/// What is done with a state's id.
#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    /// Its changes are applied (a variant's after its base's, a step's after the earlier steps').
    Apply,
    /// Nothing is applied: the building as it stands, or a step that is not applied.
    Nothing,
    /// It has no state of its own.
    Closed(Closed),
    /// The state is broken.
    Broken(Why),
    /// The state cannot be told.
    Unknown(Why),
}

/// The state table (crate documentation): what is done with `id`, which names a `kind`, in the `role` it has. `status`
/// is the status a variant or step holds where it is one the reader does not know, `schema` the document's where it is
/// of another major version.
pub fn rule(kind: Kind, role: Role, id: &str, status: &Value, schema: &str) -> Rule {
    use Kind as K;
    use Role as R;
    let unknown_status = || Rule::Unknown(Why::Status { of: id.to_string(), status: status.clone() });
    match (kind, role) {
        (K::Current, R::Asked) => Rule::Nothing,
        (K::Open, R::Asked) => Rule::Apply,
        (K::Adopted, R::Asked) => Rule::Closed(Closed::Adopted),
        (K::Dropped, R::Asked) => Rule::Closed(Closed::Dropped),
        (K::VariantStatus, R::Asked) => unknown_status(),
        (K::Planned, R::Asked) => Rule::Apply,
        (K::Done, R::Asked) => Rule::Closed(Closed::Done),
        (K::Declined, R::Asked) => Rule::Closed(Closed::Declined),
        (K::StepStatus, R::Asked) => unknown_status(),
        (K::Target, R::Asked) => Rule::Apply,
        (K::Missing, R::Asked) => Rule::Broken(Why::NoSuchState(id.to_string())),
        (K::Ambiguous, R::Asked) => Rule::Broken(Why::Ambiguous(id.to_string())),
        (K::OtherBuilding, R::Asked) => Rule::Broken(Why::OtherBuilding(id.to_string())),
        (K::Schema, R::Asked) => Rule::Unknown(Why::Schema(schema.to_string())),
        (K::Open, R::Base) => Rule::Apply,
        (K::Adopted, R::Base) => Rule::Nothing,
        (K::Dropped, R::Base) => Rule::Broken(Why::BaseDropped(id.to_string())),
        (K::VariantStatus, R::Base) => unknown_status(),
        (K::Planned, R::Base) => Rule::Apply,
        (K::Done, R::Base) => Rule::Nothing,
        (K::Declined, R::Base) => Rule::Broken(Why::BaseDeclined(id.to_string())),
        (K::StepStatus, R::Base) => unknown_status(),
        (K::Missing, R::Base) => Rule::Broken(Why::BaseMissing(id.to_string())),
        (K::Ambiguous, R::Base) => Rule::Broken(Why::Ambiguous(id.to_string())),
        (K::OtherBuilding, R::Base) => Rule::Broken(Why::OtherBuilding(id.to_string())),
        (K::Cycle, R::Base) => Rule::Broken(Why::Cycle(id.to_string())),
        (K::Schema, R::Base) => Rule::Unknown(Why::Schema(schema.to_string())),
        (K::Planned, R::Earlier) => Rule::Apply,
        (K::Done, R::Earlier) => Rule::Nothing,
        (K::Declined, R::Earlier) => Rule::Nothing,
        (K::StepStatus, R::Earlier) => unknown_status(),
        // What no derivation meets: the building as it stands as a base or a step, a variant or a target among a
        // roadmap's steps, a target as a base, a cycle in what was asked, a step among its own roadmap's that is not
        // there, doubled, of another building or of another version. Named as nothing of that id.
        (K::Current | K::Target, R::Base | R::Earlier)
        | (K::Open | K::Adopted | K::Dropped | K::VariantStatus | K::Cycle, R::Earlier)
        | (K::Missing | K::Ambiguous | K::OtherBuilding | K::Schema, R::Earlier)
        | (K::Cycle, R::Asked) => Rule::Broken(Why::NoSuchState(id.to_string())),
    }
}

/// The state `state` of the building `building` (its id). `documents` are the project's documents by their path under
/// `Daten/` (`buildings/<id>.json`, `variants/<id>.json`, `roadmaps/<id>.json`, with `/`), as they lie; `reader` says
/// what the caller knows of the building document and which of its rules it checks. Nothing is written; a state that
/// does not derive gives no building at all, never a part of one.
pub fn derive(
    building: &str,
    documents: &BTreeMap<String, Value>,
    state: &State,
    reader: &Reader,
) -> Result<Derived, Error> {
    let path = format!("buildings/{building}.json");
    let doc = documents.get(&path).ok_or(Error::Broken { at: None, why: Why::NoBuilding })?;
    let at = Some(Box::new(Place { document: path.clone(), step: None, measure: None, change: None }));
    if doc["id"].as_str() != Some(building) {
        return Err(Error::Broken { at, why: Why::NotItsName { path } });
    }
    if !readable(doc) {
        let schema = doc["schema"].as_str().unwrap_or_default().to_string();
        return Err(Error::Unknown { at, why: Why::Schema(schema) });
    }
    let mut run = Run {
        building,
        documents,
        reader,
        doc: doc.clone(),
        base: Baseline {
            dangling: dangling(doc).into_iter().collect(),
            twice: twice(doc),
            unread: reader.knows.map(|k| k.unknown(doc)).unwrap_or_default(),
            breaches: (reader.rules)(doc).into_iter().collect(),
        },
        app: Vec::new(),
        touched: HashMap::new(),
        order: 0,
        read: vec![path],
        chain: Vec::new(),
    };
    match state {
        State::Current => match rule(Kind::Current, Role::Asked, building, &Value::Null, "") {
            Rule::Nothing => {}
            Rule::Apply => unreachable!("the building as it stands has no changes"),
            Rule::Closed(status) => return Err(Error::Closed { state: building.to_string(), status }),
            Rule::Broken(why) => return Err(Error::Broken { at: None, why }),
            Rule::Unknown(why) => return Err(Error::Unknown { at: None, why }),
        },
        State::Variant(id) | State::Step(id) => {
            let asked = if matches!(state, State::Variant(_)) { Asked::Variant } else { Asked::Step };
            run.state(id, Role::Asked, asked, &mut Vec::new())?;
        }
        State::Target(roadmap) => run.target(roadmap)?,
    }
    let mut read = Vec::new();
    for path in run.read {
        if !read.contains(&path) {
            read.push(path);
        }
    }
    Ok(Derived { state: state.clone(), building: run.doc, chain: run.chain, read, app: run.app })
}

/// What the caller asked for, where it names an id: a variant's state or a step's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Variant,
    Step,
    Either,
}

/// What an id names among the documents.
enum Found<'a> {
    Variant(String, &'a Value),
    Step(String, &'a Value, usize),
    Nothing,
    Several,
}

/// The variant or step `id` names: a variant `variants/<id>.json`, a step of a roadmap. Several where it names more than
/// one, whatever their paths' order.
fn find<'a>(documents: &'a BTreeMap<String, Value>, id: &str) -> Found<'a> {
    let variant = documents.get_key_value(&format!("variants/{id}.json"));
    let roadmaps = documents.iter().filter(|(path, _)| path.starts_with("roadmaps/"));
    let steps: Vec<(&String, &Value, usize)> = roadmaps
        .flat_map(|(path, doc)| {
            let steps = doc["steps"].as_array().into_iter().flatten().enumerate();
            steps.filter(|(_, step)| step["id"].as_str() == Some(id)).map(move |(i, _)| (path, doc, i))
        })
        .collect();
    match (variant, &steps[..]) {
        (Some((path, doc)), []) => Found::Variant(path.clone(), doc),
        (None, [(path, doc, i)]) => Found::Step((*path).clone(), doc, *i),
        (None, []) => Found::Nothing,
        _ => Found::Several,
    }
}

/// Whether `doc` is of major schema version 1, the one this library reads; a document without one is read as such.
fn readable(doc: &Value) -> bool {
    doc["schema"].as_str().is_none_or(|schema| schema.split('.').next() == Some("1"))
}

/// The id a document's path names: `variants/<id>.json` → `<id>`.
fn id_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path).trim_end_matches(".json")
}

/// A variant's status, `status` left out being open.
fn variant_kind(variant: &Value) -> Kind {
    match variant.get("status") {
        None => Kind::Open,
        Some(status) => match status.as_str() {
            Some("open") => Kind::Open,
            Some("adopted") => Kind::Adopted,
            Some("dropped") => Kind::Dropped,
            _ => Kind::VariantStatus,
        },
    }
}

/// A step's status, `status` left out being planned.
fn step_kind(step: &Value) -> Kind {
    match step.get("status") {
        None => Kind::Planned,
        Some(status) => match status.as_str() {
            Some("planned") => Kind::Planned,
            Some("done") => Kind::Done,
            Some("declined") => Kind::Declined,
            _ => Kind::StepStatus,
        },
    }
}

/// A reference of the building: the nearest item holding it, the field, the id it names.
type Reference = (Option<String>, String, String);

/// What the building as it stands already holds that would break or leave unknown a state: none of it counts.
struct Baseline {
    dangling: BTreeSet<Reference>,
    twice: BTreeSet<String>,
    unread: BTreeSet<String>,
    breaches: BTreeSet<String>,
}

/// A state being derived: the building document as the changes so far leave it.
struct Run<'a> {
    building: &'a str,
    documents: &'a BTreeMap<String, Value>,
    reader: &'a Reader<'a>,
    /// The state so far.
    doc: Value,
    base: Baseline,
    /// The `app` changes met, in order.
    app: Vec<AppChange>,
    /// Per id, the change that last added, set or removed it, with its place in the order of all changes applied.
    touched: HashMap<String, (usize, Place)>,
    /// How many changes were applied so far.
    order: usize,
    /// The documents read, in order.
    read: Vec<String>,
    /// The variants and steps applied, in order.
    chain: Vec<Applied>,
}

/// One change of a level, with where it stands.
type Change = (Place, Value);

impl Run<'_> {
    /// Applies the state `id` names in `role` onto the state so far; `chain` holds the variants whose bases lead here.
    fn state(&mut self, id: &str, role: Role, asked: Asked, chain: &mut Vec<String>) -> Result<(), Error> {
        let found = find(self.documents, id);
        let whole =
            |path: &str| Some(Box::new(Place { document: path.to_string(), step: None, measure: None, change: None }));
        let (kind, status, schema) = match &found {
            _ if chain.iter().any(|c| c == id) => (Kind::Cycle, Value::Null, ""),
            Found::Nothing => (Kind::Missing, Value::Null, ""),
            Found::Several => (Kind::Ambiguous, Value::Null, ""),
            Found::Variant(_, _) if asked == Asked::Step => (Kind::Missing, Value::Null, ""),
            Found::Step(..) if asked == Asked::Variant => (Kind::Missing, Value::Null, ""),
            Found::Variant(path, doc) => {
                self.read.push(path.clone());
                if doc["id"].as_str() != Some(id_of(path)) {
                    return Err(Error::Broken { at: whole(path), why: Why::NotItsName { path: path.clone() } });
                }
                let schema = doc["schema"].as_str().unwrap_or_default();
                let kind = if !readable(doc) {
                    Kind::Schema
                } else if doc["building"].as_str() != Some(self.building) {
                    Kind::OtherBuilding
                } else {
                    variant_kind(doc)
                };
                (kind, doc.get("status").cloned().unwrap_or(Value::Null), schema)
            }
            Found::Step(path, roadmap, i) => {
                self.read.push(path.clone());
                if roadmap["id"].as_str() != Some(id_of(path)) {
                    return Err(Error::Broken { at: whole(path), why: Why::NotItsName { path: path.clone() } });
                }
                let schema = roadmap["schema"].as_str().unwrap_or_default();
                let step = &roadmap["steps"][*i];
                let kind = if !readable(roadmap) {
                    Kind::Schema
                } else if roadmap["building"].as_str() != Some(self.building) {
                    Kind::OtherBuilding
                } else {
                    step_kind(step)
                };
                (kind, step.get("status").cloned().unwrap_or(Value::Null), schema)
            }
        };
        match rule(kind, role, id, &status, schema) {
            Rule::Nothing => Ok(()),
            Rule::Closed(status) => Err(Error::Closed { state: id.to_string(), status }),
            Rule::Broken(why) => Err(Error::Broken { at: None, why }),
            Rule::Unknown(why) => Err(Error::Unknown { at: None, why }),
            Rule::Apply => match found {
                Found::Variant(path, variant) => {
                    let malformed = |member| Error::Broken { at: whole(&path), why: Why::Malformed(member) };
                    let changes =
                        variant.get("changes").and_then(Value::as_array).ok_or_else(|| malformed("changes"))?;
                    let base = match variant.get("base") {
                        None => None,
                        Some(Value::String(base)) if !base.is_empty() => Some(base.clone()),
                        Some(_) => return Err(malformed("base")),
                    };
                    let affects: Vec<&str> = match variant.get("affects") {
                        None => Vec::new(),
                        Some(Value::Array(list)) if list.iter().all(Value::is_string) => {
                            list.iter().filter_map(Value::as_str).collect()
                        }
                        Some(_) => return Err(malformed("affects")),
                    };
                    if let Some(base) = base {
                        chain.push(id.to_string());
                        self.state(&base, Role::Base, Asked::Either, chain)?;
                        chain.pop();
                    }
                    let place = |change| Place { document: path.clone(), step: None, measure: None, change };
                    let changes: Vec<Change> =
                        changes.iter().enumerate().map(|(i, change)| (place(Some(i)), change.clone())).collect();
                    self.level(&place(None), &changes, &affects)?;
                    self.chain.push(Applied { document: path, step: None });
                    Ok(())
                }
                Found::Step(path, roadmap, i) => self.steps(&path, roadmap, i),
                Found::Nothing | Found::Several => unreachable!("only a variant or a step is applied"),
            },
        }
    }

    /// Applies a roadmap's target: every planned step, in order.
    fn target(&mut self, roadmap: &str) -> Result<(), Error> {
        let path = format!("roadmaps/{roadmap}.json");
        let Some(doc) = self.documents.get(&path) else {
            return Err(Error::Broken { at: None, why: Why::NoSuchState(roadmap.to_string()) });
        };
        self.read.push(path.clone());
        let whole = Some(Box::new(Place { document: path.clone(), step: None, measure: None, change: None }));
        if doc["id"].as_str() != Some(roadmap) {
            return Err(Error::Broken { at: whole, why: Why::NotItsName { path } });
        }
        let kind = if !readable(doc) {
            Kind::Schema
        } else if doc["building"].as_str() != Some(self.building) {
            Kind::OtherBuilding
        } else {
            Kind::Target
        };
        let schema = doc["schema"].as_str().unwrap_or_default();
        match rule(kind, Role::Asked, roadmap, &Value::Null, schema) {
            Rule::Apply => {}
            Rule::Nothing => return Ok(()),
            Rule::Closed(status) => return Err(Error::Closed { state: roadmap.to_string(), status }),
            Rule::Broken(why) => return Err(Error::Broken { at: None, why }),
            Rule::Unknown(why) => return Err(Error::Unknown { at: None, why }),
        }
        match doc["steps"].as_array().map(Vec::len) {
            None => Err(Error::Broken { at: whole, why: Why::Malformed("steps") }),
            Some(0) => Ok(()),
            Some(n) => self.steps(&path, doc, n - 1),
        }
    }

    /// Applies the planned steps of `roadmap` up to its step `last`, in the roadmap's order.
    fn steps(&mut self, path: &str, roadmap: &Value, last: usize) -> Result<(), Error> {
        let whole = |step: Option<&Value>, member| Error::Broken {
            at: Some(Box::new(Place {
                document: path.to_string(),
                step: step.and_then(|s| s["id"].as_str()).map(str::to_string),
                measure: None,
                change: None,
            })),
            why: Why::Malformed(member),
        };
        let steps = roadmap["steps"].as_array().ok_or_else(|| whole(None, "steps"))?;
        let place = |step: &Value, measure: Option<&Value>, change: Option<usize>| Place {
            document: path.to_string(),
            step: step["id"].as_str().map(str::to_string),
            measure: measure.and_then(|m| m["id"].as_str()).map(str::to_string),
            change,
        };
        // What cannot be told comes first: from a step of an unknown status, or a change the reader cannot tell, every
        // state is unknown.
        let mut planned: Vec<(&Value, Vec<Change>)> = Vec::new();
        for step in &steps[..=last.min(steps.len().saturating_sub(1))] {
            let id = step["id"].as_str().unwrap_or_default();
            let status = step.get("status").cloned().unwrap_or(Value::Null);
            match rule(step_kind(step), Role::Earlier, id, &status, "") {
                Rule::Apply => {}
                Rule::Nothing => continue,
                Rule::Unknown(why) => return Err(Error::Unknown { at: Some(Box::new(place(step, None, None))), why }),
                Rule::Closed(status) => return Err(Error::Closed { state: id.to_string(), status }),
                Rule::Broken(why) => return Err(Error::Broken { at: Some(Box::new(place(step, None, None))), why }),
            }
            let measures =
                step.get("measures").and_then(Value::as_array).ok_or_else(|| whole(Some(step), "measures"))?;
            let mut changes = Vec::new();
            for measure in measures {
                match measure.get("changes") {
                    None => {}
                    Some(Value::Array(list)) => {
                        changes.extend(
                            list.iter().enumerate().map(|(i, c)| (place(step, Some(measure), Some(i)), c.clone())),
                        );
                    }
                    Some(_) => return Err(whole(Some(step), "changes")),
                }
            }
            if let Some((at, why)) = changes.iter().find_map(|(at, c)| untold(c).map(|why| (at.clone(), why))) {
                return Err(Error::Unknown { at: Some(Box::new(at)), why });
            }
            planned.push((step, changes));
        }
        for (step, changes) in planned {
            self.level(&place(step, None, None), &changes, &[])?;
            self.chain.push(Applied { document: path.to_string(), step: step["id"].as_str().map(str::to_string) });
        }
        Ok(())
    }

    /// Applies the changes of one variant or step (`whole` its place) onto the state so far and judges the state they
    /// reach: unknown where any of them cannot be told or leaves what the reader does not know, else broken at the first
    /// that does not apply, else at what the state breaks.
    fn level(&mut self, whole: &Place, changes: &[Change], affects: &[&str]) -> Result<(), Error> {
        if let Some((at, why)) = changes.iter().find_map(|(at, c)| untold(c).map(|why| (at, why))) {
            return Err(Error::Unknown { at: Some(Box::new(at.clone())), why });
        }
        let start = self.doc.clone();
        let mut failed = None;
        for (at, change) in changes {
            self.order += 1;
            if let Err(why) = self.apply(at, change) {
                failed = failed.or(Some((at.clone(), why)));
            }
        }
        if let Some(knows) = self.reader.knows {
            let new = |doc: &Value| -> Vec<String> {
                knows.unknown(doc).into_iter().filter(|f| !self.base.unread.contains(f) && !private_member(f)).collect()
            };
            if !new(&self.doc).is_empty() {
                let (at, what) = self.first(&start, changes, whole, &new);
                return Err(Error::Unknown { at: Some(Box::new(at)), why: Why::Unread(what) });
            }
        }
        let broken = |at: &Place, why| Error::Broken { at: Some(Box::new(at.clone())), why };
        if let Some((at, why)) = failed {
            return Err(broken(&at, why));
        }
        let (before, after) = (ids(&start), ids(&self.doc));
        if let Some(gone) = affects.iter().find(|id| !before.contains(**id) && !after.contains(**id)) {
            return Err(broken(whole, Why::AffectsMissing(gone.to_string())));
        }
        let last = (usize::MAX, whole.clone());
        let by = |id: &str| self.touched.get(id).cloned().unwrap_or_else(|| last.clone());
        let held_twice = twice(&self.doc).into_iter().filter(|id| !self.base.twice.contains(id));
        if let Some((_, at, id)) = held_twice.map(|id| (by(&id).0, by(&id).1, id)).min() {
            return Err(broken(&at, Why::TwoItems(id)));
        }
        let new_references = dangling(&self.doc).into_iter().filter(|r| !self.base.dangling.contains(r));
        let named = new_references.map(|(item, field, target)| {
            // The change that removed the target, else the one that last touched the item naming it.
            let (order, at) = (self.touched.get(&target).cloned())
                .or_else(|| item.as_deref().and_then(|item| self.touched.get(item).cloned()))
                .unwrap_or_else(|| last.clone());
            (order, at, item, field, target)
        });
        if let Some((_, at, item, field, target)) = named.min() {
            return Err(broken(&at, Why::Dangling { item, field, target }));
        }
        let new = |doc: &Value| -> Vec<String> {
            (self.reader.rules)(doc).into_iter().filter(|b| !self.base.breaches.contains(b)).collect()
        };
        if !new(&self.doc).is_empty() {
            let (at, what) = self.first(&start, changes, whole, &new);
            return Err(broken(&at, Why::Breach(what)));
        }
        Ok(())
    }

    /// The first change of `changes`, applied again from `start`, after which `found` finds something, with the first of
    /// what it finds then; `whole` and the first of what it finds at the end where no single change shows it.
    fn first(
        &self,
        start: &Value,
        changes: &[Change],
        whole: &Place,
        found: &dyn Fn(&Value) -> Vec<String>,
    ) -> (Place, String) {
        let mut run = Run {
            building: self.building,
            documents: self.documents,
            reader: self.reader,
            doc: start.clone(),
            base: Baseline {
                dangling: BTreeSet::new(),
                twice: BTreeSet::new(),
                unread: BTreeSet::new(),
                breaches: BTreeSet::new(),
            },
            app: Vec::new(),
            touched: HashMap::new(),
            order: 0,
            read: Vec::new(),
            chain: Vec::new(),
        };
        for (at, change) in changes {
            let _ = run.apply(at, change);
            if let Some(what) = found(&run.doc).into_iter().min() {
                return (at.clone(), what);
            }
        }
        (whole.clone(), found(&self.doc).into_iter().min().unwrap_or_default())
    }

    /// Applies one change to the state so far.
    fn apply(&mut self, at: &Place, change: &Value) -> Result<(), Why> {
        let text = |key: &'static str| change[key].as_str().filter(|s| !s.is_empty()).ok_or(Why::Malformed(key));
        let mark = |run: &mut Self, ids: &mut dyn Iterator<Item = String>| {
            for id in ids {
                run.touched.insert(id, (run.order, at.clone()));
            }
        };
        match change["op"].as_str() {
            Some("set") => {
                let (target, field) = (text("target")?, text("field")?);
                let value = change.get("value").ok_or(Why::Malformed("value"))?;
                let path = self.one(target, Why::TargetMissing)?;
                let no_place = || Why::NoPlace { target: target.to_string(), field: field.to_string() };
                let (tokens, last) = match field.strip_prefix('/') {
                    Some(pointer) => {
                        let mut tokens: Vec<String> = pointer.split('/').map(unescape).collect();
                        let last = tokens.pop().unwrap_or_default();
                        (tokens, last)
                    }
                    None => (Vec::new(), field.to_string()),
                };
                if last == "id" {
                    return Err(Why::SetsId(target.to_string()));
                }
                if last.is_empty() || tokens.iter().any(String::is_empty) {
                    return Err(no_place());
                }
                let held = ids(&self.doc);
                let item = at_path(&mut self.doc, &path);
                let parent = tokens.iter().try_fold(item, |v, t| step_into(v, t)).ok_or_else(no_place)?;
                let old = match &*parent {
                    Value::Object(map) => map.get(&last).cloned().unwrap_or(Value::Null),
                    Value::Array(list) => list.get(index(&last).ok_or_else(no_place)?).cloned().ok_or_else(no_place)?,
                    _ => return Err(no_place()),
                };
                if change.get("was").is_some_and(|was| !same(was, &old)) {
                    return Err(Why::Changed { target: target.to_string(), field: field.to_string() });
                }
                let was = ids(&old);
                let brought = walk_ids(value);
                check_brought(&brought, &held, &was)?;
                match parent {
                    Value::Object(map) if value.is_null() => {
                        map.remove(&last);
                    }
                    Value::Object(map) => {
                        map.insert(last, value.clone());
                    }
                    Value::Array(list) => list[index(&last).expect("checked")] = value.clone(),
                    _ => unreachable!("checked"),
                }
                mark(self, &mut was.into_iter().chain(brought).chain([target.to_string()]));
                Ok(())
            }
            Some("add") => {
                let (into, list) = (text("into")?, text("list")?);
                let item = change.get("item").filter(|item| item["id"].is_string()).ok_or(Why::Malformed("item"))?;
                let path = self.one(into, Why::IntoMissing)?;
                let brought = walk_ids(item);
                check_brought(&brought, &ids(&self.doc), &BTreeSet::new())?;
                let not_a_list = || Why::NotAList { into: into.to_string(), list: list.to_string() };
                let owner = at_path(&mut self.doc, &path).as_object_mut().ok_or_else(not_a_list)?;
                owner.entry(list).or_insert_with(|| Value::Array(Vec::new())).as_array_mut().ok_or_else(not_a_list)?;
                owner[list].as_array_mut().expect("a list").push(item.clone());
                mark(self, &mut brought.into_iter());
                Ok(())
            }
            Some("remove") => {
                let target = text("target")?;
                let mut path = self.one(target, Why::TargetMissing)?;
                let Some(last) = path.pop() else { return Err(Why::RemovesBuilding) };
                let removed = match (at_path(&mut self.doc, &path), last) {
                    (Value::Array(list), Seg::Index(i)) => list.remove(i),
                    (Value::Object(map), Seg::Key(key)) => map.remove(&key).unwrap_or(Value::Null),
                    _ => unreachable!("a path found in the document"),
                };
                mark(self, &mut walk_ids(&removed).into_iter());
                Ok(())
            }
            Some("app") => {
                if untold(change).is_none() {
                    let app = change["app"].as_str().expect("told").to_string();
                    self.app.push(AppChange { app, at: at.clone(), change: change["change"].clone() });
                }
                Ok(())
            }
            // Not applied: told apart before any change applies (`untold`).
            _ => Ok(()),
        }
    }

    /// The one place in the state where the item `id` lies; `missing` where none does.
    fn one(&self, id: &str, missing: fn(String) -> Why) -> Result<Vec<Seg>, Why> {
        let mut found = Vec::new();
        locate(&self.doc, id, &mut Vec::new(), &mut found);
        match found.len() {
            0 => Err(missing(id.to_string())),
            1 => Ok(found.pop().expect("one")),
            _ => Err(Why::TwoItems(id.to_string())),
        }
    }
}

/// Whether the ids a change brings (`brought`, in the order it holds them) may come into a state holding `held`, where
/// the place it writes held `was`: none twice, none the state holds elsewhere. The smallest id is named.
fn check_brought(brought: &[String], held: &BTreeSet<String>, was: &BTreeSet<String>) -> Result<(), Why> {
    let mut seen = BTreeSet::new();
    let twice: BTreeSet<&String> = brought.iter().filter(|id| !seen.insert(*id)).collect();
    if let Some(id) = twice.first() {
        return Err(Why::TwoItems(id.to_string()));
    }
    if let Some(id) = brought.iter().filter(|id| !was.contains(*id) && held.contains(*id)).min() {
        return Err(Why::AlreadyHeld(id.clone()));
    }
    Ok(())
}

/// Why the reader cannot tell what `change` does: an op it does not know, an `app` change without its app or its
/// change. None for a change it applies or hands back.
fn untold(change: &Value) -> Option<Why> {
    match change["op"].as_str() {
        Some("set" | "add" | "remove") => None,
        Some("app") => match (change["app"].as_str(), change["change"].is_object()) {
            (Some(app), true) if !app.is_empty() => None,
            _ => Some(Why::App),
        },
        _ => Some(Why::Op(change.get("op").cloned().unwrap_or(Value::Null))),
    }
}

/// A step of a path into a JSON value.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Seg {
    Key(String),
    Index(usize),
}

/// Collects into `found` the paths of the objects in `value` whose `id` is `id`.
fn locate(value: &Value, id: &str, path: &mut Vec<Seg>, found: &mut Vec<Vec<Seg>>) {
    match value {
        Value::Object(map) => {
            if map.get("id").and_then(Value::as_str) == Some(id) {
                found.push(path.clone());
            }
            for (key, item) in map {
                path.push(Seg::Key(key.clone()));
                locate(item, id, path, found);
                path.pop();
            }
        }
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                path.push(Seg::Index(i));
                locate(item, id, path, found);
                path.pop();
            }
        }
        _ => {}
    }
}

/// The value at `path` in `value`.
fn at_path<'v>(value: &'v mut Value, path: &[Seg]) -> &'v mut Value {
    path.iter().fold(value, |v, seg| match seg {
        Seg::Key(key) => &mut v[key.as_str()],
        Seg::Index(i) => &mut v[*i],
    })
}

/// The value a JSON pointer's token names in `value`, where it has one.
fn step_into<'v>(value: &'v mut Value, token: &str) -> Option<&'v mut Value> {
    match value {
        Value::Object(map) => map.get_mut(token),
        Value::Array(list) => list.get_mut(index(token)?),
        _ => None,
    }
}

/// A JSON pointer's array index (RFC 6901: digits, no leading zero; no `-`).
fn index(token: &str) -> Option<usize> {
    let digits =
        !token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()) && (token == "0" || !token.starts_with('0'));
    digits.then(|| token.parse().ok()).flatten()
}

/// A JSON pointer's token unescaped (RFC 6901: `~1` is `/`, `~0` is `~`).
fn unescape(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

/// Whether two values are one in canonical JSON: numbers by their value (`30` is `30.0`), members in any order.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, a)| b.get(key).is_some_and(|b| same(a, b)))
        }
        _ => a == b,
    }
}

/// The ids of the items in `value`, at any depth.
fn ids(value: &Value) -> BTreeSet<String> {
    walk_ids(value).into_iter().collect()
}

/// The ids held by more than one item of `value`.
fn twice(value: &Value) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    walk_ids(value).into_iter().filter(|id| !seen.insert(id.clone())).collect()
}

/// The ids of the items in `value`, at any depth, in the order the value holds them.
fn walk_ids(value: &Value) -> Vec<String> {
    let mut found = Vec::new();
    each(value, &mut |map| {
        if let Some(id) = map.get("id").and_then(Value::as_str) {
            found.push(id.to_string());
        }
    });
    found
}

/// Calls `f` with every object in `value`, at any depth, outer first.
fn each(value: &Value, f: &mut impl FnMut(&Map<String, Value>)) {
    match value {
        Value::Object(map) => {
            f(map);
            map.values().for_each(|item| each(item, f));
        }
        Value::Array(items) => items.iter().for_each(|item| each(item, f)),
        _ => {}
    }
}

/// The references in the building `doc` whose item is not in it ([`REFERENCES`]).
fn dangling(doc: &Value) -> BTreeSet<Reference> {
    fn walk(value: &Value, item: Option<&str>, held: &BTreeSet<String>, found: &mut BTreeSet<Reference>) {
        match value {
            Value::Object(map) => {
                let item = map.get("id").and_then(Value::as_str).or(item);
                for field in REFERENCES {
                    let named = match map.get(field) {
                        Some(Value::String(id)) => vec![id.as_str()],
                        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
                        _ => Vec::new(),
                    };
                    for target in named.into_iter().filter(|id| !held.contains(*id)) {
                        found.insert((item.map(str::to_string), field.to_string(), target.to_string()));
                    }
                }
                map.values().for_each(|v| walk(v, item, held, found));
            }
            Value::Array(items) => items.iter().for_each(|v| walk(v, item, held, found)),
            _ => {}
        }
    }
    let mut found = BTreeSet::new();
    walk(doc, None, &ids(doc), &mut found);
    found
}
