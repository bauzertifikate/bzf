# bzf-states

The format's rule of a building's states, as a Rust library: from a project's documents as they lie, the building as
it stands, the state after a roadmap's step, a roadmap's target and a variant's state, each either derived (the
building document with the changes applied) or not, and why. The text is the rule ([README.md](../../README.md),
"Changes over time" and "Variants"; `schema/bzf/1/roadmap.json` `$defs/change`, `variant.json`); the cases are in
[`vectors/states.json`](../../vectors/states.json). Where this library and the text differ, the library is wrong:
please report it, with the documents that show it.

`bzf check` tells a project's variants by it, and Bauzertifikate's own programs derive the states they calculate by
it, so that every program that calculates one state calculates the same building and the rule is written once. It
depends on `serde_json` only, reads documents as JSON values, and reads no files.

## What it answers

| Question | Function | Answer |
|---|---|---|
| What is the building of state *s*? | `derive(building, documents, s, reader)` | `Ok(Derived)`: the building document of the state (`building`), the state asked (`state`), the variants and steps applied in order (`chain`), the documents the state rests on, as a result names them among its `inputs` (`read`), and its `app` changes, not applied, in order, each with the variant or step it came from (`app`, `apps()`) |
| Why has state *s* no building? | the same | `Err(Broken { at, why })`: a change that does not apply, a base without a state, a reference left without its item, an id held twice, a document not valid, a building breaking its own rules (`at` names the change or document); `Err(Unknown { at, why })`: the reader cannot tell it (a newer op, an unknown status, another major version, a value or member its edition does not name); `Err(Closed { … })`: an adopted or dropped variant, a done or declined step, kept as the record |
| What is done with an id in a role? | `rule(kind, role, …)` | The state table: apply its changes, nothing (the building as it stands), closed, broken or unknown |
| What does a building hold that an edition of the schema does not name? | `Knowledge::unknown(building)` | One line per member or value of a closed set not named, with the item it lies in |

A state is judged after each variant of a base chain and after each planned step: anything the reader cannot tell
there makes it unknown, whatever else fails; else the first change that does not apply breaks it; else what the
state's building breaks that the building as it stands does not (`affects`, references, an id held twice, the rules
the reader checks). Where several reasons apply, the one named is the earliest change's, then the smallest id's.

## Use

```rust
use bzf_states::{derive, Error, Knowledge, Reader, State};

// `documents`: a project's JSON documents under `Daten/`, by their paths there (`buildings/<id>.json`,
// `variants/<id>.json`, `roadmaps/<id>.json`). `knows`: the reader's edition of building.json and common.json.
let knows = Knowledge::new(building_schema, common_schema);
// The building document's rules the reader checks, each breach one line (none: `Reader::plain()`).
let reader = Reader::new(Some(&knows), |building| my_checks(building));
match derive(building_id, &documents, &State::Variant(variant_id), &reader) {
    Ok(state) => { /* calculate state.building; name state.read among the result's inputs; apply or refuse state.apps() */ }
    Err(Error::Broken { at, why }) => { /* no figures: say why, and where */ }
    Err(Error::Unknown { .. }) => { /* no figures: this reader cannot tell the state */ }
    Err(Error::Closed { .. }) => { /* the record of what was chosen; the building as it stands is State::Current */ }
}
```

A program outside this repository pins it by commit, beside `bzf-solids` at the same commit:

```toml
bzf-states = { git = "https://github.com/bauzertifikate/bzf", rev = "<commit>" }
```
