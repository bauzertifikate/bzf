# Werkstatt am Bach

A fictional workshop of 1995, 8 × 5 m on one storey under a monopitch roof. The address, the building and every
value are made up.

It is a building document for the solids and for a life-cycle assessment, not for an energy balance:

- **Solids.** Exterior walls mitred at their corners, inner walls placed off their lines, a wall that stops below the
  storey's top, a separation line between two rooms, a storage floor with a hatch, and a roof plate with an overhang
  and a hole that cuts the walls under it. Its expected solids are in
  [`examples/solids/werkstatt-am-bach.json`](../solids/werkstatt-am-bach.json) (SOLIDS.md).
- **Facts a life-cycle assessment takes** (since 0.4): rooms with their uses, an office stated by its area within a
  room, layer ids, a layer of two materials, a product's declarations (made up) and evidence.

It states no plant: no heating, no hot water, no ventilation. Its rooms are bounded by walls and given by their seed
points, without the clear outlines a writer may keep beside them as a cache. A method that balances energy finds
nothing to calculate here; [Werkstatthalle am Bach](../werkstatthalle-am-bach/) is the workshop hall written for a
DIN/TS 18599 balance.
