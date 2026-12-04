# Werkstatthalle am Bach

A fictional workshop hall of 2008, one storey of 24 × 15 m under a monopitch roof, with the master's office drawn in
its south-west corner under a ceiling of its own. Written to show a hall (a room over 4 m) as a building states it for
a DIN/TS 18599 balance by zones (since 0.4, drafts). The address, the building and every value are made up.

What it states:

- **Rooms with their uses.** The hall, an L of 340 m² on the walls' outer lines, states profile 23 of DIN/TS 18599-10
  in the 2025-10 edition (`de:din18599-10:2025-10`, commercial and industrial halls, medium work); the office (5 × 4 m) profile 1. The
  office is drawn, with its inner walls and its ceiling, a slab of the storey at 3.0 m (`Decke Meisterbüro`), so that
  its height is its own: an office stated `within` the hall would take the hall's.
- **The roof.** One plate from 7.2 m at the south to 6.6 m at the north, 250 mm thick, over the whole storey, whose
  height (7.5 m) reaches above it. No slab closes the hall at the top: its clear height comes from the roof.
- **Systems with what they serve.** A gas condensing boiler, standing in the hall, feeds one heating circuit (70 °C),
  which feeds four water-fed air heaters in the hall (`airHeater`, ceiling units blowing down, `outlet` `top`, no
  ceiling fans, EC motors) and the office's radiators. Two electronically controlled instantaneous water heaters for
  the whole building; LED lighting per room with its power.

The format stores no zone. What follows is what a balance by DIN/TS 18599-1 is expected to make of it.

| Zone | Use profile (2025-10) | Rooms | Net floor area, m² | Clear height, m | Heating |
|---|---|---|---|---|---|
| p23 | 23 Gewerbliche und industrielle Hallen, mittelschwere Arbeit | Werkstatthalle | 312.28 | 6.64, a hall | boiler, the hall's own air heaters |
| p01 | 1 Einzelbüro | Meisterbüro | 15.97 | 2.80 | boiler, radiators |

The areas are the clear areas between the walls' faces: the hall 23.2 × 14.2 m inside the 0.40 m exterior walls, less
the office with half of its 0.145 m walls (4.6725 × 3.6725 m), 312.28024 m²; the office 4.5275 × 3.5275 m,
15.97076 m².

The heights: the office's runs up to its ceiling, 3.00 m less the ceiling's 0.20 m, 2.80 m; the hall's is the mean of
the roof's upper face over its L, 7.2 − 0.04 · 7.8235 = 6.887 m (the L's centroid lies 7.82 m north of the south wall),
less the roof's 0.25 m measured plumb (0.25 · √(1 + 0.04²) = 0.2502 m): 6.637 m. Its net air volume over its area is
over 4 m: a hall. The gross volume V_e is 340 · 6.887 + 20 · 7.12 = 2484 m³.

The envelope the zones take: the hall's exterior walls 426.62 m² (less 27 m² of strip windows and 20.1 m² of doors),
its roof 340.27 m², its floor 340 m²; the office's exterior walls 60.11 m² (less 4.38 m² of windows), its roof 20.02 m²,
its floor 20 m², and 63.68 m² of walls to the hall, which carry no heat in the balance (17 °C against 21 °C, not more
than 4 K apart). The office's envelope stays its storey's: its exterior walls up to the roof, the roof over it; the
hall's air above the office's ceiling counts in no volume.

The readings these zones rest on, each of which a method lists with its result:

- the clear heights above (from the roof and from the office's ceiling), and the hall's 6.64 m as a hall;
- one plant for both zones, standing in the hall; the hall's air heaters in place of the plant's radiators there;
- the water heaters and the hot water by profile (the hall's row of Tabelle 10 not stated);
- window ventilation and no cooling for both zones; automation class C.
