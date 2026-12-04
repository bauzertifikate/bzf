# Logistikhalle am Hafen

A fictional warehouse of 2015, one storey of 48 × 30 m and 9 m to the top of its flat roof, heated by gas dark
radiators. Written to show a hall (a room over 4 m) heated by a decentral hall heater as a building states it for a
DIN/TS 18599 balance by zones (since 0.4, drafts). The address, the building and every value are made up.

What it states:

- **One room with its use.** The hall states profile 43 of DIN/TS 18599-10 in the 2025-10 edition
  (`de:din18599-10:2025-10`, warehouses and logistics halls) and a low occupancy.
- **The envelope.** Sandwich panels of 100 mm PUR between steel sheets, two strip windows on the south side at 5 m,
  four sectional doors on the north side and an entrance door; a floor slab on the ground and the flat roof as a slab at
  the storey's top (trapezoidal sheet, 220 mm mineral wool, a membrane: 225 mm).
- **The hall heater.** Eight gas dark radiators as one system of kind `hallHeater` (`type` `darkRadiator`, `count` 8,
  one unit's `output` 32 kW, not `condensing`, `modulating` two-stage, `grade` `standard`), serving the hall. It feeds
  nothing: it makes and gives off its heat in the hall. An instantaneous water heater for the hand basin; LED lighting
  with presence detection.

The format stores no zone. What follows is what a balance by DIN/TS 18599-1 is expected to make of it.

| Zone | Use profile (2025-10) | Rooms | Net floor area, m² | Clear height, m | Heating |
|---|---|---|---|---|---|
| p43 | 43 Lagerhallen, Logistikhallen | Lagerhalle | 1424.28 | 8.78, a hall | the dark radiators, a plant of their own |

The area is the clear area inside the 0.101 m panels, 47.798 × 29.798 m. The clear height is the storey's 9.00 m less
the roof's 0.225 m (no floor build-up is stated): 8.775 m; the net air volume 12498.1 m³; over 4 m, a hall. The gross
volume V_e is 1440 · 9 = 12960 m³. The envelope: walls 1329.9 m² (1404 m² less 36 m² of windows and 38.1 m² of doors),
roof and floor 1440 m² each.

The readings this zone rests on, each of which a method lists with its result: the clear height and the hall; the dark
radiators as stated (DIN/TS 18599-5 Tabelle 59 by their condensing and their control, Tabelle 19 by their grade); no
hot water of the profile's own (Tabelle 10 has no row for profile 43); window ventilation, no cooling; automation
class C.
