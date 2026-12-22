# Bürohaus Angebot

A fictional two-storey office of 2027 at bid stage, 20 × 12 m with a flat roof: the least a building document states
for a first DIN/TS 18599 balance by zones (since 0.4, drafts). The building and every value are made up.

What it states:

- **The envelope.** Two storeys with their heights; four exterior walls per storey; the ground slab, the slab between
  the storeys and the flat roof's slab, each with a construction of layers, and each storey's floor build-up; windows
  on the south and north, a door on the east. No room is drawn: each storey is one room its walls enclose.
- **A room programme.** Per storey, stated spaces with their net floor area and use profile of DIN/TS 18599-10 in the
  2025-10 edition, the room programme as their evidence, and the offices' `occupancy`.
- **One statement per service.** An outdoor-air heat pump with its distribution and underfloor heating; instantaneous
  water heaters (`instantaneousElectronic`); a supply/exhaust unit serving the meeting room, stated without coils
  (`heatingCoil` and `coolingCoil` false); LED lighting with its `power`; automation class B; no cooling.

Every item is new (`phase` `new`), so the document is a building in planning and everything in it counts.

The format stores no zone and no share of the envelope. What follows is what a balance by DIN/TS 18599-1 is expected to
make of it. The zone ids, the allocation and the readings are a method's, not the format's.

| Zone | Use profile (2025-10) | Stated spaces | Stated area, m² | Conditioning |
|---|---|---|---|---|
| p01 | 1 Einzelbüro | Einzelbüros EG, Einzelbüros OG | 220 | heat pump, window ventilation, not cooled |
| p04 | 4 Besprechung | Besprechung | 40 | heat pump, the supply/exhaust unit, not cooled |
| p16 | 16 WC, with the times of p01 | WC EG, WC OG | 36 | heat pump, window ventilation, not cooled |
| p19 | 19 Verkehrsfläche, with the times of p01 | Flur EG, Flur OG | 80 | heat pump, window ventilation, not cooled |

One plant, the heat pump, serves the four zones, each of a use of its own.

The clear heights are 3.22 m on the EG and 3.10 m on the OG. A storey's level is the top of its structural slab and its
height runs up to the next storey's level (3.64 m and 3.56 m); its floor build-up (`floor`, 0.20 m on the EG and
0.06 m on the OG) lies on that slab. The clear height is the storey's height less its floor build-up and less the slab
above: 3.64 − 0.20 − 0.22 on the EG, 3.56 − 0.06 − 0.40 (the flat roof) on the OG. The finished floors lie at ±0.00
and 3.50 m.

Each storey's envelope goes to its zones by their stated areas against the room its walls enclose (19.25 × 11.25 m,
about 216.6 m² clear inside walls of 375 mm): on the EG the programme states 218 m², more than the room holds, so a
method scales the stated areas to the room; on the OG it states 158 m², less, so the stated areas are taken and the
rest of the room is named. A method lists that its envelope per zone is such an estimate by floor area, and that it
read the WC's and the corridors' times from the main use, the occupancy of the meeting room, WCs and corridors as not
stated, the heat pump, the water heaters and the lighting as serving the whole building, the unit at constant flow (it
states no `airflowControl`), no sun protection on the windows, and the unit's fan power as half on each fan.
