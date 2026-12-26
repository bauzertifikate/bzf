# BZF — the open building format

BZF (Bauzertifikate Format) describes buildings in JSON: their geometry, constructions, technical systems,
renovation plans and the documents issued about them. Initiated by Bauzertifikate, it is open to independent
implementations, contributions and forks. Using BZF does not require a Bauzertifikate app, account or calculation service.

This is the canonical repository for the specification, JSON Schemas, fictional examples, conformance tests and
the `bzf` program that checks, packs and signs projects ("Checking").
The schemas are the source of truth; implementations derive their own calculation models from them.

**Specification edition: 0.6.0.** [CHANGELOG.md](CHANGELOG.md) lists what changed since 0.1.0. The document schemas
describe BZF 1.x. Some schemas are stable and others are drafts, as listed below. Drafts can still change
incompatibly before specification 1.0; stable schemas retain their compatibility promise (0.6.0 made one stated
exception, the meaning of an absent `phase`, [CHANGELOG.md](CHANGELOG.md)). Pin a release tag or
commit for reproducible integrations. See [VERSIONING.md](VERSIONING.md) for versioning and compatibility, and [CONTRIBUTING.md](CONTRIBUTING.md) to contribute.

To cite BZF, use the DOI [10.5281/zenodo.25658895](https://doi.org/10.5281/zenodo.25658895), which stands for all editions and leads to the
newest one, and name the edition you used ([CITATION.cff](CITATION.cff)). Each edition from 0.6.0 on also has a DOI of its own.

Start with the [example project](examples/haus-am-hang/) and the schema table below. [MAPPINGS.md](MAPPINGS.md)
maps the building data to EPBD and iSFP information requirements. The EPBD dataset is a BZF proposal, not an official EU format.
[SOLIDS.md](SOLIDS.md) says which solid a building document's walls, slabs, roof plates and openings are.

| Schema | What | Status |
|---|---|---|
| [`bzf.json`](schema/bzf/1/bzf.json) | The project file `<Name>.bzfproj` that marks a project folder | stable |
| [`revision.json`](schema/bzf/1/revision.json) | A revision in the store, with the roadmap steps it carried into the building and the variants it adopted; under `$defs` a writer's head (with the results it wrote) and a device's record | stable |
| [`received.json`](schema/bzf/1/received.json) | The files received into `Zeichnungen/`, `Fotos/`, `Dokumente/`, by hash | stable |
| [`versand.json`](schema/bzf/1/versand.json) | What an issue in `Versendet/` records beside its files | stable |
| [`result.json`](schema/bzf/1/result.json) | A result record `Ergebnisse/<app>/<title>/ergebnis.json`: the figures a method worked out, the documents they were made from, the program and kernel version, its settings and what the method assumed | draft |
| [`project.json`](schema/bzf/1/project.json) | The root document: the frame (north, origin, CRS, NHN datum), buildings, plan states | stable |
| [`common.json`](schema/bzf/1/common.json) | Ids, hashes, times, dates, versions, points, open values, sources, constructions, products, identifiers, addresses, carriers, services, money, document classes, conflicts | stable |
| [`building.json`](schema/bzf/1/building.json) | A building `buildings/<id>.json`: identifiers, address, year, use; parts, storeys, walls (also the wall between two parts), spaces, slabs, openings (with Uw, the glazing's own Ug, g, glazing), roofs (plates, or a roof as drawn with its slopes), roof openings, dormers, elements, neighbours; or, where nobody has a drawing, its surfaces with areas and U-values as stated; its technical building systems (a PV array or collectors on the plate, slope or wall they lie on) | draft |
| [`plan-state.json`](schema/bzf/1/plan-state.json) | A plan state `plans/<id>.json`: its files by hash with their transforms, the stage of the work it is for and the source model it is a version of | draft |
| [`plan-import.json`](schema/bzf/1/plan-import.json) | An import's result `imports/<id>.json`, with its lineage, the solids its elements came as and what it did to the items of its model (`outcome`) | draft |
| [`roadmap.json`](schema/bzf/1/roadmap.json) | A renovation roadmap `roadmaps/<id>.json` (renovation passport, iSFP): steps, measures and their changes to the building, targets, assumptions | draft |
| [`costs.json`](schema/bzf/1/costs.json) | A roadmap's costs `costs/<id>.json`: investment, the share due anyway, funding per measure (commercial) | draft |
| [`consumption.json`](schema/bzf/1/consumption.json) | Measured consumption `consumption/<id>.json`: meters and amounts per period | draft |
| [`party.json`](schema/bzf/1/party.json) | A person or organisation `parties/<id>.json`: roles, contact, consents (party data) | draft |
| [`variant.json`](schema/bzf/1/variant.json) | A variant `variants/<id>.json`: a named list of changes over the building, in the roadmap's change ops | draft |
| [`item-values.json`](schema/bzf/1/item-values.json) | A table of values per item beside a result record, `Ergebnisse/<app>/<title>/bauteilwerte.json`, keyed by the source model's ids, for writing back into that model | draft |

Beside the schemas, [`ids/ifc-import.ids`](ids/ifc-import.ids) (IDS 1.0, buildingSMART's Information Delivery
Specification, CC0) says what an IFC file must contain for our apps to read a building from it: storeys with name and
elevation, walls with their material and whether they face outdoors, windows and doors filling openings in walls,
slabs, a roof's slabs in its IfcRoof, and rooms.

Each schema's `$id` is its place under `https://bauzertifikate.de/schema/bzf/1/` (this folder's `schema/` mirrors
that path), its `x-bzf-status` says whether it is stable or a draft, and a document's `x-bzf-class` says where it may
go. The schemas are JSON Schema 2020-12. A reader finds a document's schema by its path under `Daten/`: `project.json`,
`received.json`, `buildings/`, `plans/`, `imports/`, `roadmaps/`, `costs/`, `consumption/`, `parties/`, `variants/`;
any other path is an app's own document. Outside `Daten/`, a file named `versand.json` in a folder of `Versendet/` is
an issue record, a file named `ergebnis.json` under `Ergebnisse/` is a result record, and a file named
`bauteilwerte.json` or `bauteilwerte.<name>.json` beside one is a table of values per item.

## A document, a file, a folder

BZF data comes in three forms. The documents are the same in all three.

| Form | What it is | What it is for |
|---|---|---|
| A document | One JSON document that is valid against its schema: a building, a roadmap | A request to a service, a tool, a test |
| A `.bzf` file | A whole project in one file, `Haus am Hang.bzf`: a ZIP archive of the project folder | Handing a building over, uploading it, archiving it |
| A project folder | The documents under `Daten/`, the received files, the issues, the results and the store, marked by its project file `<Name>.bzfproj` | Working on a project, alone or with several apps and devices |

The project folder is what the schemas above describe and what the example shows. The `.bzf` file is written and
read by the `bzf` program in this repository ("Checking"), and [`examples/Haus am Hang.bzf`](examples/) is the
example project as a share. Its rules:

- **Container.** A ZIP archive within the limits of ISO/IEC 21320-1: each entry stored or deflated, no encryption,
  no split archives, names in UTF-8 with `/` between their parts.
- **Contents.** The project folder's contents lie at the archive's root, without a folder around them: exactly one
  project file `*.bzfproj`, `Daten/`, and the other folders as far as they are passed on. The project's name is the
  `.bzf` file's own name, and an app that unpacks the file names the project file after it.
- **With or without history.** With the store, the file is a full copy of the project and its history. Without it,
  the file is a snapshot: the documents as they are, and no earlier state.
- **Reading.** A reader takes the documents from `Daten/` in the archive, as it does in a folder. It MUST NOT write
  outside the folder it unpacks into, and MUST refuse the whole archive, unpacking nothing, for one entry
  - whose name is absolute (a leading `/`, a drive letter), has a backslash or a control character, or has a part
    that is `..`, `.` or empty;
  - that is encrypted, is a link, or is compressed by a method other than stored or deflated;
  - whose name another entry has too, compared without regard to case, or which lies under a name that is a file.

  A reader SHOULD limit how much it unpacks from one archive, whatever sizes the archive states: the `bzf` program
  stops at 1 GiB.
- **Writing.** A `.bzf` file is written whole and never changed in place. Work happens in a project folder: an app
  unpacks the file into one and packs a new file from it.
- **Passing on.** A `.bzf` file that leaves the organisation is a share ("Privacy"): it holds only documents and
  files of the class `building`, and no store, because the store's objects include every document the project ever
  held, those about people and money too. A share holds exactly: the project file, the documents under `Daten/` of
  the class `building`, the received files that `received.json` names, and the result records with the signatures
  beside them and the files they name. It holds nothing from `Versendet/`, whose issues name recipients.
  - A received file goes along only where it lies in `Zeichnungen/`, `Fotos/` or `Dokumente/`, its `class` is
    `building` (absent, it is, but for a `contract` or a `bill`, which are `commercial`) and its `mayPassOn` is not
    false. The newest entry of its name decides, names compared as `received.json` says (NFC, without regard to
    case). A class the writer does not know stays behind, and so does a file whose entry holds an unsettled conflict.
  - Photos stay behind unless the person sharing chose them, because they show how people live: whatever lies in
    `Fotos/`, has the `role` `photos` or the `type` `photo`.
  - Where a consent names what it covers (`party.json` `consents[].documents`), the share holds the project file, the
    root (`project.json`) and what the consent covers, and nothing else: a document, a received file and a result each
    only where the consent names it or the folder it lies in. A consent that is withdrawn, past its last day or in
    conflict covers nothing.
  - A document goes whole or not at all. It is never redacted, so that its hash stays the one the results name.
    `received.json` therefore still lists the files left behind, by name and hash: the person sharing should know it.
    Energy prices in a roadmap's `assumptions` are general market prices; what an organisation pays or asks is
    `commercial` and belongs in the costs.

Project folders written under edition 0.1 have their project file as `<Name>.bzf`. A reader accepts both names and
tells such a file from an archive by its first bytes: the project file is JSON and starts with `{`, an archive
starts with `PK`. A writer names a new project's file `<Name>.bzfproj` and renames an older one with the next
revision it writes, never on opening.

## Scope

In the spec: the building model's documents, the project folder with its project file and its store (objects,
canonical JSON, revisions, heads, merge, received files), how a document is named by its hash
([HASHES.md](HASHES.md)), the project as one `.bzf` file, the envelope of results and issued documents (which
revision, which kernel version, to whom), signatures over a result ([SIGNATURES.md](SIGNATURES.md), a draft), and
the rules that turn a building document's
walls, slabs, roof plates, openings and components into solids ([SOLIDS.md](SOLIDS.md), a draft; the solids themselves are
derived and never stored). Not in it: our kernel and the builders that
derive figures from the model (envelope, areas, quantities, U-values, the DIN/TS 18599 balance are never stored in
the model), the
apps' own documents (`energieberatung/…`, `aufmass/…`: reserved, kept unchanged by others, not described), the
contents of issued files (their formats are GAEB's, DIBt's, BAFA's), sync, server, accounts and AI. Overrides are
described as opaque data.

Conformance comes in three levels: a **reader** reads `Daten/` and the project file, from a folder or a `.bzf` file,
validates against these schemas and ignores what it doesn't know; a **store reader** also reads revisions and objects
and checks each object against its hash; a **writer** writes on a head of its own, keeps unknown fields and values,
and merges by the spec's rules. The rules of levels 2 and 3 are to be written down in the specification text; the
schemas here describe the files.

A writer need not read every document. A program for one task, time sheets for instance, may have no use for the
building document, and it can still contribute to the project: it adds its own documents and the files it received
in a revision on its head, and carries every document it does not read into that revision unchanged, by its hash.
So every program that works on a project can add to it, whatever it reads of it.

## How the documents are written

- **Identity.** Every item has an id for life, a UUID in its standard text form (UUIDv7 when we make one), and a label
  people read beside it. References go by id only. Ids from a source (a LoD2 gml:id, an IFC GlobalId, a DWG handle)
  go into the item's `source`.
- **Units.** Plan coordinates and lengths are integer millimetres in the project's frame, heights millimetres relative
  to its ±0,00, layer thicknesses metres; the frame's origin and datum are metres. Each field's description says its
  unit.
- **Open by design.** Every object schema has `additionalProperties: true`. Every closed set of values is "one of the
  known values, or any other string or object": the known values are listed for tools, a newer one is valid. Where a
  value is an object tagged by `kind` (a space's condition, a roof), a known `kind` must have its known shape and an
  unknown `kind` may have any.
- **Language.** Keys and listed values are English, in camelCase, in every language. What people write (labels,
  names, notes, reasons) is in the project's `language` (`project.json`, a BCP 47 tag, `de` where absent). A value
  national to one country carries its code, `<country>:<value>` (`de:isfp`, `de:AN`, `de:effizienzhaus-70`); a value
  the EPBD or an EU or international standard defines stays bare (`nzeb`, `scop`). The folder names (`Daten/`,
  `Versendet/`, `Ergebnisse/`, `Zeichnungen/`, `Fotos/`, `Dokumente/`) are fixed identifiers of the format and are not
  translated; a received file's `role` (`plans`, `photos`, `documents`) says what its folder is for in any language.
  The store's directory is `.bauzertifikate/`, and that name stays.
- **Defaults are left out** by a writer of new content. In what it did not change, a writer neither adds a default nor
  takes one out, so that a document read and written back keeps its content and its hash.
- **Private names.** A program that needs a member or a value the format does not have names it `<vendor>:<name>`, its
  own name before the colon in lower-case letters, digits and hyphens, three characters or more (`muster:soundPower`),
  which no country code can be. The prefix `bzf:` is the format's own ([`item-values.json`](schema/bzf/1/item-values.json)
  uses it), and BZF defines no other name with a colon, so a private name can never clash with a later edition; a name
  without a colon can. What a private name means is its vendor's to document. Other
  programs keep it (the compatibility rule) and do not read it; a private member makes no state unknown to them
  ("Deriving a state"), a private value where the format has a list of values does. Larger content of a program's own goes into a document
  of its own, in a folder of its name under `Daten/`. What others need too belongs in the format: propose it
  ([CONTRIBUTING.md](CONTRIBUTING.md)).
- **Conflicts.** The store's merge keeps a value two writers changed differently as `{"$conflict": {"base", "values"}}`
  in place of the value, the values in one fixed order (the model's first, the others by their canonical JSON,
  [HASHES.md](HASHES.md)), so that every reader settles a conflict the same way. A document holding conflicts is
  validated as the apps read it: each conflict settled by its first value. A re-import of a source model writes conflicts too, naming the model's value in `model` and putting
  it first (below, "Imports of a source model"); a reader that knows `model` settles by it. `null` among the values
  stands for a removed value: a member or an array entry settled by it is left out.
- **Stated facts and their proof** (drafts since 0.4: their definitions in the stable `common.json` say "Draft until
  spec 1.0."). One building document feeds an energy balance and a
  life-cycle assessment from the same facts. A product names the datasets it is declared by (`product.declarations`,
  each a `datasetRef`: database, UUID or code, version, release, standard, declared unit); a layer has an id that what
  is kept about it outside the building can hold on to (`layer.id`); any item can say which class it belongs to in a
  named vocabulary (`classifications`: a cost group of DIN 276, a space's use profile of DIN/TS 18599-10, which names
  its edition, `de:din18599-10:2025-10`, because the editions number the profiles differently) and what
  proves its values (`evidence`, per field: the model, a received document, a delivery note, a measurement, the
  product's declaration, a statement); a space can be stated by its net floor area and uses alone, as a room
  programme gives it before the rooms are drawn; and a space that is a shaft says so and which (`shaft`:
  `installation` or `lift`, a space on each storey it passes, its DIN 277 group a classification like any space's), so that a method
  that counts areas by DIN 277 finds it without reading its name. A construction read from a source model's type keeps the type's ids
  and name in its `source`. Only what is stated is stored: a value a program proposes stays in
  that program's own document until a person confirms it, and a class or a dataset a method chooses is the method's.
- **The inventory beyond layered items** (drafts since 0.4; the definitions in the stable `common.json` say "Draft
  until spec 1.0."). So that the stored building is complete enough for a life-cycle assessment while an energy
  balance still reads its simple envelope, one building has two derivations: the envelope from walls, slabs, roof
  plates and openings, as before; and an inventory of everything built.
  - **Components** (`components` on a storey, or on a part for what spans storeys): columns, beams, footings, piles,
    stairs, ramps, railings, members, plates, coverings, and reinforcement a source models on its own (bars, meshes,
    tendons). Each has a `kind`, may belong to a wall, slab, roof plate or another component (`of`: a reinforcement of
    the column it lies in), has a `material` or a `construction`, and its shape as an extrusion (`body`: a profile, with holes for a
    hollow section, swept along a direction, [SOLIDS.md](SOLIDS.md)) or as the solid its import kept (`solid`), or
    only the quantities its source states (`quantities`). A component read from a source model holds the type it is
    an instance of there (a column family's type) in `sourceType`, apart from its own ids in `source`. A component is
    never an envelope surface.
  - **A curtain wall** is a wall with `facade: "curtainWall"`: its glazed fields, each to the axes of the members
    around it (to the wall's edge where nothing lies beyond) with the field's U-value (the pane's own as `glazingUValue`), are its openings, its
    spandrels its construction, its mullions and transoms components of kind `member` of the wall. A reader that does not know `facade` reads a wall with windows, which is
    right for the envelope. A covering (a suspended ceiling, a rear-ventilated cladding, a lining or floor build-up
    that does not insulate) is a component of kind `covering` and never enters a U-value; a layer that belongs to the
    thermal build-up goes into its item's construction. The storey's `floor` stays.
  - **A material's constituents** (`material.constituents`): what is mixed into it and is no layer of its own, the
    reinforcement of reinforced concrete, by its mass per m³ of the whole or its share of the whole's mass, or by a
    share its source does not say is of the mass or the volume (`fraction`), or by none its source states. Where a
    source names several materials of an item and none as the one the others are mixed into, the material is only its
    constituents (`constituentsOnly`): its own name is no further material. The
    material's own values stay the whole's, so a U-value is unaffected; a reader that works out masses or
    environmental figures must read them, and reports them where it does not. A material read from a source model
    keeps the name it has there in `source.texts`, also when a person renames it.
  - **Amounts as installed** (`installed` on the building): an amount of one material, what it covers (items, kinds
    of component) and its evidence, as delivery notes give it. For each item and material, a calculation takes the
    amount from exactly one source, the first that applies: delivered, then the item's geometry, then a quantity its
    source states, then what its method assumes; for a constituent, delivered, then, for reinforcement (a constituent
    of the `role` `reinforcement`), the item's components of kind `reinforcement` whatever their names, then the
    stated ratio times the item's own volume, then assumed; an item with modelled reinforcement assumes none. An entry covers its material in every item it covers, whether or not the item states
    it; its total is counted once, and a split per item is the method's, listed with its results. An item made of
    elements is counted by its elements; where only some carry plates, an element without one is counted by nothing
    the building states: its amount is open, and noted. Two deliveries of one material covering one item are an error, and so
    are two of the role `reinforcement`, whatever their names. A component whose extrusion has no valid section has no
    geometry: a quantity its source states counts, else the method assumes. So no amount is taken from two sources; where solids overlap, [SOLIDS.md](SOLIDS.md) "Limits" applies. An opening, in a wall, a
    roof or a dormer, holds no material: it is counted as a whole, by its product, by its area (its `outline`'s, else width × height, in m²)
    and its count, one; a curtain wall's field runs to its members' axes, and its members count as components.
  - **Building services** for a life-cycle assessment: lifts, escalators and tanks; a lift's usage category and
    efficiency class (VDI 4707-1), rated load, speed, stops and travel; the refrigerant any system holds, with its
    charge. `systems` hold what is on the plot, behind the building's meter. Generation outside the plot that the
    owner holds a share in or draws from (DIN SPEC 91606) is no system of the building: it goes into
    `offSiteGeneration`, with its ownership and connection, which no energy balance credits and no older reader reads.
  - **Kept solids.** Walls, slabs, roof plates, openings and components, like elements before them, may name the
    exact solid their plan state's import kept (`solid`). It is valid while the item's geometric fields, and what
    shapes its stored solid from outside it (a wall's openings, its storey and a roof that reaches below its top, a
    roof plate's roof openings and dormers),
    are as that import gave them; a quantity is then measured from it, else from the stored geometry, and every other
    derivation works on the stored geometry. Profiles are whole millimetres: a section that cannot be given within 1 %
    of its area, a curved profile and an oblique extrusion are kept as a solid or go with stated quantities.
- **Facts for a balance by zones** (drafts since 0.4). A non-residential building of several zones is balanced by
  DIN/TS 18599 zone by zone; the zones are derived from what the building states, never stored. A space states its
  use profile (`de:din18599-10:<edition>`), its `occupancy` (`low`, `medium`, `high`) and, where its profile has
  several cases of hot water, its `hotWaterUse` (names of the format's own, mapped in MAPPINGS.md). The systems state
  what they serve (`serves`, `feeds`) and what they are: a lighting system its lamps (`type`), `power`,
  `lightDistribution` and `lightingControl`; a ventilation unit its `heatingCoil`, `coolingCoil`, `humidification`,
  `humidityRequirement`, `airflowControl` and `variableAirflow`; a cooling unit, or a heat pump that also cools, its
  `type`, cooling output, `seer`, `compressor`, `compressorControl`, `condenser` and `chilledWaterTemperature`, and the
  emitters it feeds (`fanCoil`); a water heater its `type`; a heating plant its distribution's `balancing`,
  `pumpControl` and `circulation`, its emitters' `roomTemperatureControl` and `radiatorPlacement`, and how its
  generators share the load (`sharing`, `switchingOrder`); a hall, a room over 4 m, its decentral heater as a system
  of kind `hallHeater` (`type` `warmAir`, `darkRadiator`, `luminousRadiator` or `luminousIndirect`, `condensing`,
  `modulating`, one unit's `output` and their `count`, a warm-air heater's `fan`, `airCirculation`, `outlet` and
  `lowOutlet`, a radiator's `grade` or `radiationFactor`), or its own emitters on the heating water (`airHeater` with
  `motor`, `ceilingRadiantPanel` with `grade` and `wallDistance`). Openings state how their shading is moved (`shadingControl`),
  whether it redirects light (`lightRedirecting`) and whether their glazing is solar-control glazing (`solarControl`).
  The standard conditions of a use (set points, hours, outside air, illuminance, internal gains, hot water per m²) are
  the method's by profile and edition and are never stored; a fact a building does not state is left out, and a method
  takes its own reading for it and lists it with its results. A slab's layers run from its underside up, a wall's and a
  roof's from the outside in (`common.json` `construction`).
- **A building nobody has drawn** (a draft since 0.6). An older certificate or a survey often gives areas and U-values
  and no plan. A part then states its envelope as `surfaces`: each with its `kind` (wall, roof, window …), what lies
  behind it (`boundary`), its `area` in m² without the openings in it, the bearing it faces, its tilt, and its
  construction or `uValue`. The building may state its floor areas (`areas`), its `heatedVolume` and its `dimensions`
  (length, width, storeys and their height), each for all its parts together. A part has stated
  surfaces or a geometry, never both, and drawing the part removes them. These are facts a document gave, with that
  document as their evidence; areas a program works out from a geometry are still never stored.
  [`examples/reihenhaus-ohne-zeichnung/`](examples/reihenhaus-ohne-zeichnung/) is such a house.
- **A window below the ground** (a draft since 0.7). Many cellar windows lie behind a light well. The opening says so
  (`lightWell`, with the well's measures where they are known, else empty) and then borders on outside air with its
  whole area, although the wall around it borders on the ground. A light well is no dip in the ground. Where the ground
  itself lies lower along a facade, an area dug away or the stair down to a cellar door, `terrain` says so.
- **Facts, not results.** The model stores facts about the building, as entered or received. What a method works out
  from them is never stored in it, by any app: areas, quantities, the U-value of a layered construction, an energy
  balance, a life-cycle assessment, a roadmap's figures, a rating. A value that a product's data sheet states (a
  window's Uw, a heat pump's SCOP) is a fact, and so is a construction's U-value as a document states it (`uValue`),
  which a reader takes only where it cannot work the U-value out from complete layers. What was issued is kept as
  issued: a certificate or a renovation passport lies in `Versendet/` with its files, its registration and the figures
  it states, tied to the revision and the inputs it was made from, and a certificate received from someone else is a
  received file of type `certificate`.
  An issue's figures record that document. They are not inputs to another calculation.
- **Results beside the model** (a draft). A program that keeps what a method worked out writes a result record,
  `Ergebnisse/<app>/<title>/ergebnis.json` ([`result.json`](schema/bzf/1/result.json)): the figures per state, the
  documents they were made from (path → the hash of the document's canonical JSON, [HASHES.md](HASHES.md)), the
  method, the program and
  kernel version, how the program was set (`choices`) and what the method assumed where the model was silent
  (`assumptions`). Its program replaces it whenever it calculates again; nothing else writes it, and no document
  under `Daten/` refers to it.
  - **Current or stale.** A result is current while each document it names still has the hash it names, whatever
    else in the project changed since, and stale once one of them has another. Any reader can tell this without
    the program that wrote the result. Where a document it names is not there, as in a share that leaves a
    program's settings behind, the reader cannot tell and says so; it does not call the result stale. A result
    that names no documents is current only at its revision.
  - **Three places for a value.** A fact about the building is in the building document. A setting of the program
    is in the program's own document, which the result then names among its inputs, or in the result's `choices`.
    A value the method took because the model had none is in the result's `assumptions`, in words, for people to
    read and not for another program to calculate with. Since 0.4 (drafts) each can say how it came to be (`kind`:
    `stated`, `default`, `conservative`, `reading`) and, with `item` and `field`, where in the building document the
    missing or stated value goes, so a reader can point there; one assumption names one item, and `input` names the
    program's input the value went into.
  - **What a result is** (drafts of 0.4). `status` says whether it is `calculated`, a result as it may be issued, or
    `provisional`, answered for the time being while questions are open and never issued as it stands. `tags` name
    what its program's calculation rests on (the rules, the methods' editions, the scope it covers, its status, such
    as `status:pilot` for a program not yet validated) and `deviations` where it departs from those editions, each by
    the program's own ids, which its documentation explains. A reader shows them; a tag that says the program is not
    validated says the result is not for issuing.
  - **The energy a balance delivers** (drafts of 0.4). An energy balance's record may state, per state and month,
    the final energy the building takes in for its services (`delivered`: by system, carrier, service, part of the
    chain and technology, for a fuel on its calorific basis), before any of it is met by the building's own
    electricity and before a credit for it, and what its photovoltaic systems generate (`generation`), in kWh for the
    whole building, with the parts of its electricity a self-use moves into or out of the day (`dayDemand`); and the
    building's and its reference building's primary energy (`reference`, with `qpReferenceHighest` for the other end
    of the program's readings where a higher reference is the less favourable one), or why the program refused to work it out
    (`refused`, never read as rules without a reference building). For a non-residential building it may state QNG's
    modified reference building (`qngNwReference`, QNG Anhang 3.2.1.2 §2.2.1): the reference building the rules have,
    its heat from natural gas, each zone conditioned as QNG's Tabelle 12 says and no photovoltaics, with the final
    energy it takes in as `delivered` states the building's, before the benchmark's reduction factor, what was done to
    each zone, and its assumptions. A calculation of
    the same state that needs operational energy, such as a life-cycle assessment, may take them and names the record
    it took them from by its hash; how much of its own electricity the building uses depends on the demand that
    calculation adds, so it is that calculation's to state.
  - **Issued.** An issue names the result it issued by the hash of its canonical JSON (`versand.json` `result`), and
    that record is then kept as an object with the issue, as the issue's inputs are. The issue's figures are that
    result's figures.
  - **What a result shows.** That nothing changed since it was written (the hashes), and what it was made from and
    with. A program of the same version gives the same figures from the same inputs; another version or another
    program may differ within the method's tolerance. A result record does not show that its figures are right.
  - **Signatures** (a draft, [SIGNATURES.md](SIGNATURES.md)). A file `ergebnis.<name>.jws` beside a result record
    is a detached signature over that record's canonical JSON: a JSON Web Signature (ES256) that carries the
    signer's certificate. Several may lie beside one record. A signature states who signed and that the record is
    unchanged since, and nothing about that person's or organisation's entitlement to issue; whether the
    certificate is to be believed is the reader's decision. A writer that replaces a result record removes the
    signatures beside it, and a reader that does not verify signatures ignores them.
- **One state.** A building document describes the building as it stands, in every revision. Work under way belongs
  to that state: an item's `phase` says whether it stands and stays (`existing`), stands and is being removed
  (`demolished`) or is being built (`new`: a building in planning, an extension under construction). What is planned
  for later is not in the building document. It lies in a roadmap.

  What a calculation counts follows from the phase and from the moment it calculates for:

  | `phase` | The building as it stands | The state after a step, a target or a variant |
  |---|---|---|
  | `existing` | counts | counts |
  | `demolished` | counts | left out |
  | `new` | left out; where nothing stands yet, it counts | counts |
  | not stated | counts, and is listed | counts, and is listed |
  | a value the reader does not know | left out, and is said | left out, and is said |

  An item goes with the item it is in or part of (`host`, `of`, `within`): a window in a wall that is left out is left
  out with it. **Storeys and parts have no phase and follow their items.** A storey that has walls or spaces, of which
  no wall, space or slab counts, is not there: a storey yet to be built on top is not the top storey, and what lies
  below it keeps its roof or ceiling as its upper end. A part is not there where none of its storeys is and no roof
  plate, stated surface or dormer of it counts; its roof as drawn goes with it. A component in such a storey or part
  that does count still counts in the inventory. A method lists the storeys and parts it left out. Where nothing of
  the whole building would stay, there is no such state to calculate.

  A writer states the phase of every item. **Not stated is not `new`:** a reader takes the item as
  standing and a method lists that as its reading. Until 0.6 an absent phase meant `new`, and in a building document
  of schema version `1.3` or lower it still does. A writer that raises such a document to `1.4` therefore writes
  `new` on every item without a phase, or what it knows to be right.
  Take care in a building in planning: where everything is `new`, one item added without a phase makes the building
  stand, and then everything `new` is left out of it as it stands. `bzf check` says so.
  [`vectors/phases.json`](vectors/phases.json) has cases, and `bzf-states` the rule as a function (`counted`).
- **Changes over time.** A renovation roadmap doesn't copy the building per step: each measure lists its changes to
  the building document (a field set, an item added or removed, by id). Three rules keep a building and its roadmaps
  in step:
  1. The state after a planned step is the building document with the changes of every planned step up to it applied
     in order. A reader that shows a later state derives it this way and never writes it into the building document.
  2. A writer that marks a step `done` applies the step's changes to the building document in the same revision,
     after correcting them to what was built. The building is then again as it stands: what the step built is
     `existing`, and what it removed is no longer in the document. The revision names the step (`appliedSteps`), so
     its parent holds the building before the step. Where documents are exchanged without a store, the roadmap and
     the building are written together.
  3. A reader never applies a done step, whose changes are the record of what was done, nor a declined one.
     A renovation from before the building was recorded is a done step without changes.

  A measure can also change what only an app's own documents hold (a draft since 0.4): a value of the app's model
  that the building document has no field for, as a heating's hydraulic balance in an energy program's model. Such a
  change has the op `app` and names the app by its folder under `Daten/`; what it carries is that app's
  (`roadmap.json`, `$defs/change`). It never changes the building document. A reader that knows the app and has its
  documents applies it with the rest, by the same three rules. Any other reader keeps it as it came and treats the
  state after its step, every later state and the target as unknown: it derives no figures for them and shows none
  as if the change were not there; the roadmap's own data (steps, measures, what they affect, targets) it can still
  show. A writer that does not know the app does not mark such a step done. The measure's `affects` and
  `components` name what the change touches, for every reader. A reader that takes the figures depending on an app's
  changes from a result of a program that applied them may derive the state otherwise: the building's figures are
  its own, the app's are that program's. A change of a planned step that does not apply breaks the state after that
  step and every later state; it is never skipped. How a state is derived is the same for a roadmap's steps and for
  variants (below, "Deriving a state"). [`vectors/states.json`](vectors/states.json) has cases of which states a
  reader can derive.
- **Stages and models** (a draft since 0.4). A plan state says what its delivery is for (`stage`: `concept`,
  `permit`, `tender`, `bid`, `design`, `construction`, `asBuilt`, or a national stage with its country) and, where
  its files are exports of a model that arrives again and again, which model (`model`: the kind, the model's own id
  of itself such as an IFC project's GlobalId, the authoring application). A stage is not a `phase`: the phase says of
  one item whether it stands, goes or is to be built, the stage says of the whole delivery when in the work it was
  made. A model's ids are scoped by the model: the ids items have in a source are compared only with ids from plan
  states of the same model. A result names the stage its figures are for (`result.json` `stage`), copied from the
  plan state the building was last merged from, which it may name (`planState`).
- **Imports of a source model** (a draft since 0.4). When a newer version of a model arrives (a plan state of the
  same `model` as the previous import's), it is merged into the building as it stands, so that our corrections, the
  facts we filled in and everything that refers to an item by its id survive:
  1. *Ids are carried by the model's keys.* The new import's items take the ids of the previous import's items that
     hold one of their keys (`source.ids`; one item may hold several, so the match is by the intersection of key
     sets), or the id of an item an earlier import had whose key returns. One item whose keys spread over several is
     split, the part holding its first key keeps the id; several whose keys are now one item's are merged, it takes
     the id of the largest. Both go into `lineage`; where keys regroup among several items on both sides, each pair
     that shares most is the same item, and no lineage is written. Where no key matches, an item of the same kind and
     build-up lying where one of the previous import lay takes its id (`matchedByPlace`); a storey, a part or a
     construction of a name unique on both sides takes the id of that name's (`matchedByName`). Keys are never
     compared across models: a plan state of another model, or one that names none, is merged only where a person
     confirmed that it is the same building, and then matched by place and name only (`outcome.keysCompared:
     false`).
  2. *The merge is three-way*, field by field: the previous import is the base, the building as it stands ours, the
     new import theirs. What only one side changed is taken from it; what we filled in and the model never had stays.
     Where the model and we changed the same field differently, it depends on the source: a model read from IFC makes
     the field a conflict that names the model's value (`model`) and puts it first, so every reader calculates with
     the model's value until a person settles it, and keeps every value of ours; other sources (LoD2, a house typed
     by its dimensions) keep our edit, which sits on top of them. Evidence goes with the value it proves.
  3. *An item we removed stays removed*, while the model has it, when the model drops it and when its key returns
     (`excluded`).
  4. *Nothing of ours is dropped.* An item the model no longer has leaves the building; what we had added to it (the
     fields we filled in or corrected, the items we drew in it) is kept in the import's `outcome.orphaned`, carried
     into each newer import's outcome, and merged on it again when its key returns. A person may apply it to another
     item or discard it; the revision that does so records it (revision.json `settledOrphans`). An import document is
     never rewritten: results name it by its hash. What we drew that refers to a dropped item otherwise (its
     construction, the room it lies within) stays and is listed (`outcome.references`).
  5. *What happened is written once,* in the new import's `outcome`: per item its state after the import (`live`,
     `conflict`, `excluded`, `orphaned`, `gone`) and what happened (`new`, `changed`, `matchedByPlace`,
     `matchedByName`, `returned`, `split`, `merged`, `settled`, `dropped`), with the fields concerned. An item not
     listed is live and unchanged. What refers to an item from outside the building (a calculation's assignments)
     follows the carried ids, and `lineage` for splits and merges.
- **Variants** (a draft since 0.4). A variant, `variants/<id>.json`, is a named list of changes over a building in the
  roadmap's change ops: an alternative to compare, where a roadmap's steps follow one another in time. Three rules
  keep a building and its variants in step:
  1. The state of a variant is its base state with its changes applied in order. Its base is the building as it
     stands; or, with `base`, the state after a step of a roadmap of the same building, or another variant's state.
     A reader that shows it derives it this way and never writes it into the building document. A result's figures
     for it name the variant's id as their `state`, and the result names among its inputs the documents the
     derivation read: the variant, every variant it rests on through `base` up to and including an adopted one (whose
     own base the derivation does not read, since its changes are in the building), and the roadmap of a step one of
     them rests on.
  2. A variant is open (`status` left out), adopted or dropped; these are stored. Whether an open variant is
     **broken** is not stored but derived: it is broken where a change does not apply to its base state (a `set` or
     `remove` whose target is gone, an `add` into an item that is gone, an `add` of an item its base state already
     holds, as after a sibling variant was adopted), where an item in `affects` is gone, where its state leaves a
     reference without its item or its building breaks the building document's own rules (below, "Deriving a state";
     nothing is removed along with it), or where its base has no state (a declined step, a dropped or broken
     variant). A reader derives no figures
     for a broken variant, says why, and keeps it as it is; it is open again once the item returns or a person
     re-points or removes the change. A broken variant is no error of the document; a `base` that is not in the
     project, is of another building or leads back to the variant is one, as a roadmap naming an id no document has
     is. A variant whose changes the reader cannot apply (an `app` change of an app whose documents it lacks, a newer
     op), or of a status it does not know, has an unknown state, as a roadmap's step has; what the reader cannot tell
     comes before what breaks, since a document one cannot read whole cannot be called broken.
  3. A writer that marks a variant adopted applies its changes to the building document in the same revision, as for
     a step it marks done, and its `app` changes to the apps' documents; the revision names it (`appliedVariants`,
     `revision.json`), so its parent holds the building before. A writer that does not know the app of an `app`
     change does not mark the variant adopted. The variant is then kept as the record of what was chosen and never applied again; an id in
     its changes may be gone. A variant over another one is adopted only once its base is part of the building as it
     stands: the base is adopted, or a step that is done, or there is none. The base of a variant over an adopted variant, or over a done step, is the building as it
     stands. A dropped variant is kept and never applied.
- **Deriving a state** (a draft since 0.4). The state after a roadmap's step and a variant's state are derived the
  same way, and [`bzf-states`](tools/states/) is this rule as a library:
  1. *The changes.* `set` writes a member of the item named by `target`: `field` is the member's name, or, beginning
     with `/`, a JSON pointer (RFC 6901) within the item, whose parent must be there and whose array index must be
     there (no `-`, no leading zero, no member without a name); a value `null` takes the member out. A layer is
     named by its own id as the `target`, which stays right when layers are put in or taken out before it; a pointer
     by index does not. `was` says which value the change expects to find (`null`: none), compared as canonical JSON:
     where another is there, the change does not apply and the state is broken, so that a change made for 10 cm of
     insulation is never applied to 20. A writer states `was` wherever a pointer goes through a list. An `id` is never
     set, by name or by pointer at any depth. `add` puts `item` at the end of the list `list` of the item `into`
     (the list is made where the item has none). `remove` takes the item out of the building with everything it
     holds (a storey's walls, a construction's layers); an item that names it is not removed. One change never
     brings one id twice, nor an id the state already holds elsewhere. A member of a change that its op does not
     name never changes what the op does: a change that would is a newer op.
  2. *What breaks a state.* After the changes of each variant of a base chain and of each planned step, the state is
     broken where it leaves a reference without its item that the building as it stands does not leave: an item
     named by `of`, `host`, `construction`, `frontConstruction`, `cheekConstruction`, `roofConstruction`, `floor`,
     `within`, `on`, `location`, `between`, `serves`, `feeds`, `elements` or `items` that is not in the state;
     where an id is held by two items that the building as it stands does not hold twice; and where its building
     breaks the building document's own rules (its schema, and what `bzf check` calls an error of a building) that
     the building as it stands does not break. A broken state breaks every state over it: the variants over it and
     the steps after it.
  3. *What a reader cannot tell.* A building, variant or roadmap of a major version the reader does not read has no
     state it can derive, the building as it stands included; nor has a variant or roadmap whose members the
     derivation reads (`changes`, `base`, `affects`, `steps`, `measures`) are not as its schema says, or whose `id` is
     not its file's (broken). A state whose changes leave a value of a closed set, or a member, that the reader's
     edition of the building's schema does not name, at a place they wrote, is unknown to that reader: a state is its
     difference to the building, and a difference the reader cannot read is no state it can show. A private member
     (`<vendor>:<name>`, "Private names") is no such difference: it says nothing to other readers. Within a variant
     and over a roadmap's steps up to the one asked for, anything the reader cannot tell makes the state unknown,
     whatever else fails in it.
  4. *What the state rests on.* The documents the derivation read, each once: the building, the variants met through
     `base` (an adopted one too, not what lies under it), the roadmap of every step met. A result's `inputs` names
     these, so that it goes stale when one of them changes and only then.
- **Values back into the source model** (a draft since 0.4). A program that has worked out values per item for a
  building read from a source model (a GWP per wall, a U-value per wall type, a dataset per material) writes them in a
  table beside its result record, `bauteilwerte.json` ([`item-values.json`](schema/bzf/1/item-values.json)), and the
  record names the table by hash in `files`, so that the record's staleness and its signatures cover it. The table
  names the model and the plan state whose keys it carries, and has rows of three kinds: per element (our item, the
  element's ids in the model, and, where one of our items holds several of them, `share`: how the row got its
  amounts, the item's `whole` on one row, the source element's `own`, or split `byVolume`), per type (our construction,
  or the components sharing a type, which each hold the type's ids and name in `sourceType`; the type's ids or name)
  and per material (its name in the model, the elements using it). A value goes to the most general row where it is
  the same for every instance; a value is `{value, unit, kind}`, its kind `fact`, `choice`
  or `result`; a `mapping` names, per value, the parameter or property it goes to in a target. An item of ours that
  the model never had is listed and not written. The values are what a method worked out or took (its results,
  the choices it was made with and the facts it rests on), as the record's figures are: never part of the model,
  never inputs to another calculation. While its result is current, a reader checks each key against the `source.ids`
  of the item or construction it is written for, or the `sourceType.ids` of the components a type row names. A
  writer into the model checks that the model is still the plan state's version.
- **Other major versions.** Each schema describes major version 1 of its document (`"schema": "1.x"`, store format
  `bzf/1.x`). A document or revision of another major version is only required to say which, and a reader opens the
  project read-only.

## Privacy

Every document under `Daten/` has a class (`x-bzf-class` in its schema; the apps' own documents by the root's
`classes`):

- **building**: the building, its plan states and imports, roadmaps, variants, consumption, the list of received
  files, result records and the tables beside them. A received file has a class of its own (`received.json` `class`).
  Shared with another
  organisation only with the owner's consent, which the issue that passes them on names (`versand.json` `consent`).
  Even these can be personal data: a home's address, plans, photos and consumption relate to the people living in it.
- **party**: people and organisations, their contacts and consents. Never leaves the organisation that holds it.
  Building documents name no person; revisions name writers by opaque ids only.
- **commercial**: costs, prices, funding amounts, fees. Never leaves the organisation that holds it, so a roadmap
  shared with a trade goes without its costs.

An object can be purged from the store (a GDPR erasure, a wrong building's plans): its file is deleted and a tombstone
records that (`revision.json` `$defs/purged`), so readers show it as removed rather than missing.

## Compatibility rule

These rules apply from specification edition 0.x onward. A reader or writer of bzf/1:

1. MUST keep every field and every value it doesn't know, at every level of every document and revision, and MUST
   write them back unchanged. A known value with fields it doesn't know is kept with them.
2. MUST open a project, document or revision of a newer major version read-only, and MUST NOT refuse it.
3. MUST NOT migrate a document on opening; a document is written in a newer version only when it is changed.
4. SHOULD record in the root's `needsEdition` the lowest specification edition whose reader understands everything in the
   project, once something needs a newer one than the schema versions say. A reader of an older edition
   opens the project read-only and says why.
5. MUST name what it does not understand. A calculation lists with its results every member and every value of the
   building, or of the part of it the calculation is about, that it does not know, and every item it left out for
   its phase. Keeping a fact is not the same as having counted it.

Versions: the store format (`bzf/1` in the project file and every revision) changes with the folder or the store; each
document's `schema` (`"1.0"`) changes with the document, a minor version only adding; the spec edition (`0.6.0`
now) changes with the text, a patch edition never changing a schema. A stable schema changes only by additions within its major version. Which edition brought which
document version: [VERSIONING.md](VERSIONING.md), "Document versions".

## Checking

Install the Rust toolchain specified in `tools/rust-toolchain.toml`, then run from this repository's root:

```sh
./check.sh
```

This checks schema validity, reference resolution, extensibility, positive and negative document fixtures, and the
fictional examples, including references between renovation measures and costs, that the documents the
additions of 0.4.0 touch are still valid against the schemas of 0.3.0, those 0.5.0 adds against the schemas of
0.4.0, those added since 0.6.0 against its schemas and every example against the schemas of 0.5.0, so that a reader of
the edition before reads them,
and that no name the last released edition typed is gone (VERSIONING.md). Schema references are registered
locally; validation does not fetch schemas from the internet. Rust dependencies may need downloading on the first run.
The check does not require any Bauzertifikate application or private repository.

The optional `BZF_DOCUMENTS` environment variable points to implementation-generated fixtures. The fixture layout
is described in `tools/check/tests/documents.rs`; without it, the independent schema and example tests still run.

### The `bzf` program

`tools/bzf` is a program for a project of your own, and a library (Rust) with the same rules. It needs no
Bauzertifikate app, account or service and fetches nothing.

```sh
cargo install --locked --path tools/bzf     # or: cd tools && cargo run -p bzf -- <command>

bzf check "examples/Haus am Hang.bzf"       # a folder or a .bzf file
bzf pack --share examples/haus-am-hang "Haus am Hang.bzf"
bzf unpack "Haus am Hang.bzf" haus
bzf hash examples/haus-am-hang/Daten/received.json
bzf verify examples/haus-am-hang/Ergebnisse/Energieberatung/Energieausweis/ergebnis.json
```

| Command | What it does |
|---|---|
| `bzf check <folder \| file.bzf>` | Checks the project file, every document under `Daten/` against its schema, the references between documents, what a document says against itself that its schema cannot catch (a layer's parts that do not add up to it, a hot-water share above its amount, a component's profile that is no simple ring, two deliveries of one material for one item, a kept solid its import does not hold, a roof plate thicker than its layers, stated surfaces beside a geometry, an opening's outline that does not fill its box, a reference to an item of another kind, holes that do not fit their space, a result that does not say which building it is of, a shading control or light redirection on no shading, a coil or humidifier on an exhaust unit, an import's outcome naming an item no document has or orphaned keys no earlier import of its model held), each variant (open, broken and why, adopted, dropped; a base that is not there or leads back to it), each result (current, stale or not to be told; its signatures; the files it names and their hashes; its tables of values per item against their plan state and the project) and each issue (its result and inputs). Notes, without calling them errors, items without a `phase`, ids with upper-case letters, members and values this edition does not name (but private names), and changes that go through a list without `was`. Ends with 1 if a rule is broken |
| `bzf pack [--history \| --share [--photos] [--consent <id>]] <folder> <file.bzf>` | Writes the folder as one `.bzf` file: a snapshot without the store, `--history` with it, `--share` only what may leave the organisation: with `--photos` the photos too, with `--consent` no more than that consent covers |
| `bzf unpack <file.bzf> <folder>` | Unpacks into a folder that is new or empty, refusing what the rules for reading refuse |
| `bzf hash <document.json>` | The hash that results and issues name the document by ([HASHES.md](HASHES.md)) |
| `bzf sign <ergebnis.json> --name … --key … --cert …` | Signs a result record ([SIGNATURES.md](SIGNATURES.md)) |
| `bzf verify <ergebnis.json>` | Verifies the signatures beside a result record and names who signed. Ends with 1 if one does not hold |
| `bzf solids <folder \| file.bzf \| building.json> [--building <path>]` | The solids of a building document by [SOLIDS.md](SOLIDS.md), as JSON in the format of [`examples/solids/`](examples/solids/); in a project with several buildings, `--building Daten/buildings/<id>.json` names one |
| `bzf version` | The specification edition the program checks by |

It ends with 0 when all is well, 1 when a rule is broken or a signature does not hold, and 2 when it could not
do what was asked (a file missing, a wrong argument). What `bzf check` does not check yet: the store under
`.bauzertifikate/` (objects against their hashes, revisions, heads) and the contents of the apps' own documents,
which it lists as notes.

The check also covers the expected solids in [`examples/solids/`](examples/solids/): each solid closed and looking
outwards, lying where the building document puts its item, every item covered or its absence explained by a rule,
and the volumes compared with figures worked out by hand. It does this twice: without any implementation of the
rules, and with the reference implementation in [`tools/solids`](tools/solids/) (the library `bzf-solids`), which
makes each file again from its building document within the tolerance. [SOLIDS.md](SOLIDS.md) has the rules and the
tolerance; where the library and the text differ, the text is the rule. The rule of where an amount of the
inventory comes from, and whether a kept solid counts, is the library `bzf-inventory` in
[`tools/inventory`](tools/inventory/), which `bzf check` uses; its [README](tools/inventory/README.md) says what each
of its functions answers. How a state of a building is derived (README, "Deriving a state") is the library `bzf-states` in
[`tools/states`](tools/states/), by which `bzf check` tells a project's variants; its cases are in
[`vectors/states.json`](vectors/states.json); which items count in a state is its function `counted`, with
[`vectors/phases.json`](vectors/phases.json).

[`examples/haus-am-hang/`](examples/haus-am-hang/) is a fictional house of 1968, partly improved (windows and 10 cm
on the top ceiling in 2005), with its ground slab, an unheated attic stated as a storey of its own, a gas boiler of
1994, consumption, an issued certificate, renovation steps, costs and consent records, three result records, one of them made with a
program's settings document and signed by a made-up Energieberater, one by a made-up service that says what it is
(`status`, `tags`, `deviations`) and names each assumption by its `kind`, `item` and `field`; their figures are
illustrative. `examples/Haus am Hang.bzf` is that project as
`bzf pack --share` writes it: the building, without the people, the costs and the issues.
[`examples/werkstatt-am-bach/`](examples/werkstatt-am-bach/) is a fictional workshop of 1995, a building document
only, drawn for the solids' rules: inner walls, a separation line, a monopitch roof plate with an overhang. Its rooms
carry their uses, and it shows the facts of 0.4 a life-cycle assessment takes: an office stated by its area, layer
ids, a product's declarations, evidence. It states no plant and is no example for an energy balance; its
[README](examples/werkstatt-am-bach/README.md) says so, and Werkstatthalle am Bach below is the hall for one.
[`examples/anbau-mit-gaube/`](examples/anbau-mit-gaube/) is a fictional house of 1975 with an Anbau of 1998, a
building document only: the wall between the two parts with a door through it, a roof window, a light dome on the
Anbau's flat roof and a shed dormer, and its heating: a gas condensing boiler with a hot-water store and
radiators. [`examples/buero-am-kanal/`](examples/buero-am-kanal/) is a fictional office
of 2027 read from an IFC model: two plan states of one model (bid and design) with their imports, the second
merged under what people had added (a window's U-value both corrected and changed by the model, left as a conflict
that a person has since settled by the manufacturer's declaration; the building as the merge left it, conflict and
all, is [`examples/conflicts/buero-am-kanal-index-b.json`](examples/conflicts/buero-am-kanal-index-b.json);
a column the model dropped, its stated reinforcement kept as orphaned; a curtain-wall field split in two), a joined
wall that holds two of the model's elements, its inventory (precast columns with a stated reinforcement ratio, footings and a ground slab under
one delivery of reinforcing steel, a stair kept as its import's exact solid, a suspended ceiling, a roof pavilion
with a curtain wall, a lift, a heat pump with its refrigerant), two variants (the second over the first), and a
life-cycle result with figures for the building and each variant and its table of values per item.
[`examples/buero-am-markt/`](examples/buero-am-markt/) is a fictional office of 2027 with drawn rooms and their use
profiles, its heating, a meeting room's unit, a split unit, lighting with its control and blinds with theirs; its
README names the zones a DIN/TS 18599 balance is expected to form from it.
[`examples/buero-im-angebot/`](examples/buero-im-angebot/) is a fictional office at bid stage: storeys, an envelope
and a room programme of stated spaces, the least a building states for a first balance by zones.
[`examples/werkstatthalle-am-bach/`](examples/werkstatthalle-am-bach/) is a fictional workshop hall of 2008 under a
monopitch roof, heated by water-fed air heaters on a gas boiler, with the master's office drawn within the hall under
a ceiling of its own; [`examples/logistikhalle/`](examples/logistikhalle/) a fictional warehouse of 2015 under a flat
roof, heated by gas dark radiators. Their READMEs name the zones a DIN/TS 18599 balance is expected to form.
[`examples/reihenhaus-ohne-zeichnung/`](examples/reihenhaus-ohne-zeichnung/) is a fictional terraced house of 1978 known
only by the areas and U-values of an earlier certificate. People,
projects and records in the examples are fictional. Referenced photographs, plans, invoices and issued PDFs are not
included.

## The EPBD proposal: bzf-epbd

[`schema/bzf-epbd/0.1/dataset.json`](schema/bzf-epbd/0.1/dataset.json) describes a standalone exchange dataset for
building, certificate and renovation-passport information. It is an experimental BZF proposal inspired by the EPBD,
not a claim of official standardization or certification. Its mapping to BZF is documented in [MAPPINGS.md](MAPPINGS.md).

The format identifier is `bzf-epbd/0.1`. Text has a `language`, monetary values have a `currency`, and national
identifiers carry a country prefix. Version 0.1 carries the current certificate, passport and assessments, not their
history. The examples in [`examples/bzf-epbd/`](examples/bzf-epbd/) contain a typical and a fully populated dataset.
The tests validate both and check that every example field is declared in the schema.

## Licences

| Part | Licence |
|---|---|
| Specification and documentation | [CC BY 4.0](LICENSES/CC-BY-4.0.txt) |
| JSON Schemas, IDS definition and example data | [CC0 1.0](LICENSES/CC0-1.0.txt) |
| Code in `tools/`, scripts and CI configuration | [Apache-2.0](LICENSES/Apache-2.0.txt) OR [MIT](LICENSES/MIT.txt) |

The reference implementation of [SOLIDS.md](SOLIDS.md) in `tools/solids`, the inventory's rule in `tools/inventory`
and the derivation of states in `tools/states` are code in `tools/` and under the same licences, Apache-2.0 OR MIT.

Attribution for the documentation: Bauzertifikate contributors. The same terms apply to contributions to each part.
The repository's licences do not change the ownership or licences of real building data stored in BZF files.

BZF is the format's public name. `.bzf` is the extension of a project in one file, and `.bzfproj` that of a project
folder's project file. Independent implementations may describe their BZF support. Forks should identify their changes and must not imply that they are official Bauzertifikate releases.

## Kurzfassung

BZF (Bauzertifikate Format) ist ein offenes, versioniertes Gebäudedatenformat. Es beschreibt Gebäude, Bauteile,
Anlagentechnik, Sanierungsschritte und ausgestellte Dokumente als JSON. Andere Programme können es unabhängig von
Bauzertifikate lesen und schreiben. Ein Projekt liegt als Ordner vor oder als einzelne Datei `<Name>.bzf`. Das
Gebäudedokument beschreibt das Gebäude immer so, wie es steht, gezeichnet oder nur mit Flächen und U-Werten; geplante Sanierungsschritte stehen im Fahrplan.
Die Schemas und Beispiele sind frei verfügbar; Beiträge und Forks sind willkommen.
Mit dem Programm `bzf` in diesem Repository lässt sich ein Projekt prüfen, packen, entpacken und ein Ergebnis signieren.
Die Spezifikation ist in Version 0.6.0, mit ausdrücklich gekennzeichneten stabilen und vorläufigen Teilen.
