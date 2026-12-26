# The solids of a building

A draft part of the spec (CC BY 4.0). A building document stores walls as lines with a build-up, slabs as outlines
with a top, roof plates as outlines in a plane, openings as a place in a wall or a roof, dormers by their outline
and roof shape, and components (since 0.4) by an extrusion. This text says which solid each of
them is, so that every program that draws, exports or measures a building from the same document works on the same
bodies. It belongs to [`building.json`](schema/bzf/1/building.json) and is a draft as that schema is.

Solids are derived. A project never stores them ("Facts, not results" in the [README](README.md)); a program makes
them from the building document when it needs them. The expected solids of the example buildings are published in
[`examples/solids/`](examples/solids/) as test data, and `./check.sh` checks them. A reference implementation of
these rules is published beside them (see "A reference implementation").

## Limits

The rules cover what the model holds today, and no more:

- **Straight walls.** A wall is a straight line in plan with vertical faces. There are no curved or leaning walls.
- **Planar roof plates.** A roof plate is plane, with one thickness. So is every element's plate.
- **Rectangular openings.** An opening is a rectangle in its wall's elevation, through the whole thickness. One with
  an `outline` (a round or slanted window, since 0.6) is cut as its box, width × height, all the same. Its own area is
  its outline's.
- **A light well has no solid.** An opening's `lightWell` (since 0.7) says that it lies behind one. The opening cuts its
  wall as any other, and the well is not built.
- **Rooms are no solids.** A space's `holes` (since 0.6) change its area and volume and no item's solid.
- **A roof as drawn has no solid.** `part.roof` is the roof's outer surface, also where `roofConstruction` or a
  slope's `construction` says what it is made of. Only a roof plate is built.
- **Ends are decided in plan.** How a wall ends at another depends on their lines and build-ups, not on their
  heights: a low wall is mitred with a high one as two walls of one height are.
- **A wall stays in its storey.** It never reaches above its storey's top. A gable's triangle above the top storey
  is a wall only if a storey holds it.
