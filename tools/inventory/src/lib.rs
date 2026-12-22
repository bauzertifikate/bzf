// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The inventory of a building beyond its layered items (since 0.4): components and their bodies, a material's
//! constituents, amounts as installed, and the solids an import kept for its items (building.json `component`,
//! `installed`, an item's `solid`; common.json `constituent`). Two rules a reader derives from several fields are each
//! one function here: whether an item's kept solid counts ([`Inventory::kept`]) and where an amount of a material in an
//! item comes from ([`Inventory::amount`]). What a building document says against itself about them is
//! [`contradictions`], what a reader should know without it being an error is [`notes`].
//!
//! An [`Inventory`] indexes a building once (its items by id, what each delivery covers, the items of the imports of its
//! plan states), so that checking it grows with the number of its items and deliveries, not with their product.
//!
//! What each function answers, for a program that counts a building's materials:
//!
//! - [`items`] and [`Inventory::items`]: what the items of the inventory are, each with its [`Kind`], storey and part.
//! - [`Inventory::materials`]: which materials an item holds, so that a program knows which names to ask about.
//! - [`area`]: the amount of an opening as a whole by its geometry, its area in m² (its count is one).
//! - [`Inventory::amount`]: where the amount of one material in one item comes from ([`Amount`]): a delivery, two
//!   deliveries (an error), the item's geometry, a quantity its source states, a ratio, a share of no stated basis,
//!   modelled reinforcement, nothing in the building, or elsewhere (its elements, its owner's layer).
//! - [`Inventory::reinforcement`]: the same for an item's reinforcement, whatever its name.
//! - [`Inventory::kept`]: whether the solid an import kept for an item counts, and if not, why ([`Kept`]).
//! - [`Inventory::covers`]: which items each installed entry covers.
//! - [`contradictions`]: what the building documents of a project say against themselves about their inventory (errors).
//! - [`notes`]: what a reader should know of it without it being an error.
//! - [`settled`]: a document holding conflicts as the apps read it, each conflict settled.
//!
//! It reads documents as `serde_json` values, as they are written (`schema/bzf/1/building.json`, `plan-import.json`):
//! no files, no network. It says where an amount comes from, not how much it is: the volumes are the solids'
//! (SOLIDS.md, the crate `bzf-solids`).
//!
//! The text is the rule (building.json `installed` and each item's `solid`, README.md "The inventory beyond layered
//! items"). Where this crate and the text differ, the crate is wrong: please report it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// `value` with every `{"$conflict": {"values": [a, …]}}` replaced by `a`, or by its `model` where a re-import named
/// the model's value: a document as the apps read it. A member or an array entry whose conflict settles by `null` (a
/// value one side removed) is left out.
pub fn settled(value: Value) -> Value {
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

/// What an item of a building document is, as far as its kept solid and its amounts go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A wall of a storey.
    Wall,
    /// A slab of a storey.
    Slab,
    /// A roof plate of a part.
    Roof,
    /// An opening in a wall.
    Opening,
    /// An element (a wall's layer, a slab's or roof's plate); its `solid` is of 0.3.
    Element,
    /// A component of a storey or a part.
    Component,
    /// A storey's `floor` build-up, by the storey's id.
    Floor,
    /// A dormer of a part.
    Dormer,
    /// A roof opening of a part (a roof window, a skylight, a light dome).
    RoofOpening,
    /// An opening in a dormer's wall.
    DormerOpening,
    /// A technical building system.
    System,
}

impl Kind {
    /// The fields of an item of this kind whose values its kept solid holds for, besides what shapes its stored solid
    /// from outside it ([`Inventory::kept`]): while they are as its import gave them, the solid is valid (building.json,
    /// each item's `solid`). A field naming a construction holds for that construction's layers' thicknesses too.
    pub fn geometric_fields(self) -> &'static [&'static str] {
        match self {
            Kind::Wall => &["line", "placement", "bottom", "top", "kind", "construction"],
            Kind::Slab => &["outline", "holes", "top", "construction"],
            Kind::Roof => &["plate", "construction"],
            Kind::Opening => &["host", "offset", "sill", "width", "height"],
            Kind::Element => &["plate"],
            Kind::Component => &["body", "construction"],
            Kind::Floor | Kind::Dormer | Kind::RoofOpening | Kind::DormerOpening | Kind::System => &[],
        }
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Wall => "wall",
            Kind::Slab => "slab",
            Kind::Roof => "roof plate",
            Kind::Opening => "opening",
            Kind::Element => "element",
            Kind::Component => "component",
            Kind::Floor => "floor build-up of storey",
            Kind::Dormer => "dormer",
            Kind::RoofOpening => "roof opening",
            Kind::DormerOpening => "dormer opening",
            Kind::System => "system",
        }
    }
}

/// An item of a building document, with the storey and part it lies in.
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    /// What it is.
    pub kind: Kind,
    /// The item (for a floor build-up, its storey).
    pub value: &'a Value,
    /// The storey it lies in, where it lies in one.
    pub storey: Option<&'a Value>,
    /// The part it lies in, where it lies in one.
    pub part: Option<&'a Value>,
}

impl<'a> Item<'a> {
    /// Its id.
    pub fn id(&self) -> &'a str {
        self.value["id"].as_str().unwrap_or_default()
    }
}

fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

