// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The solids of components (SOLIDS.md, "Components"): an extrusion is its profile swept along its direction, and a
//! component with a build-up is that solid whole, then a slice of it per layer.

use crate::document::{Body, Component, Point};
use crate::{Building, Face, Kind, P2, P3, Solid, face, oriented};
use std::collections::BTreeSet;

/// The farthest a coordinate may lie from the origin, mm: a million kilometres, within which the sums here stay exact.
const FARTHEST: u64 = 1_000_000_000_000;

/// Whether the ring `ring` is simple: at least three corners, none twice, an area, and no edge meeting another but at
/// the corner the two share. Worked out in integers, exactly; a corner beyond [`FARTHEST`] is on no building.
pub fn simple(ring: &[Point]) -> bool {
    let n = ring.len();
    if n < 3
        || ring.iter().flatten().any(|c| c.unsigned_abs() > FARTHEST)
        || ring.iter().collect::<BTreeSet<_>>().len() != n
    {
        return false;
    }
    let cross = |o: Point, a: Point, b: Point| -> i128 {
        (a[0] - o[0]) as i128 * (b[1] - o[1]) as i128 - (a[1] - o[1]) as i128 * (b[0] - o[0]) as i128
    };
    let dot = |o: Point, a: Point, b: Point| -> i128 {
        (a[0] - o[0]) as i128 * (b[0] - o[0]) as i128 + (a[1] - o[1]) as i128 * (b[1] - o[1]) as i128
    };
    let twice: i128 = (0..n).map(|i| cross([0, 0], ring[i], ring[(i + 1) % n])).sum();
    if twice == 0 {
        return false;
    }
    // Whether `p` lies on the segment from `a` to `b`.
    let on = |p: Point, a: Point, b: Point| cross(a, b, p) == 0 && dot(p, a, b) <= 0;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        for j in i + 1..n {
            let (c, d) = (ring[j], ring[(j + 1) % n]);
            if j == i + 1 || (i == 0 && j == n - 1) {
                // Neighbours share a corner: they may not run back along each other from it.
                let (shared, p, q) = if j == i + 1 { (b, a, d) } else { (a, b, c) };
                if cross(shared, p, q) == 0 && dot(shared, p, q) > 0 {
                    return false;
                }
                continue;
            }
            let crossing = cross(c, d, a).signum() * cross(c, d, b).signum() < 0
                && cross(a, b, c).signum() * cross(a, b, d).signum() < 0;
            if crossing || on(a, c, d) || on(b, c, d) || on(c, a, b) || on(d, a, b) {
                return false;
            }
        }
    }
    true
}

/// Whether the segments from `a` to `b` and from `c` to `d` have a point in common.
fn meet(a: Point, b: Point, c: Point, d: Point) -> bool {
    let cross = |o: Point, p: Point, q: Point| -> i128 {
        (p[0] - o[0]) as i128 * (q[1] - o[1]) as i128 - (p[1] - o[1]) as i128 * (q[0] - o[0]) as i128
    };
    let on = |p: Point, a: Point, b: Point| {
        cross(a, b, p) == 0
            && (p[0] - a[0]) as i128 * (p[0] - b[0]) as i128 + (p[1] - a[1]) as i128 * (p[1] - b[1]) as i128 <= 0
    };
    (cross(c, d, a).signum() * cross(c, d, b).signum() < 0 && cross(a, b, c).signum() * cross(a, b, d).signum() < 0)
        || on(a, c, d)
        || on(b, c, d)
        || on(c, a, b)
        || on(d, a, b)
}

/// Whether `p` lies strictly inside the ring `ring` (not on its edges).
fn inside(p: Point, ring: &[Point]) -> bool {
    let n = ring.len();
    let mut within = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if meet(p, p, a, b) {
            return false;
        }
        if (a[1] > p[1]) != (b[1] > p[1]) {
            // Where the edge crosses the line y = p.y, compared exactly: x = a.x + (p.y - a.y)(b.x - a.x)/(b.y - a.y).
            let lhs = (p[0] - a[0]) as i128 * (b[1] - a[1]) as i128;
            let rhs = (p[1] - a[1]) as i128 * (b[0] - a[0]) as i128;
            if (b[1] > a[1] && lhs < rhs) || (b[1] < a[1] && lhs > rhs) {
                within = !within;
            }
        }
    }
    within
}

/// Whether two rings neither touch nor cross: no edge of one meets an edge of the other.
fn apart(a: &[Point], b: &[Point]) -> bool {
    let edges = |r: &[Point]| (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])).collect::<Vec<_>>();
    let (ea, eb) = (edges(a), edges(b));
    ea.iter().all(|&(p, q)| eb.iter().all(|&(r, s)| !meet(p, q, r, s)))
}

