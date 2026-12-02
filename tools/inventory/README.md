# bzf-inventory

The format's rule of where each amount of a building's inventory comes from, as a Rust library: for one item of a
building document and one material, which source a calculation takes its amount from, and whether the solid an
import kept for an item still counts. The text is the rule (`schema/bzf/1/building.json`, `installed` and each item's
`solid`; [README.md](../../README.md), "The inventory beyond layered items"). Where this library and the text differ,
the library is wrong: please report it, with the building document that shows it.

`bzf check` reports what this library finds, and Bauzertifikate's own programs ask it where their amounts come from,
so that the rule is written once. It depends on `serde_json` and on [`bzf-solids`](../solids/) (for the rule of an
extrusion's section, which a component's body must keep), reads documents as JSON values, and reads no files.

## What it answers

| Question | Function | Answer |
|---|---|---|
| What are the items of the inventory? | `items(building)`, `Inventory::items`, `Inventory::item(id)` | Every wall, slab, opening, element and component of each storey, each storey's `floor` build-up (by the storey's id), each part's roof plates, dormers, components, roof openings and dormers' openings, and the building's systems, with its `Kind`, storey and part |
| Which materials does item *i* hold? | `Inventory::materials(item)` | Its main materials as the building writes them: a component's own, the layers (and their parts) of the constructions it names, an element's one layer of its owner, a dormer's front, cheeks and roof; none for an opening or a system. The names to ask for are each one's name (unless `constituentsOnly`) and its constituents' names |
| Where does the amount of material *m* in item *i* come from? | `Inventory::amount(item, m)` | One `Amount`: `Delivered(entry)`, `Twice(entries)` (an error: none counts), `Geometry`, `Stated` (the source's `quantities`), `Ratio` (a constituent by its mass share times the item's own volume), `Fraction` (a share of no stated basis), `Modelled(components)` (reinforcement as components of kind `reinforcement`), `Open` (nothing in the building: the method assumes), `Elsewhere` (the item is its elements, or an element without a plate is its owner's layer) |
| Where does the reinforcement of item *i* come from, whatever its name? | `Inventory::reinforcement(item)` | The same `Amount`, for its reinforcement |
| Does the solid an import kept for item *i* count? | `Inventory::kept(item)` | `None` where it names none; else one `Kept`: `Valid`, or why not (`NoPlanState`, `NoImport`, `NotInImport`, `NotImported`, `Changed(fields)`) |
| How much is an opening as a whole, by its geometry? | `area(item)` | Its area, width × height in m² (in its wall's elevation, in the roof's plane), its count one; `None` for any other item and for an opening without a width and a height above zero (what the method assumes). An opening holds no material: it is counted by its product |
| Which items does each installed entry cover? | `Inventory::covers()` | Each entry with the ids it covers: those it names, their elements and components of kind `reinforcement`, and every component of a kind it names |
| What does a project's building say against itself about its inventory? | `contradictions(documents)` | The errors `bzf check` reports, one line each |
| What should a reader know of it without it being an error? | `notes(documents)` | The notes `bzf check` reports, one line each |
| How do the apps read a document holding conflicts? | `settled(document)` | The document with each conflict settled by the model's value where a re-import named it, else by the first |

An opening's area over-counts in two known ways, never under-counts. Its `width` and `height` are the box it cuts
from its wall (SOLIDS.md), so in practice the structural opening, larger than the window by its fitting joint; and a
curtain wall's field runs to the axes of its members, which are counted again as components, so a method takes a
dataset of the field's glazing alone and still counts the members' face share of glass twice.

It says where an amount comes from, not how much it is: the volumes are the solids'
([SOLIDS.md](../../SOLIDS.md), `bzf-solids`), the delivered and stated amounts are in the document.

## Use

```rust
use bzf_inventory::{Amount, Inventory};

// `documents`: a project's JSON documents under `Daten/`, by their paths there (`buildings/<id>.json`,
// `imports/<id>.json`, …). Only the imports are read besides the building, to judge kept solids.
let building = bzf_inventory::settled(documents["buildings/<id>.json"].clone());
let inventory = Inventory::new(&documents, &building);
for item in inventory.items() {
    match inventory.amount(item, "Stahlbeton C30/37") {
        Amount::Geometry => { /* measure it from the item's solids */ }
        Amount::Delivered(entry) => { /* the entry's total, counted once for all it covers */ }
        _ => {}
    }
}
```

A program outside this repository pins it by commit, beside `bzf-solids` at the same commit, so that both are one
copy of the format's rules:

```toml
bzf-inventory = { git = "https://github.com/bauzertifikate/bzf", rev = "<commit>" }
bzf-solids = { git = "https://github.com/bauzertifikate/bzf", rev = "<commit>" }
```

## Licence

Apache-2.0 OR MIT, as the other code in `tools/`.