/// Every item of `building` with its kind, part by part (its storeys' items, then its roof plates, dormers, components,
/// roof openings and dormers' openings), then its systems.
pub fn items(building: &Value) -> Vec<Item<'_>> {
    let mut out = Vec::new();
    for part in list(building, "parts") {
        for storey in list(part, "storeys") {
            let at = |kind, value| Item { kind, value, storey: Some(storey), part: Some(part) };
            for (key, kind) in [
                ("walls", Kind::Wall),
                ("slabs", Kind::Slab),
                ("openings", Kind::Opening),
                ("elements", Kind::Element),
                ("components", Kind::Component),
            ] {
                out.extend(list(storey, key).map(|value| at(kind, value)));
            }
            if storey["floor"].is_string() {
                out.push(at(Kind::Floor, storey));
            }
        }
        let at = |kind, value| Item { kind, value, storey: None, part: Some(part) };
        out.extend(list(part, "roofs").map(|value| at(Kind::Roof, value)));
        out.extend(list(part, "dormers").map(|value| at(Kind::Dormer, value)));
        out.extend(list(part, "components").map(|value| at(Kind::Component, value)));
        out.extend(list(part, "roofOpenings").map(|value| at(Kind::RoofOpening, value)));
        for dormer in list(part, "dormers") {
            out.extend(list(dormer, "openings").map(|value| at(Kind::DormerOpening, value)));
        }
    }
    out.extend(list(building, "systems").map(|value| Item { kind: Kind::System, value, storey: None, part: None }));
    out
}

/// The amount of an opening as a whole by its geometry (an opening in a wall, a roof opening, an opening in a dormer's
/// wall): its area in m², its `outline`'s where it has one, else `width` × `height`, in its wall's elevation or in the roof's plane; its count is one. An
/// opening holds no material of the building: it is counted as a whole, by its product, and never by its kept solid,
/// which is what it takes out of its wall. A curtain wall's field runs to the axes of its members, which are components
/// of their own. None for any other item, and for an opening without a width and a height above zero: what the
/// calculation's method assumes, listed (building.json `installed`). A material an installed entry covers in an opening
/// is asked of [`Inventory::amount`] as in any item, and does not replace the opening's area.
pub fn area(item: &Item) -> Option<f64> {
    if !matches!(item.kind, Kind::Opening | Kind::RoofOpening | Kind::DormerOpening) {
        return None;
    }
    let (width, height) = (item.value["width"].as_i64()?, item.value["height"].as_i64()?);
    if width <= 0 || height <= 0 {
        return None;
    }
    // One that is no rectangle has its outline's area, by the shoelace formula.
    let corner = |p: &Value| Some([p.get(0)?.as_i64()? as f64, p.get(1)?.as_i64()? as f64]);
    let ring: Option<Vec<[f64; 2]>> = item.value["outline"].as_array().and_then(|o| o.iter().map(corner).collect());
    let Some(ring) = ring.filter(|ring| ring.len() > 2) else { return Some(width as f64 * height as f64 / 1e6) };
    let next = ring.iter().cycle().skip(1);
    let twice: f64 = ring.iter().zip(next).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    Some(twice.abs() / 2e6)
}

/// Whether `item` is a component of kind `reinforcement`: reinforcement a source models on its own.
fn is_reinforcement(item: &Item) -> bool {
    item.kind == Kind::Component && item.value["kind"] == "reinforcement"
}

/// The construction `id` of `building`.
fn construction<'a>(building: &'a Value, id: &str) -> Option<&'a Value> {
    list(building, "constructions").find(|c| c["id"].as_str() == Some(id))
}

/// What can be told of an item's kept solid (its `solid`, a key into its plan state's import).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The import holds it, and the item and what shapes its stored solid are as the import gave them: a quantity is
    /// measured from it.
    Valid,
    /// The item names no plan state (`source.planState`), so no import can hold its solid.
    NoPlanState,
    /// The project holds no import of the item's plan state, so the solid can be neither read nor held to the fields.
    NoImport,
    /// The import of its plan state holds no solid by this key.
    NotInImport,
    /// The import holds the solid but no item with this item's id, so the solid cannot be held to its fields.
    NotImported,
    /// These have changed since the import (its own geometric fields, or `openings`, `storey`, `partner's openings`,
    /// `roof openings`, `dormers`): the solid no longer counts, and a quantity is measured from the stored geometry.
    Changed(Vec<&'static str>),
}

/// Where the amount of one material in one item comes from (building.json `installed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Amount {
    /// The item holds no amount of its own: an item made of elements with plates is its elements, an element without a
    /// plate is counted in its owner's layer.
    Elsewhere,
    /// One installed entry covers the item and the material, by its id: its total, counted once for all it covers.
    Delivered(String),
    /// Several installed entries cover the item and the material, by their ids: none of them counts, an error.
    Twice(Vec<String>),
    /// The item's geometry: a component's body (an extrusion of a valid section) or its kept solid while valid, an element's plate, the stored layers
    /// of a wall, slab, roof plate or dormer, a storey's floor build-up.
    Geometry,
    /// A quantity the item's source states (`component.quantities`).
    Stated,
    /// The item's components of kind `reinforcement`, by their ids: its reinforcement as the source modelled it,
    /// counted as those components (each by its own sources), never also as a constituent of the role
    /// `reinforcement`, whatever its name, and never assumed.
    Modelled(Vec<String>),
    /// A constituent the item's material states by a mass (`massPerVolume`, or `massFraction` with the material's
    /// density), times the item's own volume of that material.
    Ratio,
    /// A constituent whose share its source states without its basis (`fraction`), and the item's own volume of the
    /// material: a method may take it as a share of the volume under its named assumptions, and lists that it did.
    Fraction,
    /// Nothing in the building: what the calculation's method assumes, listed with its results, or open.
    Open,
}