- **No trimming beyond these rules.** Solids of different items may overlap: a slab drawn out to the walls' lines
  shares its thickness with the walls under it, and a roof plate's edge can lie in a wall's top (see "The roof over
  a wall"). Quantities taken from the solids count such a volume twice unless the program taking them decides
  otherwise.

## A solid

A solid is a list of plane faces in the project's frame, in millimetres. A face is a list of rings of corners: its
outline first, then its holes. The first point of a ring is not repeated at its end.

- A solid is **closed**: every edge is walked once by one face and once, the other way, by another. So exactly two
  faces meet at every edge.
- Its faces look **outwards**: seen from outside, a face's outline runs counter-clockwise and its holes run clockwise.
- A plate without thickness is no solid. It is a surface, marked `sheet`, with one face.

## Walls

A wall with `kind` `separation` is a boundary between rooms and has no solid. Every other wall is built. A built
wall's solid comes from its line, its placement and its construction; the storey gives its bottom and top.

**A wall between two parts.** A wall with `between` is one half of the wall between two abutting parts. Its partner
is the wall of the other part that its `between` names, where that wall names it back. A writer places each half on
its own part's side, its face on the shared line, by its placement (`offset` and `sense`); these rules take the
placement as it is and move no half. Each half holds its own part of the wall between the parts: half of one inner wall
each, or each its own where they differ, as a new wall built against an old one. Seen from either part, the wall
between them is that part's half from its room to the shared line, then its partner's from the shared line to the other
part's room. A half says `exterior: false`: it faces the other part, not outdoor air. A stretch of a half that its
partner does not cover faces outdoors. For its ends (below) a half counts as an exterior wall.

**Faces.** The thickness is the sum of the construction's layers (stored in metres, taken in millimetres). The first
face lies `offset` mm from the line, to the left seen from the line's start where positive. The second lies the
thickness further, to the `sense` side. Where the middle between the two faces lies within 1 mm of the line, the wall
is centred on the line exactly: an inner wall of 145 mm drawn on its axis with an offset of −73 has its faces at
−72.5 and +72.5.

**Ends.** Each end of a wall is cut square to its line or along a mitre.

- It is mitred where exactly one other wall of the storey has an end within 5 mm of this end, and the two do not
  run exactly in line. Separation lines and walls made of elements do not count as that other wall. The cut runs
  through the two points where the walls' faces meet: the first wall's face on one side of the corner with the
  other's face on that side, and likewise on the other side. Both walls are cut along the same line, so their
  footprints close the corner without overlapping.
- It is square where no wall or several walls end there, where the two walls run in line, and where a mitre point
  would lie farther from the end than three times the thicker wall's thickness (a very sharp corner).

The corners of the footprint that results are rounded to whole millimetres. A face at 4072.5 therefore stands at
4073, which is the reason for the corner tolerance below.

**Square ends that run into another wall.** A wall drawn up to another wall's line would stand inside that wall. A
square end is therefore cut back to the point where the wall enters the other wall's footprint:

- an inner wall, where it runs into an exterior wall, or into an inner wall that runs on past the end (both ends of
  that wall's line lie farther from this end than its thickness plus 5 mm);
- an exterior wall, where it runs into an exterior wall that runs on past the end.

Here, as an exterior wall, counts a wall with `exterior` or with `between`.

A wall that is cut back to nothing, because it lies within a wall running past it, has no solid.

**Bottom and top.** The bottom is the wall's `bottom`, else its storey's `level`. The top is the wall's `top`, else
the storey's level plus its height. The storey's height is its `height` where that is above zero, else the distance
up to the next storey's level, else 2500 mm.

**The roof over a wall.** The roof only ever cuts a wall lower than its top. Over each point of the wall's
footprint, the roof stands at the lowest of:

- the lower faces of the part's roof plates (`roofs`). A plate's lower face is its outline moved `thickness` mm
  against the plane's normal, and it counts over its own outline in plan, less the plate's holes moved the same way.
  A point within 0.5 mm of the outline's edge is over it.
- the part's roof as drawn (`roof`): for a shape, the lowest of its planes over the point; for faces, each over its
  region.
- over a dormer's outline in plan, the dormer roof's lower face (see "Dormers"). The part's plates and its roof as
  drawn do not count there, whichever plate the dormer names as its `host`. This holds for each dormer that has a roof
  by the rules under "Dormers".

A roof opening's cutout is no hole of its plate here: a wall under a roof window is cut by the plate as if the plate
were whole.

A roof face counts only where it stands more than 1 mm above the wall's bottom. A wall that stands on a plate (a
parapet on a flat roof) or rises through one is not cut by that plate. The cut is exact across the wall's thickness:
under a sloping plate the wall's top slopes with it.

Only a plate's lower face cuts. Where a sloping plate's edge lies over a wall, the strip between the plate's
upper outline and its lower one is not under the lower face, so the wall stands to its top there and shares a wedge
with the plate. In the first example this strip is 89.5 mm wide along both eaves walls of the upper storey.

**Openings.** An opening with a width and a height above zero takes a box out of its host wall: across the whole
thickness, from `offset` to `offset + width` along the line from its start, and from the storey's level plus `sill`
up by `height`. The opening's own solid is the part of the wall's solid the box takes out. Where the roof cuts the
wall lower than the opening's top, the opening's solid ends under the roof too.

**An opening in a wall between parts.** A door or window between two parts goes through the whole wall between them,
and is recorded once, in one of the two halves. An opening whose host has a partner (`between`) takes the same box
out of the partner as well: the same stretch in plan, from `offset` to `offset + width` along its host's line, and the
same heights, from its host's storey's level plus `sill` up by `height`, across the partner's whole thickness and
within the partner's bottom, top and roof. Its own solids are what the box takes out of each of the two walls: one in
its host, standing in the host's part and storey, and one in the partner, standing in the partner's part and storey. A
partner the box misses keeps no solid of the opening. Two openings over the same stretch, one in each half, would each
cut both halves: four solids where one door stands. `bzf check` reports them.

**Layers.** Each layer of the construction has a solid of its own, made as the whole wall is: the layers follow one
another from the first face to the `sense` side in the construction's order, each with the wall's ends, bottom, top,
roof cut and openings (a partner's openings included). A layer thinner than 0.5 mm, or with a face shorter than 1 mm
after the ends are cut, has no solid. A layer's material is its material's name, else the construction's name.

## Slabs

A slab's solid is its outline less its holes, from `top` down by its construction's thickness. A slab without a
construction, with a thickness of zero or with an outline of fewer than three corners has no solid.

## Roof plates

A roof plate's solid is its plate: the outline and holes in the plane's own coordinates, reaching `thickness` mm
against the plane's normal. The side faces stand at right angles to the plane. The plate's own `thickness` counts,
not its construction's. A plate with a thickness of zero is a surface (`sheet`). A roof opening or dormer that names
the plate as its `host` cuts its rectangle or outline out of the plate (where the plate is not made of elements).

## Roof openings

A roof opening (`roofOpenings` on a part) with a width and a height above zero is a rectangle in a roof plane, centred
on the point of that plane directly above `at`. `width` runs along the plane's horizontal direction (along the eaves),
and `height` up the slope in the plane. Only on a plane that is exactly horizontal does `width` run at `angle` degrees
counter-clockwise from the x-axis, with `height` at right angles to it. On any other plane `angle` is ignored, also on
a flat roof laid to a fall.

- Where `host` names a roof plate of the part (not made of elements), the rectangle lies in that plate's plane. The
  opening is the plate's thickness deep, its sides at right angles to the plane, and its rectangle is cut out of the
  plate's solid. An opening not wholly within the plate's outline (to 0.5 mm), or reaching into one of its holes, has
  no solid (`noBody`) and cuts nothing: no notch is made. Where the host plate has no solid of its own, the rule is
  `host`.
- Where `host` is absent, the opening lies on the part's roof as drawn (`roof`), on the lowest of its planes over
  `at`, as a surface (`sheet`). Where the part has no roof as drawn, or `at` lies beyond it, the opening has no solid
  (`noBody`), also where the part has plates.

## Dormers

A dormer (`dormers` on a part) sits over its `outline` in plan, four corners counter-clockwise: edge 0 to 1 is the
front wall's outer face, 1 to 2 the right cheek, 2 to 3 the back where it meets the roof, and 3 to 0 the left cheek.
The outline is a rectangle to within 1 mm: the right cheek at right angles to the front, and the last corner where the
first corner and the right cheek put it. Other outlines have no rule yet. A dormer whose outline is no rectangle has
no solid (`noBody`), and `bzf check` reports it. Its roof's upper surface follows from `kind`, `eaves` and `top`, each
plane over its region of the outline:

- `flat`: horizontal at `eaves`, over the whole outline.
- `shed`: one plane over the whole outline, rising from `eaves` along the front edge to `top` along the back edge.
- `gable`: two planes rising from `eaves` along the two cheeks to a ridge at `top` from the front's midpoint to the
  back's, each over its half of the outline.
- `hip`: a front plane rising from `eaves` along the front edge to an apex at `top`, `hipRun` (by default half the
  front width) back from the front's midpoint, over the triangle of the front edge and the apex; and two planes rising
  from `eaves` along the cheeks to the apex and the back's midpoint, each over its side of the line between them.

A dormer whose heights contradict its kind has no solid (`noBody`): a `flat` one whose `top` is not its `eaves`; a
`shed`, `gable` or `hip` one without `top`, a `shed` one with `top` under `eaves`, a `gable` or `hip` one whose `top`
is not above `eaves`; a `hip` one whose `hipRun` is not above zero or reaches past the back.

Its solids:

- **Dormer roof** (`kind` `roof`, on the dormer's id): over the outline in plan, with vertical sides. Over each region
  it reaches from the region's upper plane, z = a·x + b·y + c, down to that plane lowered by t·√(1 + a² + b²), where t
  is its `roofConstruction`'s thickness. That is the thickness taken along the plane's normal. All its regions make one
  solid. Where it has no roof build-up it is a surface (`sheet`) of its upper planes.
- **Dormer walls** (`kind` `wall`, on the dormer's id): one solid of the front wall and both cheeks, with no solid for
  their layers. The front is as thick as `frontConstruction`, inside edge 0 to 1. Each cheek is as thick as
  `cheekConstruction`, inside its edge, and runs back to the line of the back edge (2 to 3). Where the front and a cheek
  are both built, they meet along the line through the crossing of their inner faces: a mitre at each front corner. A
  side whose build-up has no thickness is not built, and the other side then runs to the outline's corner.
  - They rise from one plane: `bottom` (level) where given; else the lower face of the `host` plate (its plane moved
    its thickness against its normal); else, for a dormer without `host`, the lowest lower face of the part's plates
    over the outline's centroid in plan; else the lowest plane of the roof as drawn over that centroid. Where none of
    these exists, the dormer has no walls.
  - They end under the dormer roof's lower face over each point, and lack what the dormer's openings take out.
- **Dormer openings** (`kind` `opening`, each on its own id): each opening with width and height above zero cuts a box
  through its wall (`front`, `right` or `left`). The box runs from `offset` to `offset + width` along the outer edge
  from that side's first corner (front from corner 0, right from corner 1, left from corner 3), and from `bottom` up by
  `height`. Its own solid is what that box takes out of the dormer's walls.

Over a dormer's outline in plan, the part's roof is cut away: every plate and the roof as drawn, whichever plate `host`
names. The dormer's roof stands over the walls of the part's storeys underneath instead (see "The roof over a wall").
Where `host` names a roof plate (not made of elements), the outline, its corners put vertically onto the plate's plane,
is cut out of that plate's solid. Where the outline reaches over the plate's edge, the cut is a notch.

## Components

A component (`components` on a storey or a part: a column, a beam, a footing, a member, a covering) whose `body` is
an extrusion has one solid: the region its `profile` encloses, in the plane through `at` at right angles to
`direction`, swept along `direction` (straight up where it is left out) from that plane by `length`.

- **The profile's frame.** Its points are millimetres along two axes from `at`, u and v. Where `direction` is
  vertical, up or down, u is the project's x-axis and v its y-axis, so that a column's or a pile's profile is drawn as
  in plan. Otherwise u is horizontal, at right angles to `direction` and to its left seen from above, and v is the
  cross product `direction` × u, which points upwards for a horizontal or rising direction: a beam's profile is drawn
  as its section with its height along v. The frame is that of the direction as written, and it changes at the
  vertical: `[1, 0, 1000]` turns it a quarter, `[1, 0, -1000]` mirrors it against `[0, 0, -1]`. A writer therefore
  rounds the direction to integers first and works out the profile in that frame, and writes a direction it reads as
  vertical as exactly vertical.
- **The profile** is a simple ring: three corners or more, none twice, an area, and no edge meeting another but at
  the corner they share. It is written counter-clockwise in (u, v); the region it encloses is the same whichever way
  it runs. A hollow section has `holes`, each a simple ring wholly inside the profile, touching neither it nor another
  hole, written clockwise; the region is the profile's less its holes. A profile or holes that break these rules, or
  a `direction` of no length, give no solid, and `bzf check` reports them.
- **Faces.** The solid's two ends are the profile, with its holes, at the start and at `length` along the
  direction; its sides stand on the edges of the profile and of its holes and run along the direction. A sloping member's ends are therefore at right angles to it,
  not plumb.
- **Material.** A component of one `material` has its name on its solid.
- **Layers.** A component with a `construction` has its solid whole, then a solid for each layer of the
  construction: the same profile, the layers following one another along `direction` from the profile's plane in the
  construction's order, each as thick as the layer. For a component the profile's side is the first layer's (where a
  wall's first layer is its outside): a ceiling swept down from under its slab names its battens first. Its `length`
  is the construction's thickness to within 0.5 mm; `bzf check` reports one that is not, and the layers' slices run
  on their own thicknesses. A layer thinner than 0.5 mm has no solid. A layer's material is its material's name, else
  the construction's name.
- **No trimming.** A component's solid is never cut by walls, slabs, roofs or other components, nor does it cut
  them: a column standing in a wall, or a curtain wall's mullion in the wall's plane, shares that volume with it, as
  under "Limits".
- **No envelope.** A component is never a surface of a building's envelope. An energy method takes the envelope from
  walls, slabs, roof plates and openings; a column in an exterior wall lies within the wall's layers or is a thermal
  bridge.

Profiles are whole millimetres. A section a writer cannot give within 1 % of its area that way (a thin steel or
aluminium section), a curved profile and an oblique extrusion (a direction not at right angles to the profile) are no
`body`: such a component keeps its import's solid, or goes with its stated quantities.

A component without a body, or with a body of another kind than `extrusion`, has no solid by these rules. Where it
names the solid its import kept (`solid`), its solid is that one, which lies in the plan import and not in the
building document (rule `imported`); otherwise it has none (`noBody`) and only its stated `quantities`.

## Solids kept from an import

A plan import keeps the solids a reader gave for its items exactly (plan-import.json `solids`), and an element, and
since 0.4 a wall, slab, roof plate, opening or component, may name its own by `solid`. A kept solid is valid while the
item's geometric fields (building.json lists them for each item) and everything that shapes its stored solid are as
that import gave them: for a wall, the openings it hosts, its storey's level and height where it has no `bottom` and
`top` of its own, and for a wall between parts its partner's openings; for a roof plate, the roof openings and
dormers it hosts. A layered item's kept solid gives each layer its share of the volume by the layers' thicknesses,
unless the import keeps a solid per layer, as elements have it. The solids of this
text stay those of the stored geometry for every purpose but one: a program that measures a quantity of an item (the
volume of a curved or gabled wall a model gave exactly, a stair's concrete) takes it from the item's kept solid while
that is valid, else from the solids of this text, and says which.

## Items made of elements

A wall, slab or roof plate whose elements carry plates is those plates. Each element's plate is one solid, made as a
roof plate's is; it names the item it is part of (`of`), the element, the element's layer and the element's label as
its material. Such a wall has no solid of its own and its openings have none: the plates came with their holes.

## Items without a solid

| Rule | Which item | Why |
|---|---|---|
| `separation` | A wall with `kind` `separation` | It bounds rooms and is no building element |
| `noBody` | A built wall without a construction, thickness, length or height, or cut back to nothing; a roof plate without a plane; an opening, roof opening or dormer without a body or outside its host | The rules leave nothing of it |
| `noBuildUp` | A slab without a construction or with fewer than three corners | There is no thickness to give it |
| `host` | An opening, roof opening or dormer whose host wall, roof plate or dormer wall has no solid of its own | Its host is made of elements, or has none |
| `noBody` | A component without a body or `solid`, with a body of another kind, or with a profile or holes that break the rules | The rules give it no shape |
| `imported` | A component without a body (or with one these rules leave nothing of) that names its import's solid | Its solid lies in the plan import |

## The expected solids

[`examples/solids/`](examples/solids/) holds one file per example building. The files are example data (CC0).

```json
{
  "building": "examples/haus-am-hang/Daten/buildings/019a5e00-0000-7000-8000-000000000002.json",
  "tolerance": { "point": 1, "volume": 0.001 },
  "solids": [
    { "item": "…", "kind": "wall", "part": "…", "storey": "…", "volume": 8583920000, "faces": [[[[0, 0, 2750], …]]] },
    { "item": "…", "kind": "wall", "part": "…", "storey": "…", "layer": 0, "material": "Kalkzementputz", "volume": 450096000, "faces": [ … ] }
  ],
  "without": [{ "item": "…", "kind": "wall", "part": "…", "storey": "…", "rule": "separation" }]
}
```

- `building`: the building document, by its path in this repository.
- `tolerance`: how close an implementation has to come. `point` is a distance in millimetres, `volume` a share of
  the volume.
- `solids`: every solid, in the building's order: each wall whole, then its layers, then its openings, then those of
  its partner where it is a wall between parts; the storey's slabs; the storey's components, each whole and then its
  layers; then the part's roof plates, roof openings and dormers (each dormer's walls, roof and openings), and the
  part's components.
  - `item`, `kind` (`wall`, `slab`, `roof`, `opening`, `component`), `part` and, except for part-level items (roof
    plates, roof openings, dormers and dormer openings, a part's components), `storey`: the item by id and where it
    stands. An opening in a wall between
    parts has a solid in each wall of the pair, the second with the partner's part and storey.
  - `layer` and `material` on a layer's solid; `material` on a component of one material; `element` on an element's
    plate.
  - `volume` in mm³, or `sheet` as `true` for a surface.
  - `faces`: the faces as lists of rings of `[x, y, z]`, in millimetres to the thousandth.
- `without`: every wall, slab, roof plate, opening and component that has no solid, with the `rule` from the table
  above. A roof opening is listed with `kind` `opening`, and a dormer that has no solid at all once, with `kind`
  `roof`.

**Tolerance.** An implementation reproduces a file when it makes the same solids for the same items and leaves the
same items without one, each solid's volume is within 0.1 % of the stated one, and every corner it makes lies within
1 mm of a stated corner and every stated corner within 1 mm of one it makes. The stated volumes are those of the
stated faces. They differ from the figures worked out by hand from the document by the rounding of footprints to the
millimetre, which is well inside the tolerance.

**What the examples cover.**

| Example | Covers |
|---|---|
| [Haus am Hang](examples/haus-am-hang/) | Exterior walls mitred at four corners, on two storeys; layers; windows and a door; the ground slab and the top ceiling; two roof plates and a drawn gable roof cutting the upper storey's walls across their thickness; the attic above, a storey of one drawn space and no walls, which has no solid |
| [Werkstatt am Bach](examples/werkstatt-am-bach/) | A wall placed with `sense` `right`; an inner wall centred on its line and cut back at two exterior walls; an inner wall with a top of its own, cut back at an inner wall running past and at an exterior wall; a separation line; a door in an inner wall; a slab with a hole; a slab without a construction; a monopitch roof plate with an overhang and a hole, cutting every wall it covers |
| [Büro am Kanal](examples/buero-am-kanal/) | Components (since 0.4): two columns and two footings of one material, extruded straight up; a suspended ceiling with its build-up, whole and as its one layer; the hollow mullions (straight up) and transoms (swept along x, in the frame of a horizontal direction) of a curtain wall, with holes; a stair kept as its import's solid (rule `imported`). Besides them: a curtain wall of 154 mm mitred with walls of 410 mm, its glazed fields reaching into the mitres; an inner wall cut back at two exterior walls; a slab with a hole |
| [Anbau mit Gaube](examples/anbau-mit-gaube/) | Two abutting parts joined on the ground floor by a wall between them of two unlike halves, the house's 1975 exterior wall and the Anbau's own 1998 wall against it, both `exterior: false`, while the upper floor above stays an exterior wall; a door between the two parts cutting both halves; a sloping roof window (DFF) and a flat-roof light dome cutting their host roof plates; a shed dormer (Schleppgaube) with its walls on the sloping roof, its shed roof, its front window and its cutout in the host roof plate |

Not covered by an example yet: an exterior wall running into an exterior wall that passes, a wall standing on a
plate or rising through one, a square end at a very sharp corner, a window cut by the roof, items made of elements,
surfaces, the rules `noBody` and `host`, a roof opening without a host (a surface on the roof as drawn), `gable`,
`hip` and `flat` dormers, and components swept down or sloping, or of more than one layer. The rules above are the
specification for them; expected solids will follow with examples that hold such items. The reference
implementation's own tests (`tools/solids/tests/rules.rs`) cover some of them: a roof opening without a host, dormers
of all four kinds, an opening in a wall between parts whose storeys stand at different levels, and components:
extrusions up, down, across and sloping, a build-up sliced along one, and the components without a solid.

## A reference implementation

[`tools/solids`](tools/solids/) is a Rust library, `bzf-solids`, that makes the solids of a building document by
these rules. `solids` gives every solid of a building, `without` every wall, slab, roof plate and opening without one
(and, since 0.4, every component without one) with its rule from the table above, and `file` writes both in the format of the expected solids. `bzf solids` prints
that file for a project or a building document (README, "The `bzf` program"). The library is licensed as the rest of
the code in `tools/` is, Apache-2.0 OR MIT, and Bauzertifikate's own programs make their solids with it.

The text stays the rule. Where the library and this text differ, the library is wrong: please report the difference
as a bug, with the building document that shows it. A rule changes in this text first, then in the library and in
the expected solids.

## Checking

`./check.sh` checks the files in `examples/solids/` in two ways. Without any implementation
([`tools/check/tests/solids.rs`](tools/check/tests/solids.rs)):

- each file is well-formed and names items of its building, with their kind, part and storey;
- every wall, slab, roof plate, opening and component of the building has a solid or is listed without one under a
  rule that fits it, and never both;
- every solid is closed, its faces are plane and look outwards, and it holds the volume it states;
- every solid lies where the document puts its item: a wall and its layers between their faces, the bottom and the
  top; an opening within its box; a slab under its top within its outline; a roof plate under its plane; a component
  and each of its layers within its profile, less its holes, swept from `at` along its direction by its length or by
  the layer's slice of it, with the material of the component or of its layer;
- a wall's or a component's layers together hold what the whole holds;
- each whole solid holds the volume worked out by hand from the document's figures, within the tolerance.

The check also shows that it finds a faulty file: a face missing or turned, another volume, an item left out, a rule
that does not fit.

And with the reference implementation ([`tools/check/tests/reference.rs`](tools/check/tests/reference.rs)): it
makes each file again from its building document and compares the two within the file's tolerance, both ways. The
library's own tests ([`tools/solids/tests/rules.rs`](tools/solids/tests/rules.rs)) hold it to the rules on small
buildings, among them cases the examples do not cover yet: a wall standing on a plate or rising through one, a window
cut by the roof, items made of elements, surfaces.
