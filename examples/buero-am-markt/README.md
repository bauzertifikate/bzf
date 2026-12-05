# Büro am Markt

A fictional office building of 2027, two storeys of 20 × 12 m with drawn rooms, written to show the facts a
non-residential building states so that a DIN/TS 18599 balance can form its zones from them (since 0.4, drafts). The
address, the building and every value are made up.

What it states:

- **Rooms with their uses.** Each drawn room has its use profile of DIN/TS 18599-10 in the 2025-10 edition
  (`de:din18599-10:2025-10`) and, where the planner states it, its `occupancy`. The tea kitchen is a stated space of
  10 m² `within` the open-plan office.
- **Systems with what they serve.** A gas condensing boiler feeds the heating circuit, which feeds the radiators (all
  rooms) and the heating coil of the meeting room's supply/exhaust unit (`heatingCoil`, no cooling coil, no
  humidification, `airflowControl` `C4`, constant flow). A split unit with an inverter-controlled compressor
  (`compressorControl`) cools the open-plan office. LED lighting per storey
  with its `power`, `lightDistribution` and `lightingControl` (presence detection downstairs; daylight dimming with
  switching off, presence detection, constant light and the daylit area switched apart upstairs). Electronically
  controlled instantaneous water heaters (`instantaneousElectronic`), stated for the whole building: they stand in the
  WC and the tea kitchen, and the hot water drawn there counts in the zones whose use causes it. Automation class C.
- **The envelope's airtightness and thermal bridges**, as a new office of 2027 states them: a measured n50 of 1.5 h⁻¹
  (`airtightness`, the GEG's § 26 limit for a building with a ventilation system) and a thermal-bridge allowance ΔU_WB
  of 0.05 W/(m²·K) for details to DIN 4108 Beiblatt 2, category A (`thermalBridges`, `kind` `reduced`).
- **Openings.** External blinds operated by hand (`shadingControl` `manual`) on the south windows; on the open-plan
  office's south windows light-redirecting blinds (`lightRedirecting`) whose slats follow the daylight
  (`shadingControl` `daylightTracking`), and solar-control glazing (`solarControl`, g 0.35).

The format stores no zone. What follows is what a balance by DIN/TS 18599-1 is expected to make of it: zones by use
profile first, then by conditioning (the heating plant, the air handling unit or window ventilation, the cooling). The
zone ids are a method's, not the format's, and so are the readings named.

| Zone | Use profile (2025-10) | Rooms | Net floor area, m² (by hand, about) | Conditioning |
|---|---|---|---|---|
| p01 | 1 Einzelbüro | Büro 1 to 4 | 86.3 | boiler, window ventilation, not cooled |
| p02 | 2 Gruppenbüro | Gruppenbüro | 63.0 | boiler, window ventilation, not cooled |
| p03 | 3 Großraumbüro | Großraumbüro less the tea kitchen | 78.8 | boiler, window ventilation, cooled by the split unit |
| p04 | 4 Besprechung | Besprechung | 26.8 | boiler, the supply/exhaust unit with its heating coil, not cooled |
| p16 | 16 WC, with the times of p01 | WC | 11.8 | boiler, window ventilation, not cooled |
| p17 | 17 Sonstige Aufenthaltsräume | Teeküche (stated, within the open-plan office) | 10.0 | boiler, window ventilation, cooled by the split unit (it serves the room the tea kitchen lies within) |
| p19 | 19 Verkehrsfläche, with the times of p01 | Flur und Eingang, Flur und Treppe OG | 134.6 | boiler, window ventilation, not cooled |
| p20 | 20 Lager, with the times of p01 | Lager | 13.1 | boiler, window ventilation, not cooled |

The areas are the clear areas between the walls' faces as the walls' layers give them (exterior walls 350 mm on the
outer reference line, inner walls 145 mm centred), without door reveals; the open-plan office keeps its clear area
less the 10 m² the tea kitchen states. A method works them out from the geometry and is the authority on them.

The clear heights are 2.99 m on the EG and 2.83 m on the OG. A storey's level is the top of its structural slab and
its height runs up to the next storey's level (3.39 m each); its floor build-up (`floor`, 0.18 m on the EG and 0.09 m
on the OG) lies on that slab. The clear height is the storey's height less its floor build-up and less the slab above:
3.39 − 0.18 − 0.22 (the concrete slab over the EG) on the EG, 3.39 − 0.09 − 0.47 (the flat roof) on the OG. The
finished floors lie at ±0.00 and 3.30 m.

The readings these zones rest on, each of which a method lists with its result:

- the times of the WC, the corridors and the store taken from the main use: p01, the profile with times of its own and
  the largest zone area after the tea kitchen's area is taken out of the open-plan office (86.3 m² against 78.8 m²);
- the tea kitchen's 10 m² allocated within the open-plan office, which keeps the rest;
- the occupancy of p16, p17, p19 and p20 not stated;
- the boiler with its circuit and radiators, the water heaters and the automation serving the whole building, as they
  state no `serves`; the hot water of every zone whose profile has hot water from the water heaters;
- window ventilation for every zone but p04; no cooling for p01, p02, p04, p16, p19 and p20;
- the split unit, a room unit, cooling p03, and p17 taking its cooling from p03's, as the tea kitchen lies within the
  open-plan office the unit serves;
- each storey's lighting split to its zones by their served area;
- the clear heights above;
- no sun protection on the windows that state no shading (north, east and west).

Zone ids are written here as the derivation writes them, without the parent whose times a zone takes (`p16`, not
`p16:p01`). Nothing in the building is a hall.