/// The items of an import, by id, each with the building document it lies in.
struct Imported<'a> {
    doc: &'a Value,
    items: HashMap<&'a str, (&'a Value, Item<'a>)>,
}

/// A building document indexed once for its inventory.
pub struct Inventory<'a> {
    building: &'a Value,
    items: Vec<Item<'a>>,
    by_id: HashMap<&'a str, usize>,
    /// The elements of each item made of elements, and whether any of them carries a plate.
    elements: HashMap<&'a str, (Vec<&'a str>, bool)>,
    /// The components of kind `reinforcement` of each item, by the item's id: each one's id and material's name.
    reinforcement: HashMap<&'a str, Vec<(&'a str, Option<&'a str>)>>,
    /// What each installed entry covers, in the building's order of entries.
    covers: Vec<(&'a Value, BTreeSet<&'a str>)>,
    /// The entries covering each item, by the item's id and the entry's material.
    delivered: HashMap<(&'a str, &'a str), Vec<&'a str>>,
    /// The entries of the role `reinforcement` covering each item's reinforcement, by the item's id (for a component of
    /// kind `reinforcement`, its own id).
    by_role: HashMap<&'a str, Vec<&'a str>>,
    /// The imports of each plan state.
    imports: HashMap<&'a str, Vec<Imported<'a>>>,
}

/// The top of a wall, mm: its own, else its storey's; as high as can be where neither says.
fn wall_top(wall: &Item) -> f64 {
    let storey = || Some(wall.storey?["level"].as_f64()? + wall.storey?["height"].as_f64()?);
    wall.value["top"].as_f64().or_else(storey).unwrap_or(f64::INFINITY)
}

