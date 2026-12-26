# Changelog

## Unreleased

A window can lie below the ground. Many cellar windows stand behind a light well (Lichtschacht), which keeps the ground
off them. Until now a document could not say so, and such a window had the ground before it.

- `opening.lightWell` (building): an opening in a wall lies behind a light well; an object with the well's clear `width`
  and its `projection` from the wall where they are known, an empty one where they are not. The opening borders on
  outside air with its whole area, and the wall around it on the ground as before. An area dug away along a facade, or
  the stair down to a cellar door, is no light well: the ground lies lower there, and `terrain` says so.

Migration:

- Optional and additive: every document valid before stays valid. A writer that uses `lightWell` writes building `1.5`,
  and states the phases first where it raises a document of `1.3` or lower (0.6.0, "An absent phase").
- A reader that does not know `lightWell` keeps it and finds an opening below the ground, as before.

## 0.6.0 — 2026-12-22

The edition that prepares 1.0. A review of the whole format went into it: what a building document leaves open is now
said, a building can be described without a drawing, and what a program must do with what it does not know is written
down. The programs' version is 0.6.0.

### The edition in brief

- **One stable meaning changed**: an absent `phase` is "not stated", no longer `new`, from building `1.4` on. Older
  documents keep their meaning.
- **New** (all optional): a building of stated surfaces, areas and a volume; the construction of a roof as drawn;
  holes and voids in spaces; openings that are no rectangles; the calorific basis of an efficiency and of a price; a
  change that says which value it expects (`was`); a received file's `class`; `building` in results and issues.
- **Stricter in two places**: a space's `condition` and a `roof` name their `kind`, and a known kind has its known
  shape.
- **Written down**: which items count in which state, the order of a conflict's values, private names, what a share
  holds, what a calculation has to list.
- Document versions: building `1.4`, roadmap and result record `1.2`, variant, `project.json`,
  `received.json` and `versand.json` `1.1`. [VERSIONING.md](VERSIONING.md) has a table of all of them.

### An absent phase

An item without a `phase` was `new`, so an existing house written by a program that left the field out was read as a
building in planning. Now it is not stated: a reader takes the
item as standing and lists that as its reading. README, "One state", has a table of which items count when, and says that a storey or a
part of which nothing counts is not there either (a storey yet to be built, an extension taken down), `bzf-states`
the rule as a function (`counted`) and [`vectors/phases.json`](vectors/phases.json) thirteen cases.

Migration:

- A document of building `1.3` or lower is read as before: absent means `new`.
- A writer that raises a document to `1.4` writes `new` on each item without a phase, or the phase it knows to be
  right. A writer of new documents states a phase on every item; `bzf check` notes those without.
- A reader of an edition before 0.6 takes an item of a `1.4` document without a phase as `new`. That is why a writer
  states it.

### The building

- `part.surfaces`, `building.areas`, `building.heatedVolume`, `building.dimensions`: a building known by its areas and U-values and not by a
  drawing (README, "A building nobody has drawn"). New example:
  [`examples/reihenhaus-ohne-zeichnung/`](examples/reihenhaus-ohne-zeichnung/).
- `part.roofConstruction` and `roofSlope.construction`: what a roof as drawn is made of. The drawn roof is the outer
  surface, its rectangle includes the overhangs, and roof plates count before it.
- `space.holes` (an atrium, a room within a hall) and `space.openBelow` (a void: no floor area, its volume counts).
- `outline` on an opening, a roof opening and a dormer's opening: a round or slanted window, within its width × height.
- `space.use` is deprecated: the DIN 277 group is a classification (`de:din277:2021-08`). A writer may keep `use` with
  the same value for older readers. Goes with 1.0.
- `airtightness.classifications`: the category of DIN/TS 18599-2 where nothing was measured.
- Systems: `calorificBasis` of an `efficiency`; `scop` is the product's by EN 14825, and the plant's own
  Jahresarbeitszahl has a field, `seasonalPerformanceFactor`; from `1.4` on `count` multiplies every rating; names in `values` are
  `<vendor>:<name>`.
- `datasetRef.note`: what else to know of a dataset, in words.
- Said where it was open: `ground` absent is 0; a storey without spaces; an absent `condition`; a wall's `exterior`
  beside a neighbour, its placement when layers are added, curved walls; the normal of a plate and that its thickness is
  its layers'; the order of `element.layer`.

Migration: a plate whose thickness differs from its construction's layers by more than 0.5 mm, a `condition` or a
newer kind of `roof` without `kind`, and a known `kind` in another shape are errors now.

### Roadmaps, variants and results

- `was` on a `set`: the value the change expects to find. Where another is there the state is broken, so that a change
  is not applied to a building that has moved on. A layer can be named by its own id as the `target`.
- `calorificBasis` on energy prices and on targets.
- A variant over another is adopted only once its base is part of the building.
- A result names its `building`, which it must where its inputs hold several, and each state once.

### Projects and sharing

- `received.json` and `versand.json` have a `schema`; without it they are `1.0`. A received file has a `class`.
- `bzf pack --share` leaves out what may not be passed on, files that are not of the class `building` (a contract and a
  bill are `commercial` unless their entry says otherwise), files listed outside the three folders for them, and
  photos unless `--photos` says otherwise. An entry or a consent in conflict lets nothing through. `--consent <id>` limits the share to what a consent covers. In the library,
  `share` takes these as `Sharing`.
- `needsEdition` in the root names the lowest specification edition a reader has to know. `needs`, an app's version, is
  deprecated and keeps its meaning.
- A conflict's values have one order (HASHES.md), so that two programs merging the same changes write the same
  document. The merge of a writer that ordered them otherwise gives another hash.
- Private names, `<vendor>:<name>`, never clash with the format, and a private member makes no variant or step unknown
  to other programs.
- Ids are written in lower case and compared as written; a project's north is grid north with a `crs`, else true
  north; periods and consents include their last day.

### Programs

- An opening's area (`bzf-inventory`) is its outline's where it has one.
- `bzf check` also reports a plate that disagrees with its layers, surfaces beside a geometry, an opening's outline or
  a space's hole that does not fit, a reference to an item of another kind and a result that does not say which
  building it is of; it notes items without a phase, and where they alone make a
  building in planning stand, members and values the edition does not name, and changes through a
  list without `was`. A DIN 277 classification is no error any more, only one that differs from `use`.
- A wall's kept solid no longer counts once the roof that reaches below its top has changed.
- The examples say the phase of every item. Haus am Hang: the hydraulic balancing is a change every reader can apply
  (`balancing`) instead of an `app` change, its insulated walls keep their structure in place, its roof's layers add up
  to its plates; its results, issues and signature follow, `examples/Haus am Hang.bzf` packed again.
- Every example is checked against the schemas of 0.5.0 too: a reader of 0.5 reads what this edition writes.

Not in this edition: published names for `values`, a host other than a roof plate for a roof opening, and a standard
way to name another result's record by hash.

## 0.5.0 — 2026-12-18

One addition to the building document; the programs' version is 0.5.0. A system can lie on a roof as drawn. Until now `system.on` could name only a roof plate or a wall, and a part whose
roof is drawn (`roof`: a shape, free planes or faces) has no plates, so a PV array or collectors on such a roof had
nothing to name.

- `part.roofSlopes` (building): the slopes of the roof as drawn, each `{id, plane}`, with the plane through three
  integer points in the building's frame like a plate's. The writer that draws the roof writes them, one for each
  plane a storey of the part has its roof in, and keeps them in step with the roof. A slope keeps its id while it
  faces the same way in plan and keeps its place among the slopes facing that way, whatever its pitch, heights or the
  house's place and north. Where it no longer exists (the ridge turned, the planes facing that way became more or
  fewer, the roof taken away or replaced by plates), it goes with its id, and the id is never given to another slope.
  The list's order is the writer's; others keep it as it came.
- `system.on` may name a slope; its orientation and tilt are the slope's upward normal's, as for a plate.

Migration:

- Optional and additive: every document valid before stays valid. A writer that uses `roofSlopes` writes building
  `1.3`.
- A reader that does not know `roofSlopes` keeps it as it came, and finds no plate or wall for an `on` that names a
  slope. VERSIONING.md asks it to report that system where it changes what it works out, rather than guess its
  orientation.

## 0.4.1 — 2026-12-06

Examples only: no schema, no program and no rule changed. The schemas are identical to 0.4.0's, so a reader of
0.4.0 reads 0.4.1 unchanged, and a document valid under one is valid under the other. The programs' version is
0.4.1. The examples now give an energy balance what a house of
their kind would give it, so that a method that calculates them (DIN/TS 18599 from the documents) is not led astray.

- Haus am Hang (`examples/haus-am-hang`): its top ceiling was 16 cm of bare concrete under an uninsulated attic
  (U 3.7) and the house had 6.3 m² of windows on 137 m², so that a balance came to about three times its gas bills.
  Now the house is one of 1968 improved in part: 36.5 cm walls of lightweight perforated brick (U 0.87), twelve
  windows (20.3 m²) replaced in 2005 (U 1.3), the top ceiling plastered, with 10 cm of mineral wool and boards laid on
  it in 2005 (U 0.34), a ground slab with its floor (U 0.77), the attic stated as an unheated storey of one drawn space
  under the uninsulated roof (so that a method need not guess it), the hot-water pipes without circulation, the
  radiators in front of the walls; building `1.2`. The roadmap's first step is now the windows and the top ceiling of
  2005, its second takes the ceiling to 24 cm (its build-up written from the underside up), its third the walls of
  36.5 cm. The result records, the issues, `examples/bzf-epbd/haus-am-hang.json` and the expected solids follow; the
  certificate's record was signed again with a new key of the same made-up signer. Their figures stay illustrative:
  class G on the certificate (GEG, A_N), class H by the made-up service (GModG 2027, net floor area), about 1.6 times
  the gas the consumption document bills, as a demand for such a house usually is. `examples/Haus am Hang.bzf` packed
  again.
- Anbau mit Gaube (`examples/anbau-mit-gaube`): its heating, a gas condensing boiler of 2012 with a hot-water store, a
  heating circuit and radiators.
- Büro am Kanal (`examples/buero-am-kanal`): the window's U-value that the merge of Index b left as a conflict is
  settled, by the manufacturer's declaration (0.9), so that the building can be calculated; the import's outcome
  still records the conflict, and the life-cycle result names the building by its new hash. The building as the merge
  left it, conflict and all, is now `examples/conflicts/buero-am-kanal-index-b.json`, checked against the project's.
- Werkstatt am Bach (`examples/werkstatt-am-bach`): a README says what it is for (solids and a life-cycle assessment)
  and that it is no example for an energy balance.
