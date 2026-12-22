# Reihenhaus ohne Zeichnung

A made-up mid-terrace house of 1978 of which nobody has a drawing: an earlier certificate gives its areas and U-values,
and that is all there is. The building document says so with stated surfaces (`parts[].surfaces`), stated floor areas
(`areas`), a stated volume (`heatedVolume`) and its measures (`dimensions`), a draft since 0.6.

- Each surface has its kind, what lies behind it (`boundary`), its area without the openings in it, the bearing it
  faces and its tilt. The street and garden walls name a construction, so a method works their U-value out from the
  layers; the others state a `uValue`.
- The party walls have the boundary `heated`: the houses next door are heated, and a balance takes no loss through them.
- The windows were replaced in 2009, the roof window in 1998: each says its own `year`, where the building's is 1978.
- The boiler's `efficiency` says its calorific basis: 0.97 on the net calorific value.
- There is no storey, wall or roof with a geometry. Once someone draws the house, the surfaces go: a part has the one or
  the other, and `bzf check` reports both together as an error.