/// The lowest point of a part's roof, plates and roof as drawn, mm: nowhere where it has none, and as low as can be
/// where this program cannot tell (free planes, faces, a newer kind).
fn lowest(part: &Value) -> f64 {
    let plate = |roof: &Value| -> Option<f64> {
        let points = roof["plate"]["plane"]["points"].as_array()?;
        let point = |i: usize| -> Option<[f64; 3]> {
            let p = points.get(i)?.as_array()?;
            Some([p.first()?.as_f64()?, p.get(1)?.as_f64()?, p.get(2)?.as_f64()?])
        };
        let (a, b, c) = (point(0)?, point(1)?, point(2)?);
        let less = |p: [f64; 3], q: [f64; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        let dot = |p: [f64; 3], q: [f64; 3]| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
        let (u, w) = (less(b, a), less(c, a));
        // v: what of the third point's direction is at right angles to u.
        let along = dot(u, w) / dot(u, u);
        let v = [w[0] - along * u[0], w[1] - along * u[1], w[2] - along * u[2]];
        let (rise_u, rise_v) = (u[2] / dot(u, u).sqrt(), v[2] / dot(v, v).sqrt());
        let thickness = roof["plate"]["thickness"].as_f64().unwrap_or(0.0).abs();
        let corners = roof["plate"]["outline"].as_array()?.iter();
        let heights = corners.map(|q| Some(a[2] + q[0].as_f64()? * rise_u + q[1].as_f64()? * rise_v));
        let low = heights.collect::<Option<Vec<f64>>>()?.into_iter().reduce(f64::min)? - thickness;
        low.is_finite().then_some(low)
    };
    let plates = list(part, "roofs").map(|roof| plate(roof).unwrap_or(f64::NEG_INFINITY));
    let drawn = part.get("roof").map(|roof| roof["eaves"].as_f64().unwrap_or(f64::NEG_INFINITY));
    plates.chain(drawn).fold(f64::INFINITY, f64::min)
}

/// What of a part's roof shapes the walls under it: the roof as drawn, the plates with their build-ups' thicknesses,
/// and the dormers.
fn roof(building: &Value, part: Option<&Value>) -> Value {
    let thickness = |id: &Value| -> Vec<Value> {
        let layers = id.as_str().and_then(|id| construction(building, id)).map(|c| list(c, "layers"));
        layers.into_iter().flatten().map(|layer| layer["thickness"].clone()).collect()
    };
    let Some(part) = part else { return Value::Null };
    let plates = list(part, "roofs").map(|r| json!([r["id"], r["plate"], thickness(&r["construction"])]));
    let dormers = list(part, "dormers").map(|d| {
        let shape = ["id", "kind", "outline", "bottom", "eaves", "top", "hipRun", "host"].map(|key| d[key].clone());
        json!([shape, thickness(&d["roofConstruction"])])
    });
    json!([part["roof"], plates.collect::<Vec<_>>(), dormers.collect::<Vec<_>>()])
}

impl<'a> Inventory<'a> {
    /// `building` among `documents` (paths under `Daten/`), indexed.
    pub fn new(documents: &'a BTreeMap<String, Value>, building: &'a Value) -> Inventory<'a> {
        let items = items(building);
        let mut by_id = HashMap::new();
        for (n, item) in items.iter().enumerate() {
            by_id.entry(item.id()).or_insert(n);
        }
        let mut elements: HashMap<&str, (Vec<&str>, bool)> = HashMap::new();
        for item in items.iter().filter(|i| i.kind == Kind::Element) {
            if let Some(of) = item.value["of"].as_str() {
                let entry = elements.entry(of).or_default();
                entry.0.push(item.id());
                entry.1 |= item.value["plate"].is_object();
            }
        }
        let mut reinforcement: HashMap<&str, Vec<(&str, Option<&str>)>> = HashMap::new();
        for item in items.iter().filter(|i| is_reinforcement(i)) {
            if let Some(of) = item.value["of"].as_str() {
                reinforcement.entry(of).or_default().push((item.id(), item.value["material"]["name"].as_str()));
            }
        }
        let mut covers = Vec::new();
        let mut delivered: HashMap<(&str, &str), Vec<&str>> = HashMap::new();
        let mut by_role: HashMap<&str, Vec<&str>> = HashMap::new();
        for entry in list(building, "installed") {
            let kinds: Vec<&str> = list(&entry["covers"], "kinds").filter_map(Value::as_str).collect();
            let mut set: BTreeSet<&str> = list(&entry["covers"], "items").filter_map(Value::as_str).collect();
            let components = items.iter().filter(|i| i.kind == Kind::Component);
            set.extend(
                components.filter(|c| c.value["kind"].as_str().is_some_and(|k| kinds.contains(&k))).map(|c| c.id()),
            );
            let owners: Vec<&str> = set.iter().copied().collect();
            for owner in owners {
                set.extend(elements.get(owner).into_iter().flat_map(|(ids, _)| ids.iter().copied()));
                set.extend(reinforcement.get(owner).into_iter().flatten().map(|(id, _)| *id));
            }
            let entry_id = entry["id"].as_str().unwrap_or_default();
            if let Some(material) = entry["material"]["name"].as_str() {
                for id in &set {
                    delivered.entry((id, material)).or_default().push(entry_id);
                }
            }
            if entry["role"] == "reinforcement" {
                for id in &set {
                    by_role.entry(id).or_default().push(entry_id);
                }
            }
            covers.push((entry, set));
        }
        let mut imports: HashMap<&str, Vec<Imported>> = HashMap::new();
        for doc in documents.iter().filter(|(path, _)| path.starts_with("imports/")).map(|(_, doc)| doc) {
            let Some(plan) = doc["planState"].as_str() else { continue };
            let mut found = HashMap::new();
            for b in list(doc, "buildings") {
                for item in self::items(b) {
                    found.entry(item.id()).or_insert((b, item));
                }
            }
            imports.entry(plan).or_default().push(Imported { doc, items: found });
        }
        Inventory { building, items, by_id, elements, reinforcement, covers, delivered, by_role, imports }
    }

    /// Its items.
    pub fn items(&self) -> &[Item<'a>] {
        &self.items
    }

    /// The item `id`.
    pub fn item(&self, id: &str) -> Option<Item<'a>> {
        self.by_id.get(id).map(|n| self.items[*n])
    }

    /// What each installed entry covers: the items `covers.items` names, the elements of those made of elements and
    /// the components of kind `reinforcement` of those it names, and every component of a kind `covers.kinds` names.
    pub fn covers(&self) -> &[(&'a Value, BTreeSet<&'a str>)] {
        &self.covers
    }

    /// What can be told of the kept solid of `item`: none where it names no solid. Every case of building.json's rule,
    /// in one place. Besides the item's own geometric fields ([`Kind::geometric_fields`]), what shapes its stored solid
    /// from outside it must be as imported too: for a wall, the openings it hosts, its storey's level and height where
    /// it has no `bottom` or `top` of its own, the roof of its part where it may cut the wall (it reaches below the
    /// wall's top, here or in the import), and for a wall between parts its partner's openings; for a roof plate,
    /// the roof openings and dormers it hosts.
    pub fn kept(&self, item: &Item) -> Option<Kept> {
        let key = item.value["solid"].as_str()?;
        let Some(plan) = item.value["source"]["planState"].as_str() else { return Some(Kept::NoPlanState) };
        let Some(imports) = self.imports.get(plan) else { return Some(Kept::NoImport) };
        let Some(import) = imports.iter().find(|i| i.doc["solids"].get(key).is_some()) else {
            return Some(Kept::NotInImport);
        };
        let Some((their_building, theirs)) = import.items.get(item.id()) else { return Some(Kept::NotImported) };
        let thicknesses = |b: &Value, id: &Value| -> Option<Vec<Value>> {
            let layers = construction(b, id.as_str()?)?["layers"].as_array()?;
            Some(layers.iter().map(|l| l["thickness"].clone()).collect())
        };
        let (ours, theirs_v) = (item.value, theirs.value);
        let mut changed: Vec<&'static str> = (item.kind.geometric_fields().iter().copied())
            .filter(|field| {
                ours.get(*field) != theirs_v.get(*field)
                    || (*field == "construction"
                        && thicknesses(self.building, &ours[*field]) != thicknesses(their_building, &theirs_v[*field]))
            })
            .collect();
        // What it hosts, by id with the fields that shape the hosting item's solid.
        let hosted = |within: Option<&Value>, key: &str, host: &str, fields: &[&str]| -> BTreeMap<String, Vec<Value>> {
            (within.into_iter().flat_map(|w| list(w, key)))
                .filter(|o| o["host"].as_str() == Some(host))
                .map(|o| (o["id"].to_string(), fields.iter().map(|f| o[*f].clone()).collect()))
                .collect()
        };
        let id = item.id();
        match item.kind {
            Kind::Wall => {
                const OPENING: [&str; 4] = ["offset", "sill", "width", "height"];
                if hosted(item.storey, "openings", id, &OPENING) != hosted(theirs.storey, "openings", id, &OPENING) {
                    changed.push("openings");
                }
                let own = ours.get("bottom").is_some() && ours.get("top").is_some();
                let level = |s: Option<&Value>| s.map(|s| (s["level"].clone(), s["height"].clone()));
                if !own && level(item.storey) != level(theirs.storey) {
                    changed.push("storey");
                }
                let cuts = |wall: &Item| wall.part.is_some_and(|part| lowest(part) < wall_top(wall));
                if (cuts(item) || cuts(theirs)) && roof(self.building, item.part) != roof(their_building, theirs.part) {
                    changed.push("roof");
                }
                if let Some(partner) = ours["between"].as_str() {
                    let ours_p = self.item(partner).map(|p| hosted(p.storey, "openings", partner, &OPENING));
                    let theirs_p =
                        import.items.get(partner).map(|(_, p)| hosted(p.storey, "openings", partner, &OPENING));
                    if ours_p != theirs_p {
                        changed.push("partner's openings");
                    }
                }
            }
            Kind::Roof => {
                const OPENING: [&str; 4] = ["at", "width", "height", "angle"];
                const DORMER: [&str; 9] = [
                    "kind",
                    "outline",
                    "bottom",
                    "eaves",
                    "top",
                    "hipRun",
                    "frontConstruction",
                    "cheekConstruction",
                    "roofConstruction",
                ];
                if hosted(item.part, "roofOpenings", id, &OPENING) != hosted(theirs.part, "roofOpenings", id, &OPENING)
                {
                    changed.push("roof openings");
                }
                if hosted(item.part, "dormers", id, &DORMER) != hosted(theirs.part, "dormers", id, &DORMER) {
                    changed.push("dormers");
                }
            }
            _ => {}
        }
        Some(if changed.is_empty() { Kept::Valid } else { Kept::Changed(changed) })
    }

    /// The main materials of `item`, as the building writes them (common.json `material`): a component's material,
    /// and the layers' materials (and those of their parts) of the constructions it names, for an element the one
    /// layer of its owner's construction it is, for a dormer those of its front, cheeks and roof. The names a program
    /// asks [`Inventory::amount`] for: each material's name, unless it is only its constituents (`constituentsOnly`),
    /// and the names of each one's `constituents`. An opening and a system hold none.
    pub fn materials(&self, item: &Item<'a>) -> Vec<&'a Value> {
        let v = item.value;
        let mut out: Vec<&Value> = v.get("material").into_iter().collect();
        let mut layers_of = |id: Option<&str>, only: Option<usize>| {
            let layers = id.and_then(|id| construction(self.building, id)).and_then(|c| c["layers"].as_array());
            for (_, layer) in layers.into_iter().flatten().enumerate().filter(|(i, _)| only.is_none_or(|l| l == *i)) {
                out.push(&layer["material"]);
                out.extend(list(layer, "parts").map(|p| &p["material"]));
            }
        };
        match item.kind {
            Kind::Element => {
                let owner = v["of"].as_str().and_then(|of| self.item(of));
                if let Some(owner) = owner {
                    layers_of(owner.value["construction"].as_str(), v["layer"].as_u64().map(|l| l as usize));
                }
            }
            Kind::Floor => layers_of(v["floor"].as_str(), None),
            Kind::Dormer => {
                for key in ["frontConstruction", "cheekConstruction", "roofConstruction"] {
                    layers_of(v[key].as_str(), None);
                }
            }
            _ => layers_of(v["construction"].as_str(), None),
        }
        out
    }

    /// What an item made of elements, or an element, holds of its own, where that is nothing: an item whose elements
    /// carry plates is its plates (`Elsewhere`); an element without a plate is its owner's layer (`Elsewhere`), unless
    /// only some elements of its owner carry plates: then its owner is its plates and nothing counts the element's
    /// layer (`Open`, noted by [`notes`]). None for any other item and for an element with a plate.
    fn elsewhere(&self, item: &Item) -> Option<Amount> {
        match item.kind {
            Kind::Wall | Kind::Slab | Kind::Roof => {
                self.elements.get(item.id()).is_some_and(|(_, plated)| *plated).then_some(Amount::Elsewhere)
            }
            Kind::Element if !item.value["plate"].is_object() => {
                Some(if self.partly_plated(item) { Amount::Open } else { Amount::Elsewhere })
            }
            _ => None,
        }
    }

    /// Whether `element`, which carries no plate, is of an item some of whose elements carry plates.
    fn partly_plated(&self, element: &Item) -> bool {
        let owner = element.value["of"].as_str();
        owner.and_then(|of| self.elements.get(of)).is_some_and(|(_, plated)| *plated)
    }

    /// Where `item`'s own amount of a main material comes from, deliveries aside: its geometry, a quantity its source
    /// states, or nothing.
    fn own(&self, item: &Item) -> Amount {
        let geometry = match item.kind {
            // An extrusion of no valid section has no geometry (its error is reported): its stated quantity, or none.
            Kind::Component => {
                let body = &item.value["body"];
                (body["kind"] == "extrusion" && section(body)) || self.kept(item) == Some(Kept::Valid)
            }
            Kind::Wall | Kind::Slab | Kind::Roof | Kind::Element | Kind::Floor | Kind::Dormer => true,
            Kind::Opening | Kind::RoofOpening | Kind::DormerOpening | Kind::System => false,
        };
        if geometry {
            Amount::Geometry
        } else if item.value["quantities"].as_array().is_some_and(|q| !q.is_empty()) {
            Amount::Stated
        } else {
            Amount::Open
        }
    }

    /// Where the amount of the material named `material` in `item` comes from: the first source that applies of those
    /// building.json `installed` orders. A name the item holds as a main material is in that role; one it holds only
    /// as a constituent is in that role; the name of a material that is only its constituents (`constituentsOnly`) is
    /// no material of the item. Main material: delivered, geometry, stated, assumed (`Open`). Constituent: delivered;
    /// for one of the role `reinforcement`, the item's components of kind `reinforcement` whatever their names
    /// (`Modelled`); the stated share by mass times the item's own volume (by geometry or a stated quantity, never a
    /// delivered total; a mass fraction needs the material's density: `Ratio`); a share of no stated basis
    /// (`Fraction`); assumed. A delivery is by the entry's material's name, or, for an entry of the role
    /// `reinforcement`, of the item's reinforcement whatever its name (its constituents of that role; for a component
    /// of kind `reinforcement`, its own material). An item made of elements, and an element without a plate, hold no
    /// amount of their own. Every case of that rule, in one place.
    pub fn amount(&self, item: &Item, material: &str) -> Amount {
        if let Some(amount) = self.elsewhere(item) {
            return amount;
        }
        let mains = self.materials(item);
        let only = |m: &Value| m["constituentsOnly"] == true;
        let constituents: Vec<(&Value, &Value)> = (mains.iter())
            .flat_map(|main| list(main, "constituents").map(move |c| (*main, c)))
            .filter(|(_, c)| c["material"]["name"].as_str() == Some(material))
            .collect();
        let main = mains.iter().any(|m| !only(m) && m["name"].as_str() == Some(material));
        let bar = is_reinforcement(item);
        let reinforcing = (main && bar) || (!main && constituents.iter().any(|(_, c)| c["role"] == "reinforcement"));
        let mut entries: Vec<&str> = self.delivered.get(&(item.id(), material)).cloned().unwrap_or_default();
        if reinforcing {
            entries.extend(self.by_role.get(item.id()).into_iter().flatten());
        }
        entries.sort_unstable();
        entries.dedup();
        match entries.as_slice() {
            [one] => return Amount::Delivered(one.to_string()),
            [_, _, ..] => return Amount::Twice(entries.iter().map(|s| s.to_string()).collect()),
            [] => {}
        }
        if main {
            return self.own(item);
        }
        if constituents.is_empty() {
            return Amount::Open;
        }
        if reinforcing && let Some(modelled) = self.modelled(item) {
            return Amount::Modelled(modelled);
        }
        let mut fraction = false;
        for (main, c) in constituents {
            let name = main["name"].as_str().unwrap_or_default();
            let delivered = !only(main) && self.delivered.contains_key(&(item.id(), name));
            let volume = !delivered && matches!(self.own(item), Amount::Geometry | Amount::Stated);
            let mass = c["massPerVolume"].is_number()
                || (c["massFraction"].is_number() && main["density"].as_f64().is_some_and(|d| d > 0.0));
            if volume && mass {
                return Amount::Ratio;
            }
            fraction |= volume && c["fraction"].is_number();
        }
        if fraction { Amount::Fraction } else { Amount::Open }
    }

    /// Where the reinforcement of `item` comes from, whatever its name: a delivery of the role `reinforcement` covering
    /// it; its components of kind `reinforcement` (`Modelled`: a method assumes none for it then, even where it states
    /// no constituent); else its first constituent of that role, as [`Inventory::amount`] has it; else nothing stated
    /// (`Open`: the method's assumption, listed).
    pub fn reinforcement(&self, item: &Item) -> Amount {
        if let Some(amount) = self.elsewhere(item) {
            return amount;
        }
        match self.by_role.get(item.id()).map(Vec::as_slice) {
            Some([one]) => return Amount::Delivered(one.to_string()),
            Some(many) if many.len() > 1 => return Amount::Twice(many.iter().map(|s| s.to_string()).collect()),
            _ => {}
        }
        if let Some(modelled) = self.modelled(item) {
            return Amount::Modelled(modelled);
        }
        let mains = self.materials(item);
        let stated = (mains.iter())
            .flat_map(|m| list(m, "constituents"))
            .find(|c| c["role"] == "reinforcement")
            .and_then(|c| c["material"]["name"].as_str());
        match stated {
            Some(name) => self.amount(item, name),
            None => Amount::Open,
        }
    }

    /// The ids of the components of kind `reinforcement` of `item`, where it has any.
    fn modelled(&self, item: &Item) -> Option<Vec<String>> {
        let ids: Vec<String> = self.reinforcement.get(item.id())?.iter().map(|(id, _)| id.to_string()).collect();
        (!ids.is_empty()).then_some(ids)
    }

    /// The names of every material the building holds, main or constituent, its deliveries left out.
    fn names(&self) -> HashSet<&'a str> {
        fn walk<'a>(value: &'a Value, out: &mut HashSet<&'a str>) {
            match value {
                Value::Object(map) => {
                    if let Some(name) = map.get("material").and_then(|m| m["name"].as_str()) {
                        out.insert(name);
                    }
                    map.iter().filter(|(k, _)| *k != "installed").for_each(|(_, v)| walk(v, out));
                }
                Value::Array(items) => items.iter().for_each(|v| walk(v, out)),
                _ => {}
            }
        }
        let mut out = HashSet::new();
        walk(self.building, &mut out);
        out
    }
}