- The EPBD dataset examples (`examples/bzf-epbd`) written again by the kernel's bz-epbd (1.10.0): Haus am Hang's now
  states `lowTemperatureHeating: false` (read from the heating's circuit and radiators, no longer left open by the
  new hot-water pipes, which state no flow temperature); `every-field.json` follows the fixed house (its hot-water
  pipes, the certificate's and the roadmap's figures, the first step's windows and top ceiling of 2005).

## 0.4.0 — 2026-12-05

The edition in which one building document feeds both an energy balance and a life-cycle assessment. It brings the
facts an energy model needs (consumption bills, layers of several materials, a construction's documented U, a heating
plant, the facts a balance by zones takes from a non-residential building, halls and their heaters, shafts); results
beside the model that say what they are and what they rest on (the energy a balance delivers, its generation and its
reference building, QNG's modified reference building, a result's status and how each assumption came to be); the
inventory a life-cycle assessment counts (components, curtain walls, a material's constituents, amounts as
installed, building services), with stages, variants, imports of a source model and the way back into it; the rule
of deriving a state as a library of its own; and a reference implementation of the solids. Every addition is
optional and a draft until specification 1.0, marked as such where it lies in a stable schema. Documents that were
valid under 0.3.0 stay valid and mean what they meant, but for the few under "Migration" in "The edition in brief",
which no writer is known to have written.

### The edition in brief

- Draft changes. New draft schemas: `variant.json` (a variant of a building) and `item-values.json` (a table of
  values per item beside a result record). Additions to the draft schemas `building.json`, `plan-state.json`,
  `plan-import.json`, `roadmap.json`, `costs.json`, `consumption.json` and `result.json`. Additions to the stable
  `common.json` (`layer.parts`, `air`, `airOpenings`, `material.mu`, `constituents`, `source`, `money.source`,
  `construction.uValue`, `classification`, `evidence`, `conflict.model` and the rest named in the sections below) and
  `revision.json` (`appliedVariants`, `settledOrphans`), each marked "Draft until spec 1.0." at the start of its
  description. `common.json` now writes out the order of a construction's layers, a slab's from its underside up,
  where it said only "outside to inside" before.
- Affected document versions. A writer that uses an addition writes the next minor version of the document's
  `schema`: building `1.2`; plan state, plan import, roadmap, costs, consumption and result record `1.1`. A variant
  and a table of values per item are `1.0`. Every other document stays `1.0`, the store format `bzf/1`, the project
  file's schema unchanged, and the EPBD proposal stays `bzf-epbd/0.1`.
- Migration. Nothing the release of 0.3.0 typed was taken out (`tools/check/tests/released.rs`, `REMOVED` empty), and
  nothing is migrated on opening. A writer does differently only this, each in its section below: a change of the op
  `app` names its `app` and has an object `change`; a drawn or bounded space carries no `area`; a slab's layers are
  written from its underside up, their ids kept; a field of one of the names this edition types newly (listed under
  "The inventory beyond layered items" and "Facts for a balance by zones") has the shape it gives; a variant or a
  state that a reader of a draft of 0.4 took for open may be broken by the rule of deriving a state. A reader of
  0.3.0 validates and keeps every document that uses the additions, and reads what it knows as before.
- Newly supported. In the `bzf` program and its libraries: `bzf solids` and the library `bzf-solids`, the inventory's
  rule (`bzf-inventory`), the derivation of a state (`bzf-states`), the checks of imports, variants, the way back,
  facts that say against themselves what their schema cannot catch, and result records an implementation writes
  (`BZF_DOCUMENTS/result/`). New example projects: `buero-am-kanal`, `buero-am-markt`, `buero-im-angebot`,
  `anbau-mit-gaube`, `werkstatthalle-am-bach` and `logistikhalle`; `examples/Haus am Hang.bzf` packed again. The
  programs' version is 0.4.0.
- The released names are guarded against this edition from now: its schemas are kept unchanged in
  `tools/check/tests/edition-0.4.0/`. `tools/check/tests/edition-0.3.0/` stays, for the check that a reader of 0.3.0
  reads what this edition writes.

### A space that is a shaft (draft)

- `building.json` space `shaft`: that the space is a shaft, a vertical void through the storeys, and which:
  `installation` (the building's services: pipes, ducts, cables, flues) or `lift`. A shaft through several storeys is
  a space on each, its clear cross-section as the space's outline or, stated, its `area`. Its DIN 277 group stays
  `use` (an installation shaft's is usually TF, a lift shaft's VF). How a method counts it (DIN 277:2021-08 §§6.1 to
  6.3: a clear cross-section over 1 m² in the net room area on each storey, else in the construction area; an opening
  through a slab over or under it is the shaft, not an air space) is the method's. So a method finds a shaft without
  reading the space's name; one that still reads a name lists that as its reading.
- Optional; a newer kind is kept. A writer that uses it writes building `1.2`, as for the other additions of 0.4.
  Every document valid before stays valid and means what it meant; a reader of 0.3.0 keeps the field and reads the
  space as before. README, MAPPINGS (with IFC, whose `IfcSpaceTypeEnum` has no shaft) and the check's tests say the
  same.

### QNG's modified reference building of a non-residential building (draft)

- `result.json` `qngNwReference`: the reference building QNG's benchmark for a non-residential building rests on
  (QNG Anhang 3.2.1.2 §2.2.1: the reference building the rules have, its heat from natural gas, each zone conditioned
  as Tabelle 12 says, no photovoltaics), per state, one entry at most for each: its `edition`; the final energy it
  takes in (`delivered`, entries as the record's own `delivered`, in kWh for the whole building, month by month),
  before the benchmark's reduction factor, which the life-cycle assessment applies; what was done to each zone
  (`zones`: its `zone`, its `profile` of DIN/TS 18599-10:2025-10, whether Tabelle 12 `shown` its use, whether it is
  `cooled`, its `ventilation` `none`, `half`, `full` or `unchanged`); and its `assumptions`, written as the record's
  are. Like `delivered`, never part of the model; a life-cycle assessment of the same state that takes it names the
  record by its hash.
- Optional; a writer that uses it writes result record `1.1`, as for the other additions to the record. Every record
  valid before stays valid and means what it meant; a reader of 0.3.0 keeps the member and does not show it. README
  ("Results beside the model"), MAPPINGS and the check's tests say the same.

### Halls: the hall heater as a system and a hall's own emitters (drafts)

- `building.json` system `kind` `hallHeater`: a decentral heater standing in the hall it heats, a room over 4 m, that
  makes the heat and gives it off in one unit without a water network (DIN/TS 18599-5 6.5.5.6). Its `type` `warmAir`
  (a direct-fired warm-air heater), `darkRadiator`, `luminousRadiator` (with a flue and its flue-gas heat exchanger) or
  `luminousIndirect` (venting through the hall air, DIN EN 13410 type A); its `carrier`; one unit's `output` and their
  `count` (one system for the alike units of one hall); what it heats by `serves`. It feeds nothing.
- New members of `system`, each read on the kinds and types its text names (`bzf check` notes it elsewhere, never an
  error): `condensing` and `modulating` (a hall heater's, Tabelle 59); `fan` (`axial`, `radial`, a warm-air heater's);
  `airCirculation` (`none`, `twoPoint`, `pi`: ceiling fans and their control; not a hot-water distribution's
  `circulation`), `outlet` (`horizontal`, `top`) and `lowOutlet` (a warm-air heater's or air heaters'); `grade`
  (`standard`, `improved` for a dark or luminous radiator; `simple`, `standard`, `improved` for ceiling radiant panels)
  and a radiator's `radiationFactor` (its maker's RF, 0 to 1); `motor` (`asynchronous`, `ec`, air heaters') and
  `wallDistance` (ceiling radiant panels'). A newer value of each closed vocabulary is kept.
- Emitters of `type` `airHeater` (water-fed air heaters) and `ceilingRadiantPanel` (ceiling radiant panels, DIN EN
  14037): a hall's own emitters on a heating water network, fed by the plant's distribution, serving the hall's spaces.
- `output` and `count` say what they mean for a hall heater (one unit's rating; how many alike).
- Two examples: `examples/werkstatthalle-am-bach/` (a workshop hall, profile 23, under a monopitch roof, water-fed air
  heaters on a gas boiler, the master's office drawn within the hall under a ceiling of its own) and
  `examples/logistikhalle/` (a warehouse, profile 43, under a flat roof, gas dark radiators), each with a README naming
  the zones, areas and clear heights a balance is expected to form. README ("Facts for a balance by zones"), MAPPINGS
  and the check's tests say the same.
- Every document valid before stays valid and means what it meant. A reader of 0.3.0 keeps the new kind and members
  as values it does not know; the examples are valid under 0.3.0's schemas.

### The energy a balance delivers, before the building's own generation (drafts)

- `result.json` `delivered`: the final energy the building takes in across its boundary for its services, per state,
  in kWh for the whole building, month by month (`months`, January to December, February of 28 days) and over the
  year (`year`, their sum), before any of it is met by electricity the building generates itself and before a credit
  for that electricity (§ 23 GEG); the users' electricity is not in it. Each entry names its `system` (null where the
  program names none), `carrier`, `service`, `part` of the chain (`generator`, `auxiliary`, `fans`, `heaters`,
  `lighting`) and `technology` (`condensing`, `lowTemperature`, `standard`, `heatPump`, `directElectric`,
  `storageElectric`, `stove`, `pellet`, `woodChips`, `districtHeatingStation` (the name of its system kind, also for
  district steam), `chp`, `solarThermalAuxiliary`, `other`), and
  for a fuel its `calorificBasis` (`gross` or `net`, as in `consumption.json`) and `hsHi`, the ratio of its gross to
  its net calorific value as the balance took it.
- `result.json` `generation`: each photovoltaic system's net AC yield per state, month by month and over the year,
  with its `peak`, a `mean` rated power where the balance took another than 0.9 × `peak`, its `battery` as the balance
  took it (`usable`, `efficiency`, `depthOfDischarge`) and a `limit` where the method could not work out the battery's
  effect. Self-use is not stated: it depends on the demand a calculation adds. `dayDemand`: the parts of the
  building's electricity a calculation of the self-use moves into or out of the hours of daylight, as the balance has
  them (DIN/TS 18599-9 eq. 77, 80–85: the instantaneous water heaters' electricity with the share `instantaneousFactor`
  that leaves the day's and the year's demand; a heat pump's and electric stores' that follow the PV, with their
  factors), so that the calculation applies them as the balance does; absent where none applies.
- `result.json` `reference`: the building's and its reference building's non-renewable primary energy per state
  (`qp`, `qpReference`, kWh/(m²·a)), where the rules have a reference building for it; where the program refused to
  work it out, `refused` in their place, with its `reason` and the `input` it names, never to be read as rules without
  a reference building. An entry has either the two figures or the refusal. `qpReferenceHighest`: the reference
  building's with the program's readings (where the rules say nothing) at their other end, for a check where a higher
  reference is the less favourable reading (QNG's band); `qpReference` takes them at the end with the lowest figure,
  for the rules' own checks; the two are equal where no reading moves it.
- The record's text says that this energy is never part of the model, and that a calculation of the same state (a
  life-cycle assessment's operational energy) may take it, naming the record it took it from by its hash.
- All optional; a writer that uses one writes result record `1.1`. Every record valid before stays valid and means
  what it meant; a reader of 0.3.0 keeps the new members and does not show them.
- Haus am Hang: the made-up service's record (`Ergebnisse/Beispieldienst/Bedarfsausweis/ergebnis.json`) states the
  delivered energy of its gas boiler and its auxiliaries for heating and hot water; illustrative, adding up to its
  final energy; and, as `reference`, that the service refused the residential reference building of GModG 2027
  Anlage 1. `examples/Haus am Hang.bzf` packed again. README ("Results beside the model") and MAPPINGS say the
  same.
- The check holds result records an implementation writes under `BZF_DOCUMENTS/result/` against the schema, as it
  holds its buildings and projects.

### What a result is, and how each assumption came to be (drafts)

- `result.json`: `status`, what the record is: `calculated`, a result as it may be issued, every value stated in the
  documents, the method's own value where they state none, or the less favourable end of one of its rules, each value
  the documents do not state among the assumptions; `provisional`, values answered only for the time being while
  questions are open, never issued as it stands. `tags`, what the program's calculation rests on by the program's own
  ids (the rules, the methods' editions, the climate, the scope it covers and its status, `status:pilot` for one not
  yet validated); a tag that says the program is not validated says the result is not for issuing, whatever `status`
  says. `deviations`, where the program takes a value from elsewhere than those editions, by its ids. An assumption's
  `kind` (`stated`, `default`, `conservative`, `reading`) and `field`, the member of its `item` (of the building where
  there is none) the value stands for. The assumptions' text says that a reader may point with `item` and `field` to
  where the missing or stated value goes and still takes no value from the list. An assumption's `input`, the
  program's own name for the input of its calculation the value went into, one assumption per input. An assumption
  names one item; a value assumed alike for several items is one assumption per item. `status` asks a `kind` for
  each unstated value where the writer knows it: a method's own standard conditions may stand without one. All
  optional; a writer that uses one writes result record `1.1`.
- Every record valid before stays valid and means what it meant. A reader of 0.3.0 keeps the new members; it does not
  show them.
- Haus am Hang (`examples/haus-am-hang`): a third result record, by a made-up service
  (`Ergebnisse/Beispieldienst/Bedarfsausweis/ergebnis.json`), that uses them: `calculated`, a program's tags and one
  deviation, the roof's U-value at the less favourable end of its kind's values (its layer has no λ; `field`
  `construction`, where a stated value would go), the rooms read
  from the walls of each storey, the thermal bridges at the method's value. Its figures are illustrative.
  `examples/Haus am Hang.bzf` packed again. README ("Results beside the model") and MAPPINGS say the same.

### The facts of a heating plant and a construction's documented U (draft)

- `common.json` `construction.uValue`, W/(m²·K), optional: the construction's thermal transmittance as a whole as a
  document states it (a data sheet, an earlier proof), for a reader that cannot work it out from the layers. A reader
  that can work the U-value out from complete layers (every layer with its conductivity, its `parts` or `air`; DIN EN
  ISO 6946) takes the layers. Its proof is in the construction's `evidence` (`/uValue`), as for any value. Checked as
  the other transmittances are (above zero).
- `common.json` `classification`: the known scheme `de:bek2020`, a construction's row of Tabelle 2 of the
  Bekanntmachung der Regeln zur Datenaufnahme und Datenverwendung im Wohngebäudebestand (BAnz AT 04.12.2020 B1), by
  the row's name: `dach_massiv`, `dach_holz`, `decke_massiv`, `decke_holzbalken`, `wand_zweischalig_ohne_daemmung`,
  `wand_zweischalig_mit_daemmung`, `wand_vollziegel_bis_20cm`, `wand_vollziegel_20_30cm`,
  `wand_vollziegel_ueber_30cm`, `wand_hochlochziegel`, `wand_sonstige_massiv_bis_20cm`, `wand_sonstige_ueber_20cm`,
  `wand_holz_gedaemmt`, `wand_fachwerk_lehm`, `wand_fachwerk_ziegel`, `wand_holz_sonstige`, `kellerdecke_stahlbeton`,
  `kellerdecke_holzbalken`, `kellerdecke_ziegel`, `boden_stahlbeton`, `boden_ziegel_holz`, `boden_holz_hohlraum`.
  It states what the construction is, as recorded on site, never a U-value; a method that takes the table's value by
  the building's year says so. `construction.classifications` lists the names; `bzf check` notes a name not among
  them, never an error.
- `building.json` on a distribution: `balancing` (`none`, `staticPerRadiator`, `staticPerRadiatorAndGroup`,
  `staticPerRadiatorDynamicPerGroup`, `dynamicPerRadiator`), `pumpControl` (`uncontrolled`, `constantPressure`,
  `variablePressure`) and `circulation` (a boolean, read on a distribution serving `hotWater`).
- `building.json` on emitters: `roomTemperatureControl` `{kind, certified}` (`kind` `uncontrolled`, `leadRoom`,
  `twoPoint`, `twoPointHysteresis`, `pController`, `piController`, `piControllerOptimised`; `certified` a boolean)
  and `radiatorPlacement` (`opaqueWall`, `glass`, `glassProtected`, `innerWall`).
- `building.json` on a heat generator (a boiler, a heat pump, a district heating station, an electric heater, a stove,
  a CHP unit): `sharing` (`sequence`, `parallel`, `bivalent`, `hybrid`, `powerShares`; the generators of one plant
  state the same value) and `switchingOrder` (an integer from 1, the generator's place in the switching order; not
  `stage`, which names the stage of the work in `plan-state.json` and `result.json`).
- `building.json` `system.type`: the known values the readers of a heating plant take now named: an electric heater
  `central` and `airHeating`, a ventilation unit `supply`. Any other value is kept as before.
- `common.json` `construction.classifications`: each `de:bek2020` name with the component it is for and what it is,
  the table's own wording deciding where they differ.
- Each is optional, and a newer value of each closed vocabulary is kept. A fact of a heating plant on a kind of system
  it does not belong to is a note of `bzf check`, never an error. MAPPINGS names the clause of DIN/TS 18599-5 and -8,
  Bek. 2020 and DIN EN ISO 6946 that takes each; README says the same.
- Every document valid before stays valid and means what it meant. A reader that does not know the fields (0.3.0, or
  0.4 before them) keeps them and reads the construction by its layers and the systems as before.

### Deriving a state, one rule and one library (draft)

- README, new "Deriving a state", for a roadmap's steps and variants alike, and the library `bzf-states` in
  [`tools/states`](tools/states/) that is this rule (`serde_json` only; its [README](tools/states/README.md) says
  what it answers). `bzf check` tells a project's variants by it; its own reader of variants, which tracked ids only,
  is gone, and so is `project::states` (the roadmap's states are told by the library too).
- `field` of a `set` may be a JSON pointer within the item (draft); an `id` is never set, at any depth; one change
  never brings one id twice, nor an id the state holds elsewhere; `remove` takes what the item holds; a member of a
  change its op does not name never changes what the op does; `null` takes a field out.
- A state is broken where it leaves a reference without its item that the building as it stands does not (every id
  field of `building.json`, not only `of` and `host`), where an id is held twice, and where its building breaks the
  building document's own rules (its schema, the errors `bzf check` reports of a building). A change of a planned
  step that does not apply breaks that step's state and every later one; it was skipped before. A building, variant
  or roadmap of another major version, or a variant or roadmap whose members the derivation reads are not as its
  schema says, has no state; a change that leaves a value or member the reader's edition does not name leaves the
  state unknown, and what a reader cannot tell comes before what breaks.
- What a state rests on, a result's `inputs` for it: the documents the derivation read, up to and including an
  adopted variant, not what lies under it (`result.json` `inputs`, README "Variants" rule 1). `bzf check` asked for
  the roadmap under an adopted variant before.
- `roadmap.json` `$defs/change`: a reader that takes the figures depending on an app's changes from a result of a
  program that applied them may derive the state otherwise.
- `vectors/states.json`: the roadmap cases have a building; new `variants` with 34 cases (74 states) over one building:
  the rows of the variant's states, a base chain, references, removals, pointers, ids, documents of the wrong shape,
  values a reader does not know, roadmap steps.
- What moves: no example's check (every example's `bzf check` output is byte for byte as before). A variant or a
  state over a step that was "open" for a value or structure the old reader did not look at is now broken (a removed
  storey's wall set, a construction or space removed while named, a pointer to no place, a value the schema does not
  allow, an id set or brought twice, an add of a held id in a step), and the notes name the change and the document.

### An element without a plate beside plated ones

- `building.json` `installed`: where only some elements of an item carry plates, the item is still its plates (as
  SOLIDS.md makes its solids), and an element of it without a plate has no source: its amount is what the method
  assumes, and `bzf check` notes the item and the element. `bzf-inventory` had called that element's amount
  `Elsewhere`, its owner's layer, which nothing counted. Items whose elements all carry plates, or none, are as before.

### No geometry from an extrusion of no valid section

- `building.json` `installed`: a component whose extrusion's profile is no simple ring, or whose holes do not lie apart
  inside it, is an error (as before) and has no geometry: a quantity its source states gives its amount (`Stated`),
  else the method assumes (`Open`), as for a component without a body. `bzf-inventory` said `Geometry` for it while
  SOLIDS.md gives it no solid. A stated ratio in it needs that stated volume, else it is `Open` too. The check of the section is one function, used by both.

### Two deliveries of reinforcement, whatever their names

- `building.json` `installed`: two entries of the role `reinforcement` covering one item are an error, as two entries
  of one material are, whatever their names; a calculation counts neither. `bzf check` now reports it
  (`bzf-inventory`'s `contradictions` asks `Inventory::reinforcement`, which already said neither counts); before,
  the document passed while its reinforcement counted for nothing. A document with such entries is now in error.

### An opening counted by its area (draft)

- `building.json` `installed`, the rule of where an amount comes from: an opening, in a wall, a roof or a dormer's
  wall, holds no material of the building and is counted as a whole, by its product; its amount by geometry is its
  area, `width` × `height` in m² in its wall's elevation or the roof's plane, and its count, one. Never its kept
  solid, which is what it takes out of its wall. Without a width and a height above zero it has none, and is what the
  method assumes. A curtain wall's field runs to its members' axes and its members are components counted as such, so
  a method takes a dataset of the field's glazing alone. An entry covering an opening covers the material it names in
  it, as in any item, and does not replace its area. Until now the rule gave an opening no amount.
- Roof openings and dormers' openings are items of the inventory: an installed entry may cover them (`covers.items`),
  where it was an error before. `bzf-inventory`: `area`, and `Kind::RoofOpening` and `Kind::DormerOpening`.
- A reader rule: no document changes, every document valid before stays valid and means what it meant.

### The inventory's rule as a library of its own

- New library `bzf-inventory` in [`tools/inventory`](tools/inventory/): where an amount of a material in an item
  comes from, whether an item's kept solid counts, which items an installed entry covers, and what a building says
  against itself about its inventory, each one function, as `bzf check` has used them since 0.4. It is the code of
  `bzf::inventory` moved unchanged, with `settled` (a document holding conflicts as the apps read it) and the tests
  of the rule; `bzf::inventory` and `bzf::schemas::settled` are the same items, re-exported. It depends on
  `serde_json` and `bzf-solids` only, so that a program can pin it by commit without the `bzf` program's archive,
  signature and schema code. Its [README](tools/inventory/README.md) says what each function answers.
- `Inventory::materials`, public: the main materials an item holds, as the rule reads them (an element's one layer of
  its owner, a dormer's three constructions), so that a program asks the source of each without reading the
  building's constructions a second way.
- `bzf check` reports exactly what it did. No schema, rule or example changes.

### The two offices' levels as the format defines them

- `examples/buero-am-markt` and `examples/buero-im-angebot` took a storey's `level` for its finished floor and put
  each storey's screed and insulation into the slab under it. The format says a level is the top of the structural
  slab and the floor build-up is the storey's `floor`. Both now say so: each storey's level is the top of its
  structural slab (the office −0.18 m and 3.21 m, the bid −0.20 m and 3.44 m), its `floor` names a new construction
  with the layers taken out of the slab below (the office 0.18 m and 0.09 m, the bid 0.20 m and 0.06 m), the slabs'
  tops and the part's `ground` follow, the heights run from level to level (3.39 m; 3.64 m and 3.56 m), and each
  opening's `sill` is raised by its storey's build-up, so every window and door stays where it was. The finished
  floors, the ceilings and the roofs stay where they were.
- Unchanged: the zones, the rooms and their areas, and the clear heights (the office 2.99 m and 2.83 m as its README
  states; the bid 3.22 m and 3.10 m, which its README now states too). The READMEs say how the clear height follows
  from level, floor build-up and slab. What changes for a method: a storey reaches from structural slab to structural
  slab, so the envelope's walls are taller by the ground floor's build-up, and the ground slab's U-value from its own
  construction leaves out the floor build-up on it, which a method takes from the storey's `floor`.

### The glazing's own U-value (draft)

- `building.json`: `glazingUValue` on an opening, a roof opening and a dormer's opening, W/(m²·K), optional: the
  glazing's own thermal transmittance U_g, the glass's value in the middle of the pane (EN 673), without the frame
  and the glass edge. It is never read in place of `uValue`, which stays the opening's value as a whole, frame
  included. A method may work that value out from it with the frame's value and the glass edge's ψ by its own rules
  (EN ISO 10077-1, for a curtain wall's field EN ISO 12631), and says so. Checked as the other transmittances are
  (above zero); no other rule. `wall.facade` says that a pane's own value is the field's `glazingUValue`, never its
  `uValue`. A model often states only this value (a curtain wall's glass panel, a window's glazing set), which a
  reader so far could only drop or note.
- Every document valid before stays valid and means what it meant. A reader that does not know the field (0.3.0, or
  0.4 before it) keeps it and reads the opening by its `uValue` as before; since the field never stands in for
  `uValue`, nothing such a reader works out changes. The format has no field for the frame's own value U_f, the
  frame's share or the glass edge's ψ; `frame` names the frame's material only.
- The office (`examples/buero-am-kanal`): its three curtain-wall fields state U_g 0.7 beside their U_cw 1.3, which
  stays. The life-cycle result names the building by its new hash; its figures are unchanged. MAPPINGS (a row, and
  the IFC properties a reader takes for it) and README say the same.

### A curtain wall's fields at its edge (draft)

- `building.json` `wall.facade`: a field at a curtain wall's edge runs to the edge, not to the axis of the perimeter
  mullion or transom, where no field or spandrel lies beyond it; a perimeter member then lies in that field. So the
  fields and spandrels tile the wall, and the frame at the edge counts into the field's U_cw (EN ISO 12631 takes the
  curtain wall's area to its boundary). README and MAPPINGS say the same. The meaning of `facade` and of every other
  field is unchanged; a document stays valid.
- The office (`examples/buero-am-kanal`): its three fields in the roof pavilion run to the wall's edges. The first
  starts at 0 (was 25), the last ends at the wall's end, both 2 675 wide (were 2 650), and all three reach the wall's
  top at 6 500 above the upper transom (height 2 425, was 2 390): 19.40 m² of fields (were 19.00), 4.60 m² of
  spandrel (were 5.00). The same in both plan imports (Index a's first opening, `Feld 1–2`, starts at 0 and is
  5 325 wide). Worked out again from the building: the spandrel's row in the table of values (A1 to A3 460.5 kg
  CO₂-eq, was 500.2; 70.4 kg, was 76.5); the fields' rows are unchanged, since their panes are the same
  (2.60 × 2.34 m, the assumption now says so); the figures 396.1 kg CO₂-eq/m² for the building as it stands (was
  396.3), and the variants', which change only slabs and walls, lowered by the same 39.7 kg CO₂-eq over 247.9 m²
  (359.8 and 369.6, were 360.0 and 369.8); the record names the building, the import and the table by their new
  hashes. Expected solids (`examples/solids/buero-am-kanal.json`): the curtain wall's solids, now only its spandrel
  band below the fields, and its three openings, as the check's volumes worked out by hand say.

### Facts, stages, variants and the way back into the source model (drafts)

Additions that let one building document feed a DIN/TS 18599 energy balance and a life-cycle assessment from the same
facts, say what a delivery of a source model is for, compare variants, and carry a result's values back into the
source model. All are optional: every document valid under 0.3.0 stays valid and means what it meant, and a reader
of 0.3.0 validates and keeps documents that use them. All are drafts until specification 1.0. Those in the stable
`common.json` say so at the start of their description ("Draft until spec 1.0.", as `revision.json` does); so do the
earlier unreleased additions there (`layer.parts`, `air`, `airOpenings`, `material.mu`, `money.source`), and the
new `revision.json` `appliedVariants`.

Facts:

- `common.json` `$defs/datasetRef`: a dataset of environmental data, named so that a calculation can be reproduced
  from it: `database` (`de:oekobaudat`, `de:qng-rechenwerte`, `ibu`, `epd-norge`, `eco-platform`, `ec3`, or any
  other; a database a national authority runs carries its country, a programme operator stays bare), exactly one of
  `uuid` and `code` (both text, never numbers), `version`, `release`, `standard`, `unit` and `amount` (what it is
  declared for), `url` and `file` (the received file it came as).
- `common.json` `product.declarations`: the product's own declarations (EPDs and others), each a `datasetRef`. They
  are facts of the product; which dataset a calculation takes for an item is that calculation's choice and is never
  stored in the building document. `product.epd` stays, read as an untyped reference.
- `common.json` `layer.id`: a layer's id, the stable target for what is kept about the layer elsewhere (a life-cycle
  assessment's dataset for it). A writer of 0.4 SHOULD give one to every layer and keeps it while the layer stays,
  also when it inserts, removes or reorders other layers. Like every id it is given to nothing else. Where an
  element names a layer, its index still counts.
- `common.json` `construction.source`: a construction read from a source model's type holds the type's ids in
  `source.ids` and its name in `source.texts`.
- `common.json` `$defs/evidence` and `$defs/evidenceKind`, and `evidence` on every item of a building document and on
  a construction: what proves values of the item, `{fields, kind, file, note}`, the fields as JSON Pointers into the
  item. Kinds: `model`, `document`, `delivered`, `measured`, `product`, `statement`, or a newer one. A value that is
  proposed or assumed never enters a building document: the program that proposed it keeps it until a person
  confirms it.
- `common.json` `$defs/classification`, and `classifications` on every item of a building document and on a
  construction: a class the source or the planner states, `{scheme, value}`, the shape of `identifier`. Known
  schemes: `de:din276` (a cost group), `de:din18599-10` (a use profile, on a space), `de:bwz` (the
  Bauwerkszuordnung), each with the edition of its vocabulary after a further colon. For `de:din18599-10` the edition
  is required (`de:din18599-10:2025-10`): the editions number the profiles differently, and a reader that finds none
  takes no profile from it. For the others it SHOULD be written. A class a method works out is never stored. A space's
  DIN 277 use stays its `use` and is not written again as a classification.
- `building.json` the stated space: a space with neither outline nor seed, with its net floor area (`area`, m²) and
  its uses, as a room programme gives the rooms before they are drawn; with `within`, inside a drawn or bounded
  space of the same storey, whose area holds it. How a calculation takes it is a reading of its method, stated with
  its results.

Stages, variants and the way back:

- `plan-state.json`: `stage`, what a delivery is for (`concept`, `permit`, `tender`, `bid`, `design`,
  `construction`, `asBuilt`, or a national stage with its country, `de:hoai-lph-5`), and `model`, the source model
  it is a version of (`scheme`, the model's own `project` id such as an IFC project's GlobalId, `application`). A
  stage is not a `phase`. A model's ids are scoped by the model: ids from a source are compared only within one
  model. `$defs/stage` and `$defs/model` are shared by the documents below.
- New schema `variant.json`, `variants/<id>.json`, class `building`: a named list of changes over a building in the
  roadmap's change ops (`set`, `add`, `remove`, `app`), with `building`, an optional `base` (a roadmap step or another
  variant), `changes`, `affects` and `status` (`open`, the default, `adopted`, `dropped`). Its state is its base state
  with its changes applied, never written into the building. Whether an open variant is broken is derived, not
  stored. `revision.json` `appliedVariants` names the variants a revision adopted, as `appliedSteps` names steps; a
  writer that does not know the app of a variant's `app` change does not adopt it. README, "Variants".
- New schema `item-values.json`, a table of values per item beside a result record,
  `Ergebnisse/<app>/<title>/bauteilwerte.json` (or `bauteilwerte.<name>.json`), class `building`: `model`,
  `planState`, `revision`, `stage`, `state`; rows per `element` (our item, its keys in the model, and `share`, how a
  row of an item holding several keys got its amounts: `whole`, `own`, `byVolume`), per `type` (our construction, the
  type's keys or name) and per `material` (its name, the elements using it); values as `{value, unit, kind}` with kind
  `fact`, `choice` or `result`, a fact's `evidence` kind, a dataset's structured `dataset`, or `varies` on a material
  row; and a `mapping` to a target's parameter or property. README, "Values back into the source model"; MAPPINGS.md,
  "The way back into a source model and IFC".
- `result.json`: `stage`, the stage its figures are for; `planState`, the plan state that stage is from; `files`, the
  files written beside the record by name and hash, so that the record's staleness and signatures cover them.
  Figures may be for a variant's state (`state` = its id): the definition of `figures[].state` in `common.json` is
  unchanged, as it already takes any text. HASHES.md says which hash `files` takes.

What `bzf check` reports:

- Errors:
  - an evidence entry naming a field its item does not have;
  - a layer id given to more than one layer of a building document, or the id of something else in it;
  - a `within` that names no drawn or bounded space of the same storey;
  - a DIN 277 classification on a space;
  - a `de:din18599-10` classification without its edition;
  - a variant whose building or base the project does not have, whose base is of another building or leads back to
    it;
  - a result with figures for a variant that does not name the variant, the variants it rests on or their roadmap
    among its inputs; a result whose stage is not that of the plan state it names, or whose plan state is not here;
  - a file a result record names that is not there or has another hash;
  - a table whose model, stage, revision or state is not its record's or its plan state's, whose plan state is not
    here or names no model; a key on two element rows; an item with several element rows that do not each say how
    they got their amounts; a `varies` on a row that is no material's, or one no type or element row carries; while
    its result is current, a row naming an item, construction or component that is not in the project, and for the
    state `current` a key that is none of its item's or construction's `source.ids` or of the `sourceType.ids` of each
    component a type row names, or a key of an item on none of its rows.
- Notes:
  - a space with neither outline, seed nor area, which no reader can place;
  - a received file that evidence or a declaration names and `received.json` does not list;
  - each variant's state: open, broken and why, adopted, dropped, or one this program cannot derive;
  - a table its record does not name, rows of items the model never had, a newer plan state of the table's model.
- The library has the rule for a variant's state (`bzf::variant::state`). `bzf pack --share` passes on the files a
  result record names.

Examples:

- The example workshop ([`examples/werkstatt-am-bach/`](examples/werkstatt-am-bach/)) uses every fact: its rooms
  bounded by its walls with their DIN 277 use and use profile of the 2025-10 edition, a master's office stated by
  its area within the east workshop room, cost groups on the exterior walls, ids on every layer, the roof
  insulation's product with two declarations (their identifiers made up and saying so), and evidence for the
  office's area, the south window's measured size, the roof's year and the insulation's conductivity. It is still
  validated against the unchanged 0.3.0 schemas, and its solids are unchanged.
- New example project [`examples/buero-am-kanal/`](examples/buero-am-kanal/): a fictional office read from an IFC
  model, with two plan states of one model, layer ids, two variants (one over the other), and a life-cycle result
  (A1 to A3) with its table, whose figures follow from the building with made-up factors and dataset codes
  (`9.9.xx`, marked as made up). Its plan state and result are validated against the unchanged 0.3.0 schemas too.

Migration:

- A writer that uses one of the additions writes the next minor version of the document's schema: building `1.2`,
  plan state and result record `1.1`. A variant and a table are `1.0`.
- A space with neither outline nor seed was valid under 0.3.0 and had no meaning; it still is valid. With an `area`
  it is now a stated space; without one, `bzf check` notes that no reader can place it.
- A drawn or bounded space (with `outline` or `seed`) may not carry an `area`: its area follows from its outline. A
  0.3 document whose writer kept an unknown `area` on such a space is not valid from 0.4; no writer is known to have
  written one.
- A reader that does not read stated spaces leaves them out and reads the storey's other spaces, and the rooms its
  walls enclose, as if they were not there. A writer that draws the rooms a stated space stood for removes it.
- A writer that knows the dataset behind a product's `epd` writes it in `declarations`, and keeps `epd` as it found
  it.
- A writer that reorders a construction's layers keeps their ids and rewrites the indices elements name them by
  (`element.layer`), as before.
- A result record of 0.3.0 has no `files`; a reader of 0.3.0 neither checks the files a newer record names nor packs
  them into a share. A writer that needs its tables to travel packs with a program of 0.4.

### Imports of a source model (drafts)

What happens when a newer version of a source model arrives, so that it can be merged into the building as it stands
and reviewed from one document. Optional and draft until specification 1.0: every document valid before stays valid
and means what it meant; a reader that does not merge imports ignores it. README, "Imports of a source model".

- `plan-import.json` `outcome`: what the import did to the items of its model. `items`, each item whose state after
  the import is anything but live and unchanged: `item`, `state` (`live`, `conflict`, `excluded`, `orphaned`,
  `gone`), `event` (`new`, `changed`, `matchedByPlace`, `matchedByName`, `returned`, `split`, `merged`, `settled`,
  `dropped`), the `fields` concerned as JSON Pointers, its `keys`, and `from`, `formerKeys`, `candidates` where they
  apply. `orphaned`, what we had added to items the model no longer has: `item`, `keys` (empty for an item that had
  none, which returns only by a person's action), `additions` (only the fields we filled in or corrected, nested as
  in the item), `base` (the model's values of them), `items` we drew in it as variant-style `add`s (`into`, `list`,
  `item`). `references` from what we drew to dropped items. `keysCompared: false` where the previous import is of
  another model and a person confirmed it is the same building; keys are never compared across models.
- An item we removed stays `excluded` when the model drops it and when its key returns; `gone` is never an item we
  removed.
- `revision.json` `settledOrphans`: a person's applying or discarding of an orphan is recorded by the revision that
  does it. An import document is never rewritten.
- `plan-import.json` `lineage`: an import that carries the previous import's ids writes only its splits and merges
  (the first part of a split keeps the id, a merge takes the largest item's).
- The rule of the merge, by the source: a field the model and we changed differently is a conflict for a model read
  from IFC, the model's value first and in `model`, every value of ours kept; our edit for other sources. Evidence
  goes with the value it proves.
- Note on the stable `common.json` `conflict`: its values are in canonical order as the store's merge writes them; a
  conflict a re-import writes names the model's value in the new draft member `model` and puts it first. A reader
  that knows `model` settles by it. `null` among the values stands for a removed value, and a member or array entry
  settled by it is left out (a reader of 0.3.0 settles it to `null`; the store's merge never wrote one). `bzf check`
  settles conflicts this way.
- `bzf check`: an outcome names only items the project's imports or buildings have, each where its state puts it
  (live and conflict in the import; orphaned and gone not), lists what is orphaned both ways, and keeps it by keys an
  earlier import of the same model held (not checked for another model; a note where no such import is there).
- Example `buero-am-kanal`: the import of Index a, and the import of Index b with its outcome and lineage: a window's
  U-value a person took from the product and the model changed, held in the building as a conflict; a column the
  model dropped, its stated reinforcement kept as orphaned; a curtain-wall opening split into two fields. The
  life-cycle result names the building and the import as they now are.

### The inventory beyond layered items (drafts)

Additions that make the stored building complete enough for a life-cycle assessment while a DIN/TS 18599 energy
balance still reads its simple envelope: components, curtain walls, coverings, a material's constituents, amounts as
installed, building services, and the exact solids an import keeps for its items. All are optional: every document
valid under 0.3.0 stays valid and means what it meant (but for the newly typed names under "Migration"), and a reader of 0.3.0
validates and keeps documents that use them. All are drafts until specification 1.0; those in the stable
`common.json` say so at the start of their description ("Draft until spec 1.0.").

- `building.json` `$defs/component`, and `components` on a storey and on a part (for what spans storeys): `kind`
  (`column`, `beam`, `footing`, `pile`, `stair`, `ramp`, `railing`, `member`, `plate`, `covering`, `other`, or a newer
  kind), `of` (the wall, slab or roof plate it belongs to), `body`, `solid`, a `material` or a `construction` (never
  both), `quantities`, `product`, `phase`, `year`, `classifications`, `evidence`, `source`. A component is never an
  envelope surface: an energy balance takes its envelope from walls, slabs, roof plates and openings.
- `building.json` `$defs/body`: an extrusion (`profile`, a simple ring with optional `holes` for a hollow section, in a
  frame from `at`; `direction`, straight up where left out; `length`), or a newer kind of body, kept as it came. The
  frame is that of the direction as written. Profiles are whole millimetres; a section that cannot be given within 1 %
  of its area, a curved profile and an oblique extrusion are no body: the component keeps its import's solid or goes
  with its stated quantities. With a construction, its layers lie along the direction from the profile (the first
  layer at the profile) and its length is their thickness, to within 0.5 mm.
- `building.json` `$defs/quantity`: a quantity an item's source states (`quantity`, `value`, `unit`), as an IFC
  model's base quantities give it.
- `building.json` `wall.facade`: `curtainWall`. A curtain wall is a wall with its glazed fields as openings, each to
  the axes of the members around it with the field's U-value (U_cw, EN ISO 12631), its spandrels as its construction
  and its mullions and transoms as components of kind `member` of the wall; no new kind of wall. A covering that does
  not insulate (a suspended ceiling, a rear-ventilated cladding, a lining, a further floor build-up) is a component of
  kind `covering` and never enters a U-value; a layer that belongs to the thermal build-up goes into its item's
  construction. `storey.floor` stays.
- `common.json` `material.constituents` (`$defs/constituent`): what a material holds mixed in, each a material with
  exactly one of `massPerVolume` (kg per m³ of the whole) and `massFraction`. The material's own values stay the
  whole's, its `lambda` too, so a U-value is unaffected; a reader that works out masses or environmental figures
  must read them, and reports them where it does not. It is not a layer's `parts`.
- `common.json` `material.source`: a material read from a source model keeps its name there as the first of
  `source.texts`, also when a person renames it (`name`, and the `name` of an `installed` entry of it).
  `item-values.json` keys a `material` row by that name.
- `building.json` `installed` (`$defs/installed`): an amount of one material as installed (`material`, `amount`,
  `unit`), what it `covers` (`items`, and `kinds` of component) and its `evidence`. Its description states the order
  of an amount's sources: for each item and material exactly one, the first that applies, delivered (an `installed`
  entry), then the item's geometry, then a quantity its source states, then what the method assumes; for a
  constituent delivered, then the stated ratio times the item's own volume of its main material (never a delivered
  total), then assumed. An entry covers its material, matched by name, in every item it covers, whether or not the
  item states that material; its total is counted once, and a split per item is the method's, listed with its
  results. An item made of elements with plates is counted by its elements, and a delivery for it covers them; an
  element without a plate is counted in its owner's layer. A storey's `floor` build-up and a dormer are items too.
  Two entries of one material covering one item are an error, and neither counts; an entry that covers no item is
  listed and never counted.
- `building.json` systems: kinds `lift`, `escalator` and `tank`; a lift's `usageCategory` and `efficiencyClass` (VDI
  4707-1 only; nothing by another standard is written there, and an escalator has no class field yet), `ratedLoad`,
  `speed`, `stops`, `travel`; `refrigerant` (`substance`, `charge`) on any system. `systems` hold what is on the plot,
  behind the building's meter.
- `building.json` systems keep `feeds`, `serves`, `location`, `on`, `product` and `values` as 0.3.0 typed them: an
  earlier draft of these additions had dropped them from the schema by mistake, and they are back unchanged.
- `building.json` `offSiteGeneration` (`$defs/offSite`): generation outside the plot that the owner holds a share in
  or draws from (DIN SPEC 91606): `kind`, `peakPower`, `output`, `share`, `ownership`, `connection` (`direct`,
  `grid`). It is no system of the building, so no energy balance credits it and no older reader reads it.
- `building.json` `solid` on walls, slabs, roof plates, openings and components, as elements have it: the key of the
  exact solid their plan state's import kept, valid while the item's geometric fields (listed per item) and what
  shapes its stored solid from outside it (a wall's openings, its storey's level and height where it has no own
  bottom and top, a partner's openings; a roof plate's roof openings and dormers) are as that import gave them. A
  layered item's kept solid gives each layer its share by thickness. A quantity is then measured from it, else from the stored geometry; every other derivation works
  on the stored geometry. `plan-import.json` `solids` holds them.
- `SOLIDS.md` "Components" and "Solids kept from an import", and `bzf-solids`: an extrusion's solid (its frame, its
  holes, a slice per layer), components in the expected-solids format (`kind` `component`, the rule `imported` for a
  component whose solid lies in its import), and `bzf_solids::section`, the rule for a profile with holes.
- `examples/solids/buero-am-kanal.json`, the office's expected solids as `bzf solids` writes them: its columns,
  footings, suspended ceiling (whole and its layer) and the curtain wall's hollow members, with its walls, slabs and
  openings; the stair under the rule `imported`. The check without an implementation (`tools/check/tests/solids.rs`)
  now knows components: each component's solid and each of its layers' is closed, its faces look outwards, it holds
  its profile less its holes times its length (or its layer's thickness), and its corners lie within the profile
  swept from `at` along the direction, in the frame SOLIDS.md gives; a component's material is its own or its
  layer's; `imported` fits only a component that names its import's solid. Its volumes are checked against figures
  worked out by hand, and the check finds a column moved, a hollow member's face missing, a wrong material or layer,
  and a stair left out or under another rule. SOLIDS.md lists what the example covers.
- Variants (README, "Variants"): a variant whose state leaves an item naming, by `of` or `host`, an item the variant
  removed (a ceiling of a removed slab, a window of a removed wall) is broken, a note; nothing is removed along with
  it.
- `building.json` `component.sourceType`: the type a component is an instance of in its source model (a column
  family's type, an `IfcColumnType`), in the shape of a `source`, its ids in `ids` and its name as the first of
  `texts`, as a construction holds its type's in its own `source`. It is a field of its own because a component's
  `source.ids` are the component's keys in a table of values per item, whose element rows carry every key of their
  item; it sits on the component, not in the shared `source` of the stable `common.json`, because only a component
  has a type besides itself (a wall's type is its construction). `item-values.json` `type` rows take `components`
  (our components of that type, instead of `construction`), and their keys are checked against those components'
  `sourceType.ids` as a construction's against its `source.ids`. A reader that does not know `sourceType` reads the
  component as before; its values then go to its element rows.

What `bzf check` reports:

- Errors:
  - a component whose `of` names no wall, slab or roof plate of its building, or whose `construction` names none of
    its constructions;
  - an extrusion whose profile is no simple ring, or whose holes do not lie apart inside it;
  - a component with a construction whose body is not as long as the construction is thick;
  - a material whose constituents are more than the whole (their fractions, a mass per volume counting as its share
    of the material's `density`, add up to more than 1);
  - an installed entry covering an id that is no wall, slab, roof plate, element, opening, component, dormer, system
    or storey with a floor build-up of its building, and two installed entries of one material covering the same item
    (systems included);
  - a wall, slab, roof plate, opening or component whose kept solid names no plan state, or that the import of its
    plan state does not hold.
- Notes:
  - an installed entry that covers no item, or whose material is the name of no material of its building (it is
    matched by name);
  - a variant whose state leaves a reference by `of` or `host` without its item: broken;
  - a kept solid whose item has changed since its import (which fields), whose import is not here, or whose import
    holds no item with its id: the quantity is measured from the stored geometry;
  - an element's kept solid without a plan state or not in its import (valid since 0.3, so not an error).
- The library has the rule for a kept solid (`bzf::inventory::Inventory::kept`) and for the source of an amount
  (`bzf::inventory::Inventory::amount`), each one function with every case, over a building indexed once, so that a
  check grows with the number of items and deliveries, not with their product.

Examples:

- The office ([`examples/buero-am-kanal/`](examples/buero-am-kanal/)) uses every addition: precast columns of
  reinforced concrete with a reinforcement ratio stated by the structural calculation, footings and the ground slab
  under one delivery of reinforcing steel, a stair kept as its import's exact solid with its stated volume, a suspended
  ceiling of the roof deck with a renamed material that keeps its name in the model, a roof pavilion with a curtain
  wall (three glazed fields to the members' axes, a spandrel panel construction, hollow mullions and transoms), a
  lift, a heat pump with its refrigerant, a PV array on the roof and a share in a solar park outside the plot. Its plan import of Index b keeps the stair's and the
  ground slab's solids, and `received.json` lists the documents its evidence names. Its life-cycle result (A1 to A3)
  and table of values per item were worked out again from the extended building: the figures changed (for the
  building as it stands from 373.2 to 396.3 kg CO₂-eq/m² over a larger area), and they follow from it with made-up
  factors (`9.9.xx`): delivered steel replaces the assumed ratio of the ground slab, the stated ratio that of the
  columns, and the assumed ratios of the walls, decks and stair are listed. Its building is now validated against the
  unchanged 0.3.0 schemas too. Its two columns hold their type (`sourceType`), and its table has a type row for
  them, which carries the dataset the two element rows carried before (the same for both); the record names the
  building and the table by their new hashes, and its figures are unchanged.

Migration:

- A writer that uses one of the additions writes building `1.2` and plan import `1.1`.
- A reader that does not know `components` leaves them out: the envelope is as before, and a life-cycle assessment
  lacks them, which it reports (VERSIONING.md). One that does not know `facade` reads a curtain wall as a wall with
  windows, which is right for the envelope and its solar gains. One that does not know `constituents` reads the
  material whole: right for a U-value, short of the constituents for masses and environmental figures, which a
  calculation of those reports. One that does not know `installed` takes amounts from geometry, stated quantities or
  its assumptions, as before. A system of a kind it does not know is kept, as every newer value is. One that does not
  know an item's `solid` measures from the stored geometry, as for every item before 0.4.
- A writer that renames a material read from a source model keeps its `source`, so that the way back still finds it
  under its name in the model.
- Newly typed names. A 0.3 document whose writer kept an unknown field of one of these names, of another shape than
  0.4 gives it, is not valid from 0.4; no writer is known to have written one:
  - in `building.json`: `components` (storey and part) and a component's `sourceType`, `installed`,
    `offSiteGeneration`, `facade`, `solid` (wall, slab, roof plate, opening), and on systems `refrigerant`,
    `usageCategory`, `efficiencyClass`, `ratedLoad`, `speed`, `stops`, `travel`;
  - in `common.json`, a stable schema, on every material: `constituents` and `source`. This narrowing of a stable
    schema is made under the "Draft until spec 1.0." marking ruled for 0.4; `material.source` is the likeliest to
    have been kept as a plain text ("Herstellerangabe") by a 0.3 writer.
- A reader that does not know `offSiteGeneration` reads nothing of it, which is right for an energy balance.
- A table of values per item has no 0.3 edition; one written to the earlier drafts of this release that kept a
  `components` field of another shape on a `type` row is not valid now (newly typed name); none is known.
- A variant that a reader of cc24569 took for open may now be broken, where its state leaves a reference by `of` or
  `host` without its item.

### Several materials of one item, and reinforcement modelled on its own (drafts)

What a source model states of an item's materials is kept as it states it, and reinforcement is counted once whether
it is stated as a ratio, modelled as elements, or both. Every document valid before stays valid and means what it
meant.

- `common.json` `constituent`: at most one share instead of exactly one. New, `fraction`: a share of the whole whose
  source does not say whether of the mass or of the volume (an IFC material constituent's `Fraction`, "of the total
  amount (volume or weight)"). A constituent without a share is one its source names without saying how much: no
  amount of it is taken from the building, and a method that needs one assumes it. Shares are stored as the source
  states them, never computed from an assumption. Their sum is checked for each kind (`bzf check`).
- `common.json` `material.constituentsOnly`: the material is its constituents and nothing beside them, where a source
  names several materials of an item and none as the one the others are mixed into (an IFC material list, a
  constituent set, a profile set of several materials). Its own name is no further material of the item. For a
  component it names the whole; for a layer of a construction the material's own name and values may be those a
  reader carried for the layer's U-value before it knew the constituents (the largest share's, the first listed), so
  that a U-value does not move, and `source.texts` names the set. With at least two `constituents`.
- `common.json` `constituent.role` (`$defs/constituentRole`, an open set): what a constituent is in the whole, where
  its source says so; `reinforcement` for reinforcing or prestressing steel.
- `building.json` `component.kind`: `reinforcement`, for reinforcing or prestressing steel a source models on its own
  (bars, meshes, tendons and their anchors). `component.of` may name another component (the column a bar lies in),
  never the component itself, and `of` forms no cycle.
- `building.json` `installed`, the order of an amount's sources: reinforcement is matched by its role, not by its
  name. An item that has components of kind `reinforcement` has its reinforcement as modelled: they are counted, each
  by its own sources, every constituent of the role `reinforcement` of its materials is shown beside them and never
  counted, whatever its name, and a method assumes no reinforcement for it (under-counted at worst, never twice). A
  `fraction` is a case of its own: a method may take it as a share of the volume under its named assumptions and lists
  that it did. A constituent without a share gives no amount (the method assumes); a material that is only its
  constituents holds none of its own. `installed.role`: an entry of the role `reinforcement` covers the reinforcement
  of every item it covers, its constituents of that role and its components of kind `reinforcement`, whatever their
  names; an entry without a role covers an item's reinforcement components of its own material's name.
- `bzf check`: a component of itself, of an id that is no wall, slab, roof plate or component of its building, or in a
  cycle through `of`, is an error; so are constituents whose fractions add up to more than the whole, and a material
  only of its constituents with fewer than two. A note lists each item whose reinforcement is taken as modelled, with
  the number of its components and their stated mass. `bzf::inventory`: `Amount::Modelled`, `Amount::Fraction`, and
  `Inventory::reinforcement` (where an item's reinforcement comes from, whatever its name).
- MAPPINGS.md: IFC material lists, constituent and profile sets of several materials, `Pset_ConcreteElementGeneral`'s
  `ReinforcementVolumeRatio`, and `IfcReinforcingBar`, `IfcReinforcingMesh`, `IfcTendon`, `IfcTendonAnchor`.

What an older reader makes of these (a validator or `bzf check` of a draft of 0.4 before them, or a program pinned to
one; a reader of 0.3.0 knows none of the inventory and leaves it out, as VERSIONING.md asks it to say):

- A constituent without a share, or with `fraction`, fails its validation: its `constituent` needed exactly one of
  `massPerVolume` and `massFraction`. `role` and `installed.role` are kept as unknown members.
- A component `of` a component is an error to its `bzf check` ("is no wall, slab or roof plate").
- Its inventory takes the name of a material that is only its constituents as a main material and counts the
  constituents beside it: the double count `constituentsOnly` prevents. It reads `kind: reinforcement` as a newer
  value, counts a ratio and modelled bars both, and assumes a ratio for an item whose reinforcement is modelled.
- A reader that knows none of it reads a layer of several materials with the name and values it always had.

### Facts for a balance by zones of a non-residential building (drafts)

What a non-residential building of several zones states so that a DIN/TS 18599 balance can form its zones, and each
zone's lighting, air handling, cooling and hot water, from the building document: the rooms' planned use and what is
installed. All are optional. Every document valid before stays valid and means what it meant, except one whose writer
kept an unknown field of one of the names below in a way the check now reports (Migration). The zones are derived and
never stored; the standard conditions of a use (set points, hours, outside air, illuminance, internal gains, hot water
per m²) are the method's, by profile and edition, and are never stored either.

- `building.json` on a space: `occupancy`, how densely the room is planned to be used, `low`, `medium` or `high`, the
  three occupancies DIN/TS 18599-10 gives a profile's internal gains for, read in the edition of the space's profile
  (not `internalGains`, which states a deviation; a method that prescribes its own occupancy does not read it); and
  `hotWaterUse`, what the room is equipped for in hot water where its profile has several cases: `staffHandWashing`,
  `allHandWashing`, `barracks`, `residentialHome`, `careWard`, `hotelUpper`, `hotelMiddle`, `hotelLower`,
  `kitchenPreparation`, `kitchenDishwasher`, `largeKitchenPreparation`, `largeKitchenDishwasher`, `showers`,
  `noShowers`. These names are the format's own; MAPPINGS.md maps each to its row of DIN/TS 18599-10:2025-10
  Tabelle 10.
- `building.json` system `type`, known values written into its description (the field stays open text): a cooling unit
  `windowUnit`, `split`, `multiSplit`, `vrf`, `rooftop` (its air handling a ventilation unit it feeds), `chiller`,
  `sorption`, `passive`; emitters `fanCoil`; an electric heater for hot water `instantaneousHydraulic`,
  `instantaneousElectronic`, `storage` (and `direct` for one of unstated control); a generator of steam `steam` (a
  boiler, an electric heater, a district heating station for district steam); lighting by lamp and gear, from `led`,
  `ledBand`, `ledTube` and `ledBulb` to `sodium` and `mercury`.
- A heat pump that also cools stays one system, a `heatPump` with `cooling` among its `services`, with its cooling
  facts: `coolingOutput` (kW; `output` stays its heat), `seer` (whose description now names it), `compressor`,
  `compressorControl`, `condenser` and `chilledWaterTemperature`.
- `building.json` on a lighting system: `lightDistribution` (`direct`, `directIndirect`, `indirect`) and
  `lightingControl` (`daylight`: `permanent`, `manual`, `dimmed`, `dimmedOff`, `dimmedLatched`, `dimmedOffLatched`;
  `presence`, `constantLight`, `separateDaylit`, each a boolean). A member left out is not stated; `false` states the
  system has not got it. `power`'s description says that for lighting it is the luminaires' with their gear.
- `building.json` on a ventilation unit: `heatingCoil` and `coolingCoil` (booleans; what heats or cools a coil feeds
  the unit, an electric coil has no feeder), `humidification` (`none`, `steam`, `evaporative`,
  `evaporativeControlled`; a steam humidifier's steam comes from the system of type `steam` that feeds the unit),
  `humidityRequirement` (`none`, `withTolerance`, `withoutTolerance`), `airflowControl` (DIN EN 16798-3:2017-11's `C1`
  to `C6`, and `C2R`, `C3R` for C2 and C3 room by room as DIN/TS 18599-7:2025-10 Tabelle 12 has them),
  `variableAirflow` (a boolean).
- `building.json` on a cooling unit or a heat pump serving cooling: `compressor` (`pistonScroll`, `screw`, `turbo`),
  `compressorControl` (`onOff`, `stages`, `slideValve`, `inverter`, `inletVanes`, `digitalScroll`), `condenser`
  (`air`, `evaporative`, `dryCooler`), `chilledWaterTemperature` (°C, the design supply temperature; also on a
  distribution or emitters serving `cooling`). `flowTemperature` keeps its meaning, the heating's: a network serving
  heating and cooling states both.
- `building.json` on an opening, a roof opening and a dormer opening: `shadingControl` (`manual`, `motorised`,
  `daylightTracking`, by what the device does), `lightRedirecting` (a boolean: its blinds redirect daylight; `shading`
  still says what and where they are) and `solarControl` (a boolean, solar-control glazing beside the `gValue`).
- `common.json` `construction`, a stable schema: the order of a construction's layers is written out. A wall's run from
  the outside in, a roof's from the outside in, a slab's from its underside up (outside to inside for a slab on the
  ground or over outdoor air). The text said only "outside to inside" before, which says nothing for a slab between
  storeys.
- Each new field's description says what a reader that does not know it does (it keeps it and reads the item as
  before) and that, absent, the field is not stated, and a method takes its own reading and lists it.
- MAPPINGS.md: what DIN/TS 18599 (2025-10) takes from each field, with its clause, and that a zone and its standard
  conditions are derived.

What `bzf check` reports:

- Errors:
  - a `shadingControl` on an opening whose `shading` is `none` or `overhang`, and `lightRedirecting` `true` beside the
    shading `none`;
  - on a ventilation unit of type `exhaust`: `heatingCoil`, `coolingCoil` or `variableAirflow` `true`, a known
    `humidification` other than `none`, or a known `humidityRequirement` other than `none` (an exhaust unit has no
    supply air).
- Notes:
  - a fact of one kind of system on a system of another listed kind, or a heat pump's, distribution's or emitters'
    cooling fact where their `services` do not include `cooling`: no method reads it there. A note, never an error, so
    that a later edition can read a fact on more kinds; a system of a kind newer than the schema's list is not judged.
- The library's list of system kinds (`bzf::facts::KINDS`) is tested against the schema's.
- Not yet: the rules do not reach the systems and openings a variant's changes add or set; its derived state is not
  run through them, as for the earlier rules of facts.

Examples:

- New example project [`examples/buero-am-markt/`](examples/buero-am-markt/): a fictional office of 2027 with drawn
  rooms of eight use profiles, a tea kitchen stated within the open-plan office, a boiler with radiators and a unit's
  heating coil, a split unit with an inverter, lighting per storey with its control, instantaneous water heaters,
  blinds with their control, light-redirecting blinds and solar-control glazing. Its README names the zones a balance
  by DIN/TS 18599-1 is expected to form, with their rooms, areas, conditioning and every reading they rest on; the
  format stores none of them.
- New example project [`examples/buero-im-angebot/`](examples/buero-im-angebot/): a fictional office at bid stage, the
  least a building states for a first balance by zones: storeys, an envelope of layered constructions, a room
  programme of stated spaces with their profiles, and one statement per service. Its README names the zones and how a
  method shares each storey's envelope among them.
- Both are validated against the unchanged 0.3.0 schemas too.
- Slabs whose layers ran top down are turned to run from the underside up: the ground slab and the roof deck of
  [`examples/buero-am-kanal/`](examples/buero-am-kanal/) (in its building and in both imports of its model, so that
  the ground slab's kept solid stays valid), and the storage floor of
  [`examples/werkstatt-am-bach/`](examples/werkstatt-am-bach/). Their expected solids are unchanged (a slab has no
  solids per layer). The office's life-cycle result names its building and its import by their new hashes; its figures
  and its table are unchanged, as no figure depends on a layer's place in the order.

Migration:

- A writer that uses one of the additions writes building `1.2`, as for the other additions of 0.4.
- A slab whose layers a writer wrote top down (for a roof deck, outside to inside by the earlier text) is read from its
  underside up from here: a writer turns its layers, keeping their ids. Nothing in the format reads a slab's layer
  order today (a U-value does not depend on it; a slab's solid is its whole thickness), so no figure moves; an
  element that names a slab's layer by its index is renumbered with it.
- Newly typed names. A document whose writer kept an unknown field of one of these names is not valid from here where
  its shape is another, and is reported by `bzf check` where it is of this shape but contradicts the rules above; no
  writer is known to have written one: on a space `occupancy`, `hotWaterUse`; on a system `lightDistribution`,
  `lightingControl`, `heatingCoil`, `coolingCoil`, `humidification`, `humidityRequirement`, `airflowControl`,
  `variableAirflow`, `coolingOutput`, `compressor`, `compressorControl`, `condenser`, `chilledWaterTemperature`; on an
  opening, roof opening and dormer opening `shadingControl`, `lightRedirecting`, `solarControl`.
- A cooling unit a writer recorded for a heat pump that also cools (`type` `heatPump`, say) is kept as a type this
  edition does not list; a writer of 0.4 writes the heat pump once, as a `heatPump` serving `cooling`.
- An electric heater of type `storage` is a storage heater for heating or a storage water heater for hot water, by its
  `services`, as a writer would have meant it before; `direct` serving hot water is an instantaneous water heater of
  unstated control.

What an older reader makes of these (a reader of 0.3.0, or a validator or `bzf check` of a draft of 0.4 before them):

- It validates and keeps every new field and value: the objects are open, and every new value of a listed set is a
  newer value to it. Its `bzf check` reports none of the errors and notes above.
- It reads a space without occupancy or hot-water use, a lighting system without distribution or control, a unit
  without coils, humidification or airflow control, a cooling unit or heat pump without its cooling facts, and an
  opening without shading control, light redirection or solar-control glazing: each as not stated, which its method
  answers as it did before.
- It takes a lamp, cooling-unit, fan-coil, water-heater or steam type it does not list as a type it does not know. It
  reads a heat pump serving cooling as it did, without its cooling output.
- It reads a slab's layers in the order they stand; for the order it took no meaning from before, nothing changes.

### Walls between parts, roof openings and dormers (drafts)

Three additions to `building.json`, all optional. Every document valid under 0.3.0 stays valid and means what it
meant, and a reader of 0.3.0 validates and keeps documents that use them (`additionalProperties: true`). What such a
reader makes of them is under "Migration" below: a wall between parts is written so that it errs on the safe side.

- `building.json` `wall.between`: the id of an abutting building part's wall that this half stands against. Both
  walls name each other. Each half holds its part of the wall between the parts on its own side of the shared line:
  half of one inner wall each, or each its own (a new wall built against an old one). Each says `exterior: false`,
  and `exterior` now says so too. Seen from either part, the wall between them is that part's half from its room to
  the shared line, then its partner's. An opening between the parts is recorded once, in one half, and goes through
  both. It takes its box out of the partner as well, at its own storey's heights and along its own wall's line, and
  has a solid in each half; the expected solids list the partner's piece under the partner's part and storey
  (SOLIDS.md, "A wall between two parts", "An opening in a wall between parts").
- `building.json` `part.roofOpenings` (`$defs/roofOpening`): openings in a roof — roof windows (Dachflächenfenster,
  `roofWindow`), flat-roof skylights (`skylight`) and light domes (`lightDome`). They are placed by their centre in
  plan (`at`), their width along the roof plane's horizontal direction (`width`) and their height up its slope
  (`height`). `angle` turns them on an exactly horizontal plane only. They take an optional host roof plate (`host`)
  and the thermal and product properties of `opening`.
- `building.json` `part.dormers` (`$defs/dormer`, `$defs/dormerOpening`): dormers (Gauben) on a part's roof — `shed`
  (Schleppgaube), `gable` (Satteldachgaube), `hip` (Walmgaube) and `flat` (Flachdachgaube). Each is given by its
  rectangular, counter-clockwise `outline` (edge 0 to 1 is the front wall's outer face), `eaves`, `top`, optional
  `bottom` and `hipRun`, a `host` roof plate, build-ups (`frontConstruction`, `cheekConstruction`, `roofConstruction`)
  and wall `openings` (`front`, `right` or `left`, with `offset`, `bottom`, `width`, `height` and thermal properties).
- `SOLIDS.md` and `bzf-solids`: the rules and the reference implementation for walls between parts, roof openings
  with and without a host, cutouts in roof plates (holes and notches), and a dormer's roof (a prism over its outline
  between its planes and those planes lowered by its thickness), walls (one solid, cheeks to the back edge) and
  openings. Over a dormer's outline the part's whole roof gives way to the dormer's, for the walls under it too. A
  half counts as an exterior wall for its ends, so its `exterior: false` changes no solid.
- `bzf check` reports:
  - an unpaired `between` wall, one in the same part, and one that says `exterior`;
  - two openings over the same stretch of one wall between parts, one in each half;
  - a roof opening or dormer naming a missing host plate;
  - a dormer outline that is no rectangle, and a dormer whose `top` contradicts its `kind` and `eaves`.
- New example project [`examples/anbau-mit-gaube/`](examples/anbau-mit-gaube/): two parts with a wall between them of
  two unlike halves and a door through it, a roof window, a light dome and a shed dormer. Its expected solids are
  [`examples/solids/anbau-mit-gaube.json`](examples/solids/anbau-mit-gaube.json). It is validated against both the
  current schemas and the unchanged 0.3.0 schemas.

Migration:

- A writer that uses `between`, `roofOpenings` or `dormers` writes building `1.2`, the minor of every addition of
  0.4.
- Both halves of a wall between parts say `exterior: false`. A reader that does not know `between` takes them for two
  inner walls. It then counts no heat lost through them to outdoor air, which is right, and it does not see the parts
  joined. Were the halves marked `exterior`, such a reader would count both halves as walls to outdoor air, which is
  not there.
- A door or window between two parts is recorded once, in one of the halves.
- A reader that does not know `roofOpenings` or `dormers` sees the roof without them. VERSIONING.md asks it to report
  them where they change what it works out.
- A dormer outline that is no rectangle has no solid yet. Write rectangles.

### A reference implementation of the solids

- New library `bzf-solids` in [`tools/solids`](tools/solids/): the solids of a building document by the rules of
  [SOLIDS.md](SOLIDS.md), the items without a solid with their rule, and the expected-solids file written from both.
  Apache-2.0 OR MIT, as the other code in `tools/`. It is the code the expected solids in `examples/solids/` were
  made with; it writes them again byte for byte. The text stays the rule: where the two differ, the library is wrong.
- New command `bzf solids <folder | file.bzf | building.json>`: prints a building's solids in the format of
  `examples/solids/`.
- `./check.sh` makes the expected solids again with the library and compares them within the files' tolerance
  (`tools/check/tests/reference.rs`), besides checking them without it as before. The library's own tests hold it
  to the rules on small buildings, including cases the examples do not cover yet.
- No schema, rule or example changes.

### Facts an energy model needs (drafts)

Four additions, all optional: a document valid under 0.3.0 stays valid, and a reader of 0.3.0 reads a document
that uses them (it keeps what it does not know, and takes an `app` change for the newer kind of change it already
keeps). Each is a draft until specification 1.0.

- `roadmap.json`: the change op `app`, `{"op": "app", "app": <folder>, "change": {…}}`, a change that only the named
  app's own document model knows. What it changes lies in that app's documents under `Daten/<app>/`, never in the
  building document. A reader that knows the app and has its documents applies it; any other reader keeps it as it
  came and treats the state after its step, every later state and the target as unknown, deriving and showing no
  figures for them. A writer that does not know the app does not mark such a step done. README, "Changes over
  time", has the rule; [`vectors/states.json`](vectors/states.json) has cases of which states a reader can derive.
- `common.json` `money`: `source`, where an amount comes from (an offer among the received files, a cost database).
  `costs.json`: a funding entry's `source`, where its rate and amount come from. The measure's `source` applies to
  the figures that have none of their own.
- `consumption.json`, a period: `calorificBasis` (`gross` or `net`: the basis of the period's kWh and of its
  calorific value), `calorificValue` (kWh per unit of the amount, as the bill states it), `woodType` (`hardwood`,
  `softwood`, `mixed`, for log wood billed by volume), `hotWater` (the share of the amount that heated water, as a
  bill states it) and `hotWaterUnit` (its unit where it is not the amount's).
- `common.json` `layer`: `parts`, an inhomogeneous layer (rafters and insulation) as its materials side by side by
  area fraction; `air`, an air layer's ventilation (`unventilated`, `slightlyVentilated`, `wellVentilated`, EN ISO
  6946); `airOpenings`, its measured openings. A part can be an air cavity (`air` on the part). `material`: `mu`,
  the water vapour diffusion resistance factor, one value or the pair a catalogue states.
- How hot water shows in the consumption needed no new field: a meter's `services` say whether its amounts hold
  the energy that heated water. Their description now says so, and what it means when every meter lists its
  services and none lists `hotWater` (water heated apart from this consumption, decentrally).
- `bzf check` reports what a document says against itself that its schema cannot catch: parts of a layer that do not
  add up to 1, a μ pair with the higher value first, a hot-water share larger than its amount in the same unit. The
  library has the rule for which states of a roadmap a reader can derive (`bzf::project::states`).
- The examples use the additions: in Haus am Hang the hydraulic balance is an `app` change of the Energieberatung's
  model, the wall's insulation build-up has μ, the plasterer's offer is a received file that the wall's investment
  names, the anyway costs and the funding say where they come from, and the gas bills their calorific basis, one of
  them in m³ with its calorific value. The workshop's roof insulation lies between battens, as an inhomogeneous
  layer, and its wall has μ. The Sanierungsfahrplan's result and the two issues made from the roadmap name its new
  hash, and `examples/Haus am Hang.bzf` is packed again.
- `./check.sh` validates the examples' roadmap, costs, consumption and workshop against the schemas of 0.3.0, kept
  unchanged in `tools/check/tests/edition-0.3.0/`, and checks every addition with valid and invalid fixtures.

Migration:

- A change of the op `app` without `app` (one path segment) or without an object `change` was valid under 0.3.0 as
  a newer kind of change and is not from 0.4. No writer is known to have written one.
- A writer that uses one of the additions writes the next minor version of the document's schema: the examples'
  roadmap, costs and consumption are `1.1`, the workshop's building `1.2`.
- A layer with `parts` or `air` SHOULD give its own material no `lambda`, so that a reader that does not know the
  addition finds the layer's conductivity not given rather than a wrong one.

### The released names are guarded

- `./check.sh` compares every schema with the schemas 0.3.0 released, now all kept unchanged in
  `tools/check/tests/edition-0.3.0/` (`tools/check/tests/released.rs`): no name under `properties` or `$defs` and no
  `enum` value of the release may disappear, and no `required` list may gain a name, but for a deliberate removal
  listed in the test with its reason (none). VERSIONING.md says so.
- `building.json` says what a space with both an outline and a seed is: a drawn space, whose outline counts.

## 0.3.0 — 2026-11-12

The first edition with a program to use it by: `bzf` checks a project, packs and unpacks the `.bzf` file, names a
document by its hash and signs a result. Documents that were valid under 0.2.0 stay valid; "Migration" below has
the two things a writer does differently.

### Results beside the model (draft)

- New schema `result.json` for a result record, `Ergebnisse/<app>/<title>/ergebnis.json`: the figures a method
  worked out per state, the documents they were made from by the hash of their canonical JSON, the method, the
  program and kernel version, the program's settings (`choices`) and what the method assumed (`assumptions`). Class
  `building`. README, "Results beside the model", has the rules: who writes it, when it is stale, what it shows.
- A result is current, stale, or not to be told: where a document it names is not in the project (a share leaves a
  program's settings behind), a reader says that it cannot tell, and does not call the result stale.
- `versand.json`: an issue can name the result it issued (`result`, a hash). The figures' definition moved unchanged
  to `common.json` `$defs/figures`, which `result.json` shares.
- `revision.json`: a head's result entry can name the documents the file was made from (`inputs`), so a result is
  stale only when one of them changed, and not with every later revision.

### How a document is named by its hash

- New text [HASHES.md](HASHES.md): the two hashes (a file's octets, a document's canonical JSON), canonical JSON
  as RFC 8785 has it, what a document must be for readers to agree on its hash, and when a result is stale.
- New: no name twice in one object, in any document. JSON allows it and parsers disagree on it, so such a document
  has no hash readers agree on. `bzf check` reports it as an error.
- New test vectors [`vectors/canonical.json`](vectors/canonical.json): the number samples of RFC 8785, Appendix B,
  and documents with their canonical form and hash, for an implementation in any language.

### Signatures over a result (draft)

- New text [SIGNATURES.md](SIGNATURES.md). 0.2.0's draft only reserved the file name. A signature is a file
  `ergebnis.<name>.jws` beside the record: a JSON Web Signature in the compact serialization with the payload
  detached, over the record's canonical JSON, by ES256, with the signer's certificate in the header (`x5c`) and the
  claimed time (`iat`). The header follows the requirements of a JAdES baseline signature (ETSI TS 119 182-1); the
  signatures were not run through a JAdES conformance checker.
- A signature states who signed and that the record is unchanged. It states nothing about entitlement, and trust
  in the certificate is the reader's decision: no chain is built and no revocation asked for.

### A project in one file

- The `.bzf` file is no longer "a draft until an implementation writes and reads it": `bzf pack` and `bzf unpack`
  do, and `examples/Haus am Hang.bzf` is the example project as a share.
- The rules for reading say in full what a reader refuses: a name that leaves the folder (absolute, a drive
  letter, a backslash, a control character, a `..`, `.` or empty part), an encrypted entry, a link, a compression
  other than stored or deflated, a name twice without regard to case. 0.2.0 named only absolute names and `..`.
- The rules for passing on say what a share holds: the project file, the documents of the class `building`, the
  received files that `received.json` names, the result records with their signatures; nothing from `Versendet/`
  and no store.

### The `bzf` program

- New `tools/bzf`, a program and a Rust library: `bzf check`, `pack`, `unpack`, `hash`, `sign`, `verify`,
  `version`. README, "Checking". It checks a folder or a `.bzf` file against the schemas and the rules between
  documents: references, a result's inputs, an issue's result and figures, signatures. It does not check the store
  yet.
- `./check.sh` runs the program's tests with the conformance tests, which now use the library's rules instead of
  a copy of them.

### The example

- Haus am Hang: two result records, one behind the certificate and one behind the roadmap; a settings document of
  the program that the certificate's result names among its inputs; a signature by a made-up Energieberater, whose
  key is in no repository. The three issues name their inputs by the documents' real hashes; in 0.2.0 these were
  made-up values.

### Migration

- A writer that keeps a result writes it as a result record and names its inputs. A head's result entry without
  `inputs` stays valid and is current only at its revision, as before.
- A writer that replaces a result record removes the `ergebnis.*.jws` files beside it.
- A document with a name twice in one object was never one that two readers read alike; a writer that produced
  one writes it again with each name once.

## 0.2.0 — 2026-11-12

### A project in one file

- A project can be passed on as one file, `<Name>.bzf`: a ZIP archive of the project folder, with or without its
  store. README, "A document, a file, a folder", has the rules. This form is a draft until an implementation writes
  and reads it.
- The project file that marks a project folder is now `<Name>.bzfproj`. It was `<Name>.bzf`. Its content, its schema
  (`bzf.json`, under the same `$id`) and the store format `bzf/1` are unchanged.

The second point changes the folder layout that 0.1.0 described. Migration:

- A reader accepts both names for the project file. It tells an older project file from a `.bzf` archive by the
  first bytes: the project file is JSON and starts with `{`, an archive starts with `PK`.
- A writer names a new project's file `<Name>.bzfproj`. It renames an older `<Name>.bzf` with the next revision it
  writes, never on opening.

### The store's directory

- The store's directory keeps its name, `.bauzertifikate/`. 0.1.0 announced a rename to `.bzf/` before spec 1.0;
  that rename is dropped, so no reader has to look for two names.

### The building as it stands

- A building document describes the building as it stands, in every revision, and holds no later state
  (`building.json`; README, "One state"). An item's `phase` covers work under way. What is planned for later lies in
  a roadmap.
- `roadmap.json` now says what a step's status means for its changes. A planned step's changes are still to be made,
  and a reader applies them to show the building after it. A done step's changes are in the building document and are
  not applied again. A declined step's changes are never applied.
- A writer that marks a step done applies its changes to the building document in the same revision, corrected to
  what was built. The revision names the step in the new optional field `appliedSteps` (`revision.json`, draft until
  spec 1.0), so the building before the step is the one in the revision's parent.

Documents that were valid under 0.1.0 stay valid. Migration: 0.1.0 left open whether a done step's changes were
already in the building document. If a roadmap has a done step whose changes the building document does not show,
its writer applies them in a revision that names the step in `appliedSteps`. A renovation from before the building
was recorded stays a done step without changes.

### Facts, not results

- README, "Facts, not results", states the rule the schemas already followed: the model stores facts as entered or
  received, and nothing a method works out from them. What was issued is kept as issued in `Versendet/`. No schema
  changed for this.

### Contributing without reading

- README, conformance: a writer need not read every document. It can add its own documents and received files to a
  project and carries the documents it does not read into its revision unchanged. No schema changed for this.

### Conformance tests

- The tests accept a project file under both names, cover `appliedSteps`, and check in the examples that no planned
  step adds an item the building document already holds.

### The solids of a building

- [SOLIDS.md](SOLIDS.md), a draft: the rules that turn a building document's walls, slabs, roof plates and openings
  into solids. Wall faces from the placement, mitred and square ends, ends cut back at a wall running past, bottom
  and top, the roof's cut, openings, layers, slabs, roof plates, items made of elements, and the items that have no
  solid. Its limits are stated: straight walls, planar roof plates, rectangular openings.
- `examples/solids/`: the expected solids of the example buildings, one file per building, with the items that have
  no solid and the rule that leaves each without. Tolerance: corners within 1 mm, volumes within 0.1 %.
- `examples/werkstatt-am-bach/`: a second fictional example, a workshop of 1995, for the rules the house does not
  exercise.
- `./check.sh` checks the expected solids without the program that made them (`tools/check/tests/solids.rs`): closed,
  looking outwards, where the document puts the item, every item covered or explained, volumes against figures
  worked out by hand.

### Editorial

- The description of `bzf-epbd/0.1` no longer names the paths of one implementation; it points to MAPPINGS.md.

## 0.1.0 — 2026-11-10

Initial standalone public edition of BZF (Bauzertifikate Format).

- Thirteen BZF JSON Schemas covering projects, buildings, revisions, imports, renovation roadmaps, consumption,
  costs, parties, received files and issued-document records.
- A standalone draft EPBD dataset schema and an informative EPBD/iSFP mapping.
- Fictional example projects, an IFC import IDS definition and independent conformance tests.
- Explicit compatibility, versioning and contribution policies.

The schema and example data are unchanged from the initial internal specification. The private schema generator
and application build dependencies are not part of this repository. Some document schemas remain drafts; see README.