/// Whether `profile` with `holes` is a section an extrusion can have: the profile a simple ring, each hole a simple
/// ring lying wholly inside it, and no two holes touching or one inside another.
pub fn section(profile: &[Point], holes: &[Vec<Point>]) -> bool {
    simple(profile)
        && holes.iter().all(|h| simple(h) && apart(h, profile) && h.iter().all(|&p| inside(p, profile)))
        && holes
            .iter()
            .enumerate()
            .all(|(i, h)| holes[i + 1..].iter().all(|g| apart(h, g) && !inside(h[0], g) && !inside(g[0], h)))
}

/// The frame of an extrusion swept along `direction`: u and v across it (u the x-axis and v the y-axis where it is
/// vertical; else u horizontal, to its left seen from above, and v = direction × u) and the unit direction itself.
/// None for a direction of no length.
pub fn frame(direction: [i64; 3]) -> Option<(P3, P3, P3)> {
    let [x, y, z] = direction.map(|c| c as f64);
    let len = (x * x + y * y + z * z).sqrt();
    if len == 0.0 {
        return None;
    }
    let d = [x / len, y / len, z / len];
    if direction[0] == 0 && direction[1] == 0 {
        return Some(([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], d));
    }
    let h = (x * x + y * y).sqrt();
    let u = [-y / h, x / h, 0.0];
    let v = [d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0]];
    Some((u, v, d))
}

/// The faces of an extrusion's slice from `from` to `to` mm along its direction: none where its profile and holes are
/// no section ([`section`]), its direction has no length or the slice no thickness.
pub fn extrusion(
    profile: &[Point],
    holes: &[Vec<Point>],
    at: [i64; 3],
    direction: [i64; 3],
    from: f64,
    to: f64,
) -> Option<Vec<Face>> {
    if !section(profile, holes) || to <= from {
        return None;
    }
    let (u, v, d) = frame(direction)?;
    // The outline counter-clockwise in (u, v), seen against u × v, and its holes the other way.
    let floats = |r: &[Point]| r.iter().map(|p| [p[0] as f64, p[1] as f64]).collect::<Vec<P2>>();
    let mut rings: Vec<Vec<P2>> = vec![oriented(floats(profile), true)];
    rings.extend(holes.iter().map(|h| oriented(floats(h), false)));
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let at = at.map(|c| c as f64);
    let point = |q: P2, t: f64| -> P3 { [0, 1, 2].map(|k| at[k] + u[k] * q[0] + v[k] * q[1] + d[k] * t) };
    let cap = |t: f64| rings.iter().map(|r| r.iter().map(|&q| point(q, t)).collect()).collect::<Vec<Vec<P3>>>();
    let mut faces: Vec<Face> = face(cap(to), d).into_iter().collect();
    faces.extend(face(cap(from), d.map(|c| -c)));
    // Each edge's side looks away from the region: to the right of an edge of a ring running counter-clockwise (the
    // outline), and of one running clockwise (a hole) alike.
    for ring in &rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let e = [0, 1, 2].map(|k| u[k] * (b[0] - a[0]) + v[k] * (b[1] - a[1]));
            let out = [e[1] * n[2] - e[2] * n[1], e[2] * n[0] - e[0] * n[2], e[0] * n[1] - e[1] * n[0]];
            faces.extend(face(vec![vec![point(a, from), point(b, from), point(b, to), point(a, to)]], out));
        }
    }
    Some(faces)
}

/// The solids of `components` of part `part` (and storey `storey`, where they are a storey's): each with an extrusion
/// whole, then, where it has a build-up, each layer's slice from the profile on in the build-up's order. A component
/// of one material has that material's name; a layer has its material's, else the build-up's name.
pub(crate) fn solids(b: &Building, components: &[Component], part: usize, storey: Option<usize>, out: &mut Vec<Solid>) {
    for c in components {
        let Some(Body::Extrusion { profile, holes, at, direction, length }) = &c.body else { continue };
        let Some(whole) = extrusion(profile, holes, *at, *direction, 0.0, *length as f64) else { continue };
        let solid = |faces: Vec<Face>, layer: Option<usize>, material: Option<String>| Solid {
            kind: Kind::Component,
            id: c.id.clone(),
            element: None,
            layer,
            material,
            part,
            storey,
            faces,
            sheet: false,
        };
        let name = c.material.as_ref().map(|m| m.name.trim().to_string()).filter(|m| !m.is_empty());
        out.push(solid(whole, None, name));
        let Some(construction) = c.construction.as_ref().and_then(|id| b.constructions.iter().find(|k| k.id == *id))
        else {
            continue;
        };
        let mut from = 0.0;
        for (i, layer) in construction.layers.iter().enumerate() {
            let to = from + layer.thickness * 1000.0;
            let slice = if to - from < 0.5 { None } else { extrusion(profile, holes, *at, *direction, from, to) };
            from = to;
            let Some(faces) = slice else { continue };
            let name = layer.material.name.trim();
            let name = if name.is_empty() { construction.name.trim() } else { name };
            out.push(solid(faces, Some(i), (!name.is_empty()).then(|| name.to_string())));
        }
    }
}