fn points(value: &Value) -> Option<Vec<[i64; 2]>> {
    value.as_array()?.iter().map(|p| Some([p[0].as_i64()?, p[1].as_i64()?])).collect()
}

/// Whether the extrusion `body` has a section an extrusion can have (`bzf_solids::section`): its profile a simple ring,
/// its holes lying apart inside it. A component whose extrusion has none has no geometry, and is an error.
fn section(body: &Value) -> bool {
    let holes: Option<Vec<Vec<[i64; 2]>>> =
        body["holes"].as_array().map_or(Some(Vec::new()), |holes| holes.iter().map(points).collect());
    points(&body["profile"]).zip(holes).is_some_and(|(profile, holes)| bzf_solids::section(&profile, &holes))
}

/// Calls `f` with every object in `value` that holds `constituents`: a material, wherever it is.
fn with_constituents<'a>(value: &'a Value, f: &mut impl FnMut(&'a Value)) {
    match value {
        Value::Object(map) => {
            if map.get("constituents").is_some_and(Value::is_array) {
                f(value);
            }
            map.values().for_each(|v| with_constituents(v, f));
        }
        Value::Array(items) => items.iter().for_each(|v| with_constituents(v, f)),
        _ => {}
    }
}

/// What the building documents among `documents` say against themselves about their inventory: a component's `of`
/// naming no wall, slab or roof plate of the building, or its `construction` none of its constructions; an extrusion
/// whose profile is no simple ring or whose holes do not lie apart inside it; a component's layers more than 0.5 mm
/// thicker or thinner than its body is long; a material's constituents more than the whole; an installed entry
/// covering an id that is no item of the building, and two of one material covering one item; an item's kept solid
/// without a plan state, or one its plan state's import does not hold (an element's, valid under 0.3, is only noted:
/// [`notes`]).
pub fn contradictions(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (path, doc) in documents.iter().filter(|(path, _)| path.starts_with("buildings/")) {
        let doc = settled(doc.clone());
        let inventory = Inventory::new(documents, &doc);
        let hosts: HashSet<&str> = (inventory.items().iter())
            .filter(|i| matches!(i.kind, Kind::Wall | Kind::Slab | Kind::Roof | Kind::Component))
            .map(Item::id)
            .collect();
        // The components whose `of`, followed on, comes to an end: a long chain is walked once.
        let mut ends: HashSet<&str> = HashSet::new();
        for item in inventory.items() {
            let id = item.id();
            if item.kind == Kind::Component {
                let v = item.value;
                // `of` forms no cycle: followed from the component, it never comes back to it.
                let mut seen: HashSet<&str> = HashSet::from([id]);
                let mut at = v["of"].as_str();
                let mut cycle = false;
                while let Some(next) = at.filter(|next| !ends.contains(next)) {
                    if !seen.insert(next) {
                        found.push(format!("{path}: component {id} is of itself through {next}: `of` forms a cycle"));
                        cycle = true;
                        break;
                    }
                    at =
                        inventory.item(next).filter(|i| i.kind == Kind::Component).and_then(|i| i.value["of"].as_str());
                }
                if !cycle {
                    ends.extend(seen);
                }
                if let Some(of) = v["of"].as_str().filter(|of| !hosts.contains(of) || *of == id) {
                    found.push(format!(
                        "{path}: component {id} is of {of}, which is no wall, slab, roof plate or other component of its \
                         building"
                    ));
                }
                let layers = v["construction"].as_str().map(|c| (c, construction(&doc, c)));
                if let Some((c, None)) = layers {
                    found.push(format!(
                        "{path}: component {id} names the construction {c}, which its building does not have"
                    ));
                }
                let body = &v["body"];
                if body["kind"] == "extrusion" {
                    if !section(body) {
                        found.push(format!(
                            "{path}: component {id} has a profile that is no simple ring, or holes that do not lie apart \
                             inside it"
                        ));
                    }
                    if let (Some((_, Some(c))), Some(length)) = (layers, body["length"].as_f64()) {
                        let thick: f64 =
                            list(c, "layers").filter_map(|l| l["thickness"].as_f64()).sum::<f64>() * 1000.0;
                        if (thick - length).abs() > 0.5 {
                            found.push(format!(
                                "{path}: component {id} is {length:.1} mm long, its construction's layers {thick:.1} mm thick"
                            ));
                        }
                    }
                }
            }
            if item.kind != Kind::Element {
                let solid = item.value["solid"].as_str().unwrap_or_default();
                match inventory.kept(item) {
                    Some(Kept::NoPlanState) => found.push(format!(
                        "{path}: {} {id} names a kept solid but no plan state (source.planState) whose import holds it",
                        item.kind.name()
                    )),
                    Some(Kept::NotInImport) => found.push(format!(
                        "{path}: {} {id} names the solid {solid}, which the import of its plan state does not hold",
                        item.kind.name()
                    )),
                    _ => {}
                }
            }
        }

        with_constituents(&doc, &mut |material| {
            let density = material["density"].as_f64().filter(|d| *d > 0.0);
            let share: f64 = list(material, "constituents")
                .map(|c| {
                    c["massFraction"].as_f64().or_else(|| Some(c["massPerVolume"].as_f64()? / density?)).unwrap_or(0.0)
                })
                .sum();
            let name = material["name"].as_str().unwrap_or_default();
            if share > 1.0 + 1e-9 {
                found.push(format!(
                    "{path}: the constituents of {name} are {share:.3} of its mass, more than the whole"
                ));
            }
            // A share of no stated basis: at most the whole among themselves.
            let fraction: f64 = list(material, "constituents").filter_map(|c| c["fraction"].as_f64()).sum();
            if fraction > 1.0 + 1e-9 {
                found.push(format!(
                    "{path}: the constituents of {name} are {fraction:.3} of it by their fractions, more than the whole"
                ));
            }
        });

        for (entry, _) in inventory.covers() {
            let entry_id = entry["id"].as_str().unwrap_or_default();
            for id in list(&entry["covers"], "items").filter_map(Value::as_str) {
                if inventory.item(id).is_none() {
                    found.push(format!("{path}: installed {entry_id} covers {id}, which is no item of its building"));
                }
            }
        }
        // Two entries of one material covering one item: the rule's own case of `amount`, asked only where it can be.
        let mut twice: BTreeSet<(&str, &str)> = BTreeSet::new();
        for ((id, material), entries) in &inventory.delivered {
            if entries.len() > 1 {
                twice.insert((id, material));
            }
        }
        let mut said: HashSet<(&str, Vec<String>)> = HashSet::new();
        for (id, material) in twice {
            let Some(item) = inventory.item(id) else { continue };
            if let Amount::Twice(ids) = inventory.amount(&item, material) {
                found.push(format!(
                    "{path}: {} {id} is covered by {} installed entries of {material} ({}): none of them counts",
                    item.kind.name(),
                    ids.len(),
                    ids.join(", ")
                ));
                said.insert((id, ids));
            }
        }
        // Two entries of the role `reinforcement` covering one item, whatever their names: the case of
        // `reinforcement`, asked where it can be, and said once where the entries are already said by their material.
        let roles: BTreeSet<&str> =
            (inventory.by_role.iter()).filter(|(_, e)| e.len() > 1).map(|(id, _)| *id).collect();
        for id in roles {
            let Some(item) = inventory.item(id) else { continue };
            if let Amount::Twice(ids) = inventory.reinforcement(&item) {
                if said.contains(&(id, ids.clone())) {
                    continue;
                }
                found.push(format!(
                    "{path}: {} {id}: its reinforcement is covered by {} installed entries of the role reinforcement \
                     ({}): none of them counts",
                    item.kind.name(),
                    ids.len(),
                    ids.join(", ")
                ));
            }
        }
    }
    found
}

/// What a reader should know of the inventory of the building documents among `documents`, without it being an error:
/// an installed entry that covers no item, or whose material is the name of no material of its building; an item's
/// kept solid that cannot be read or held to its fields or that no longer counts; an element without a plate of an item
/// only some of whose elements carry plates; and an element's kept solid its import does not hold or that names no
/// plan state (valid since 0.3).
pub fn notes(documents: &BTreeMap<String, Value>) -> Vec<String> {
    let mut found = Vec::new();
    for (path, doc) in documents.iter().filter(|(path, _)| path.starts_with("buildings/")) {
        let doc = settled(doc.clone());
        let inventory = Inventory::new(documents, &doc);
        let names = inventory.names();
        for (entry, set) in inventory.covers() {
            let entry_id = entry["id"].as_str().unwrap_or_default();
            if set.is_empty() {
                found.push(format!("{path}: installed {entry_id} covers no item: listed, never counted"));
            }
            let material = entry["material"]["name"].as_str().unwrap_or_default();
            if !set.is_empty() && !names.contains(material) {
                found.push(format!(
                    "{path}: installed {entry_id} is of {material}, the name of no material of its building: it is \
                     matched by name, so check it is the items' material"
                ));
            }
        }
        // An item whose reinforcement is taken as modelled: a person sees what was taken (no ratio is assumed for it).
        for item in inventory.items() {
            let Some(ids) = inventory.modelled(item) else { continue };
            let (mut kg, mut without) = (0.0, 0);
            for c in ids.iter().filter_map(|id| inventory.item(id)) {
                let mass = list(c.value, "quantities").find(|q| q["quantity"] == "mass").and_then(|q| {
                    let v = q["value"].as_f64()?;
                    match q["unit"].as_str()? {
                        "kg" => Some(v),
                        "t" => Some(v * 1000.0),
                        _ => None,
                    }
                });
                match mass {
                    Some(m) => kg += m,
                    None => without += 1,
                }
            }
            let without = if without > 0 { format!(", {without} without a stated mass") } else { String::new() };
            found.push(format!(
                "{path}: {} {}: its reinforcement is taken as modelled: {} component(s), {kg:.1} kg stated{without}; no \
                 ratio is assumed for it",
                item.kind.name(),
                item.id(),
                ids.len()
            ));
        }
        // An element without a plate of an item only some of whose elements carry plates: counted by nothing.
        for item in inventory.items().iter().filter(|i| i.kind == Kind::Element && !i.value["plate"].is_object()) {
            if inventory.partly_plated(item) {
                let of = item.value["of"].as_str().unwrap_or_default();
                let owner = inventory.item(of).map_or("item", |o| o.kind.name());
                found.push(format!(
                    "{path}: {owner} {of}, element {}: only some elements carry plates: this element's layer is \
                     counted by nothing",
                    item.id()
                ));
            }
        }
        for item in inventory.items() {
            let (id, name) = (item.id(), item.kind.name());
            let note = match inventory.kept(item) {
                None | Some(Kept::Valid) => continue,
                // Without a plan state or not in its import: an error ([`contradictions`]), but for an element, whose
                // `solid` is of 0.3.
                Some(Kept::NoPlanState | Kept::NotInImport) if item.kind != Kind::Element => continue,
                Some(Kept::NoPlanState) => "names a kept solid but no plan state whose import holds it".to_string(),
                Some(Kept::NotInImport) => format!(
                    "names the solid {}, which the import of its plan state does not hold",
                    item.value["solid"].as_str().unwrap_or_default()
                ),
                Some(Kept::NoImport) => {
                    "names a kept solid, but the import of its plan state is not here: measured from the stored geometry"
                        .to_string()
                }
                Some(Kept::NotImported) => {
                    "names a kept solid, but its import holds no item with its id: measured from the stored geometry"
                        .to_string()
                }
                Some(Kept::Changed(fields)) => format!(
                    "has changed since its import ({}): its kept solid no longer counts, measured from the stored geometry",
                    fields.join(", ")
                ),
            };
            found.push(format!("{path}: {name} {id} {note}"));
        }
    }
    found
}
