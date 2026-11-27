// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Roof openings (Dachflächenfenster, skylights) and dormers (Gauben): their solids and the cutouts they make in
//! their host roof plates (SOLIDS.md, "Roof openings" and "Dormers").

use crate::column::{self, Cell, Void};
use crate::document::{Building, Dormer, DormerKind, DormerSide, Id, Part, PlaneFrame, Plate, RoofOpening};
use crate::mesh::Mesh;
use crate::over::{Height, Surface, inside, lower, on_edge};
use crate::{Face, Kind, P2, P3, Place, Solid, face, floats, thickness};
use std::collections::BTreeMap;

/// Unit directions `(eaves, up)` in a plane with upward normal `n` (`n[2] >= 0`): horizontal along the eaves and up
/// the slope on a sloping plane, or rotated by `angle` degrees counter-clockwise from +x on a flat plane.
fn roof_axes(n: P3, angle: f64) -> (P3, P3) {
    let horiz = libm::hypot(n[0], n[1]);
    if horiz > 1e-9 {
        let eaves = [-n[1] / horiz, n[0] / horiz, 0.0];
        let up = [-n[0] * n[2] / horiz, -n[1] * n[2] / horiz, horiz];
        (eaves, up)
    } else {
        let rad = angle.to_radians();
        let (c, s) = (libm::cos(rad), libm::sin(rad));
        ([c, s, 0.0], [-s, c, 0.0])
    }
}

/// The four 3D corners of a roof opening centred over `at` on a plane with height `h` and upward normal `up_n`,
/// counter-clockwise seen from `up_n`.
fn opening_corners(ro: &RoofOpening, h: Height, up_n: P3) -> [P3; 4] {
    let (x, y) = (ro.at[0] as f64, ro.at[1] as f64);
    let center = [x, y, h.at([x, y])];
    let (eaves, up) = roof_axes(up_n, ro.angle);
    let (hw, hh) = (ro.width as f64 / 2.0, ro.height as f64 / 2.0);
    let at = |s: f64, t: f64| [0, 1, 2].map(|k| center[k] + eaves[k] * s + up[k] * t);
    [at(-hw, -hh), at(hw, -hh), at(hw, hh), at(-hw, hh)]
}

/// Projects a 3D point on a plane into the plane frame's `(u, v)` coordinates.
fn to_uv(f: &PlaneFrame, p: P3) -> P2 {
    let d = [p[0] - f.origin[0], p[1] - f.origin[1], p[2] - f.origin[2]];
    [d[0] * f.u[0] + d[1] * f.u[1] + d[2] * f.u[2], d[0] * f.v[0] + d[1] * f.v[1] + d[2] * f.v[2]]
}

/// Evaluates `(u, v)` on `f`, moved `depth` mm against `f.normal`.
fn from_uv(f: &PlaneFrame, q: P2, depth: f64) -> P3 {
    [0, 1, 2].map(|k| f.origin[k] + f.u[k] * q[0] + f.v[k] * q[1] - f.normal[k] * depth)
}

/// A plane's upward normal from `Height` (`z = a·x + b·y + c`).
fn height_normal(h: Height) -> P3 {
    let len = (h.a * h.a + h.b * h.b + 1.0).sqrt();
    [-h.a / len, -h.b / len, 1.0 / len]
}

/// Whether every point of `ring` lies inside or within 0.5 mm of `outer` and not strictly inside any of `holes`.
fn within_plate(ring: &[P2], outer: &[P2], holes: &[Vec<P2>]) -> bool {
    ring.iter().all(|&p| (inside(p, outer) || on_edge(p, outer)) && !holes.iter().any(|h| inside(p, h)))
}

/// Whether every point of `ring` lies strictly inside `outer` (not on its boundary) and outside `holes`.
fn strictly_inside_plate(ring: &[P2], outer: &[P2], holes: &[Vec<P2>]) -> bool {
    ring.iter().all(|&p| inside(p, outer) && !on_edge(p, outer) && !holes.iter().any(|h| inside(p, h) || on_edge(p, h)))
}

/// Orient a 2D ring counter-clockwise (`ccw = true`) or clockwise (`ccw = false`).
fn orient(mut ring: Vec<P2>, ccw: bool) -> Vec<P2> {
    if (column::twice_area(&ring) > 0.0) != ccw {
        ring.reverse();
    }
    ring
}

/// Extrudes a single 2D ring in `f`'s plane through `thickness` mm against `f.normal`, returning `(faces, sheet)`.
fn extrude_ring(f: &PlaneFrame, ring: Vec<P2>, thickness: f64) -> Option<(Vec<Face>, bool)> {
    let ring = orient(ring, true);
    let front: Vec<P3> = ring.iter().map(|&q| from_uv(f, q, 0.0)).collect();
    if thickness <= 0.0 {
        return Some((face(vec![front], f.normal).into_iter().collect(), true));
    }
    let back: Vec<P3> = ring.iter().map(|&q| from_uv(f, q, thickness)).collect();
    let mut faces: Vec<Face> = face(vec![front], f.normal).into_iter().collect();
    faces.extend(face(vec![back], f.normal.map(|c| -c)));
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (du, dv) = (b[0] - a[0], b[1] - a[1]);
        let out = [0, 1, 2].map(|k| f.u[k] * dv - f.v[k] * du);
        faces.extend(face(
            vec![vec![from_uv(f, a, 0.0), from_uv(f, a, thickness), from_uv(f, b, thickness), from_uv(f, b, 0.0)]],
            out,
        ));
    }
    Some((faces, false))
}

/// Subtracts a convex CCW polygon `hole` from a list of convex CCW polygons `pieces`.
fn subtract_convex(pieces: Vec<Vec<P2>>, hole: &[P2]) -> Vec<Vec<P2>> {
    let mut kept = Vec::new();
    for piece in pieces {
        let mut inside_part = Some(piece);
        for i in 0..hole.len() {
            let (a, b) = (hole[i], hole[(i + 1) % hole.len()]);
            let l = ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt();
            if l < 1e-6 {
                continue;
            }
            let Some(cur) = inside_part.take() else { break };
            let (nx, ny) = (-(b[1] - a[1]) / l, (b[0] - a[0]) / l);
            let half = Height { a: nx, b: ny, c: -(nx * a[0] + ny * a[1]) };
            let (outside, remaining) = column::split(&cur, &half);
            if let Some(o) = outside {
                kept.push(o);
            }
            inside_part = remaining;
        }
    }
    kept
}

/// A roof plate's solid with additional cutouts (from hosted roof openings and dormers) in its `(u, v)` coordinates.
pub(crate) fn plate_with_cutouts(p: &Plate, cutouts: &[Vec<P2>]) -> Option<(Vec<Face>, bool)> {
    if cutouts.is_empty() {
        return crate::plate(p);
    }
    let f = p.frame()?;
    if p.outline.len() < 3 {
        return None;
    }
    let outline = orient(floats(&p.outline), true);
    let existing_holes: Vec<Vec<P2>> =
        p.holes.iter().filter(|h| h.len() >= 3).map(|h| orient(floats(h), false)).collect();
    let mut interior = Vec::new();
    let mut notches = Vec::new();
    for c in cutouts {
        if c.len() < 3 {
            continue;
        }
        let ccw = orient(c.clone(), true);
        if strictly_inside_plate(&ccw, &outline, &existing_holes)
            && !interior.iter().any(|prev: &Vec<P2>| ccw.iter().any(|&pt| inside(pt, prev) || on_edge(pt, prev)))
        {
            interior.push(ccw);
        } else {
            notches.push(ccw);
        }
    }
    let t = p.thickness as f64;
    if notches.is_empty() {
        let mut rings = vec![outline];
        rings.extend(existing_holes);
        rings.extend(interior.into_iter().map(|r| orient(r, false)));
        return Some(extrude_rings(&f, &rings, t));
    }
    // Boundary-touching or overlapping cutouts: subtract in 2D and merge coplanar faces via Mesh.
    let mut pieces = vec![outline];
    for hole in existing_holes.iter().map(|h| orient(h.clone(), true)).chain(interior).chain(notches) {
        pieces = subtract_convex(pieces, &hole);
    }
    if pieces.is_empty() {
        return None;
    }
    let mut mesh = Mesh::default();
    for piece in &pieces {
        let ring: Vec<P3> = piece.iter().map(|&q| from_uv(&f, q, 0.0)).collect();
        mesh.add(&ring);
    }
    let merged = mesh.faces();
    if merged.is_empty() {
        return None;
    }
    if t <= 0.0 {
        return Some((merged, true));
    }
    let mut faces = Vec::new();
    for front_face in merged {
        let rings_uv: Vec<Vec<P2>> =
            front_face.rings.iter().map(|r| r.iter().map(|&pt| to_uv(&f, pt)).collect()).collect();
        let (piece_faces, _) = extrude_rings(&f, &rings_uv, t);
        faces.extend(piece_faces);
    }
    (!faces.is_empty()).then_some((faces, false))
}

/// Extrudes `rings` (outer CCW, holes CW) in `f`'s plane through `t` mm against `f.normal`.
fn extrude_rings(f: &PlaneFrame, rings: &[Vec<P2>], t: f64) -> (Vec<Face>, bool) {
    let front: Vec<Vec<P3>> = rings.iter().map(|r| r.iter().map(|&q| from_uv(f, q, 0.0)).collect()).collect();
    if t <= 0.0 {
        return (face(front, f.normal).into_iter().collect(), true);
    }
    let back: Vec<Vec<P3>> = rings.iter().map(|r| r.iter().map(|&q| from_uv(f, q, t)).collect()).collect();
    let mut faces: Vec<Face> = face(front, f.normal).into_iter().collect();
    faces.extend(face(back, f.normal.map(|c| -c)));
    for r in rings {
        for i in 0..r.len() {
            let (a, b) = (r[i], r[(i + 1) % r.len()]);
            let (du, dv) = (b[0] - a[0], b[1] - a[1]);
            let out = [0, 1, 2].map(|k| f.u[k] * dv - f.v[k] * du);
            faces.extend(face(
                vec![vec![from_uv(f, a, 0.0), from_uv(f, a, t), from_uv(f, b, t), from_uv(f, b, 0.0)]],
                out,
            ));
        }
    }
    (faces, false)
}

/// Collects all cutouts (in each host roof plate's `(u, v)` coordinates) made by hosted roof openings and dormers.
pub(crate) fn plate_cutouts(part: &Part, plated: &dyn Fn(&[Id]) -> bool) -> BTreeMap<Id, Vec<Vec<P2>>> {
    let mut map: BTreeMap<Id, Vec<Vec<P2>>> = BTreeMap::new();
    let find_plate = |id: &Id| {
        let r = part.roofs.iter().find(|r| r.id == *id && !plated(&r.elements))?;
        let f = r.plate.frame()?;
        let h = Height::of(&r.plate.plane)?;
        if r.plate.outline.len() < 3 {
            return None;
        }
        Some((r, f, h))
    };
    for ro in &part.roof_openings {
        if ro.width <= 0 || ro.height <= 0 {
            continue;
        }
        let Some(host_id) = &ro.host else { continue };
        let Some((rp, f, h)) = find_plate(host_id) else { continue };
        let up_n = if f.normal[2] >= 0.0 { f.normal } else { f.normal.map(|c| -c) };
        let corners = opening_corners(ro, h, up_n);
        let quad: Vec<P2> = corners.iter().map(|&c| to_uv(&f, c)).collect();
        let outer = orient(floats(&rp.plate.outline), true);
        let holes: Vec<Vec<P2>> =
            rp.plate.holes.iter().filter(|x| x.len() >= 3).map(|x| orient(floats(x), true)).collect();
        if within_plate(&quad, &outer, &holes) {
            map.entry(host_id.clone()).or_default().push(quad);
        }
    }
    for d in &part.dormers {
        let Some(host_id) = &d.host else { continue };
        if roof_regions(d).is_none() {
            continue;
        }
        let Some((rp, f, h)) = find_plate(host_id) else { continue };
        let quad: Vec<P2> = d
            .outline
            .iter()
            .map(|p| {
                let xy = [p[0] as f64, p[1] as f64];
                to_uv(&f, [xy[0], xy[1], h.at(xy)])
            })
            .collect();
        let outer = orient(floats(&rp.plate.outline), true);
        let holes: Vec<Vec<P2>> =
            rp.plate.holes.iter().filter(|x| x.len() >= 3).map(|x| orient(floats(x), true)).collect();
        if quad.iter().any(|&q| inside(q, &outer) || on_edge(q, &outer)) && !holes.iter().any(|x| inside(quad[0], x)) {
            map.entry(host_id.clone()).or_default().push(quad);
        }
    }
    map
}

/// Builds the solids of a part's roof openings.
pub(crate) fn roof_openings(part: &Part, pi: usize, plated: &dyn Fn(&[Id]) -> bool, out: &mut Vec<Solid>) {
    let here = Place { part: pi, storey: None };
    for ro in &part.roof_openings {
        if ro.width <= 0 || ro.height <= 0 {
            continue;
        }
        if let Some(host_id) = &ro.host {
            let Some(rp) = part.roofs.iter().find(|r| r.id == *host_id && !plated(&r.elements)) else {
                continue;
            };
            let (Some(f), Some(h)) = (rp.plate.frame(), Height::of(&rp.plate.plane)) else {
                continue;
            };
            if rp.plate.outline.len() < 3 {
                continue;
            }
            let up_n = if f.normal[2] >= 0.0 { f.normal } else { f.normal.map(|c| -c) };
            let corners = opening_corners(ro, h, up_n);
            let quad: Vec<P2> = corners.iter().map(|&c| to_uv(&f, c)).collect();
            let outer = orient(floats(&rp.plate.outline), true);
            let holes: Vec<Vec<P2>> =
                rp.plate.holes.iter().filter(|x| x.len() >= 3).map(|x| orient(floats(x), true)).collect();
            if !within_plate(&quad, &outer, &holes) {
                continue;
            }
            if let Some((faces, sheet)) = extrude_ring(&f, quad, rp.plate.thickness as f64) {
                let mut solid = here.solid(Kind::Opening, &ro.id, faces);
                solid.sheet = sheet;
                out.push(solid);
            }
        } else if let Some(roof) = &part.roof {
            let Some(h) = Surface::drawn_plane_at(roof, [ro.at[0] as f64, ro.at[1] as f64]) else {
                continue;
            };
            let up_n = height_normal(h);
            let corners = opening_corners(ro, h, up_n);
            if let Some(f) = face(vec![corners.to_vec()], up_n) {
                let mut solid = here.solid(Kind::Opening, &ro.id, vec![f]);
                solid.sheet = true;
                out.push(solid);
            }
        }
    }
}

/// The dormer roof's upper-face regions `(region_ccw, upper_plane)`; none where the dormer's outline or heights are
/// invalid or its kind is unknown.
pub(crate) fn roof_regions(d: &Dormer) -> Option<Vec<(Vec<P2>, Height)>> {
    let kind = d.kind?;
    if d.outline.len() != 4 {
        return None;
    }
    let p: [P2; 4] = [0, 1, 2, 3].map(|i| [d.outline[i][0] as f64, d.outline[i][1] as f64]);
    if column::twice_area(&p) <= 1.0 {
        return None;
    }
    let w = libm::hypot(p[1][0] - p[0][0], p[1][1] - p[0][1]);
    if w < 1.0 {
        return None;
    }
    let front = [(p[1][0] - p[0][0]) / w, (p[1][1] - p[0][1]) / w];
    let inward = [-front[1], front[0]];
    let d2 = (p[2][0] - p[1][0]) * inward[0] + (p[2][1] - p[1][1]) * inward[1];
    let d3 = (p[3][0] - p[0][0]) * inward[0] + (p[3][1] - p[0][1]) * inward[1];
    if d2 < 1.0 || d3 < 1.0 || !rectangle(&p) {
        return None;
    }
    let eaves = d.eaves as f64;
    let pt3 = |q: P2, z: f64| [q[0], q[1], z];
    match kind {
        DormerKind::Flat => {
            if d.top.is_some_and(|t| t != d.eaves) {
                return None;
            }
            Some(vec![(p.to_vec(), Height { a: 0.0, b: 0.0, c: eaves })])
        }
        DormerKind::Shed => {
            let top = d.top? as f64;
            if top < eaves {
                return None;
            }
            let depth = (d2 + d3) / 2.0;
            let back_ref = [p[0][0] + inward[0] * depth, p[0][1] + inward[1] * depth];
            let h = Height::through([pt3(p[0], eaves), pt3(p[1], eaves), pt3(back_ref, top)])?;
            Some(vec![(p.to_vec(), h)])
        }
        DormerKind::Gable => {
            let top = d.top? as f64;
            if top <= eaves {
                return None;
            }
            let m_front = [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0];
            let m_back = [(p[2][0] + p[3][0]) / 2.0, (p[2][1] + p[3][1]) / 2.0];
            let right_h = Height::through([pt3(p[1], eaves), pt3(p[2], eaves), pt3(m_front, top)])?;
            let left_h = Height::through([pt3(p[3], eaves), pt3(p[0], eaves), pt3(m_front, top)])?;
            Some(vec![(vec![m_front, p[1], p[2], m_back], right_h), (vec![p[0], m_front, m_back, p[3]], left_h)])
        }
        DormerKind::Hip => {
            let top = d.top? as f64;
            if top <= eaves {
                return None;
            }
            let hip_run = d.hip_run.map_or(w / 2.0, |h| h as f64);
            if hip_run <= 0.0 || hip_run > d2.min(d3) {
                return None;
            }
            let m_front = [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0];
            let m_back = [(p[2][0] + p[3][0]) / 2.0, (p[2][1] + p[3][1]) / 2.0];
            let apex = [m_front[0] + inward[0] * hip_run, m_front[1] + inward[1] * hip_run];
            let front_h = Height::through([pt3(p[0], eaves), pt3(p[1], eaves), pt3(apex, top)])?;
            let right_h = Height::through([pt3(p[1], eaves), pt3(p[2], eaves), pt3(apex, top)])?;
            let left_h = Height::through([pt3(p[3], eaves), pt3(p[0], eaves), pt3(apex, top)])?;
            Some(vec![
                (vec![p[0], p[1], apex], front_h),
                (vec![p[1], p[2], m_back, apex], right_h),
                (vec![p[0], apex, m_back, p[3]], left_h),
            ])
        }
    }
}

/// Whether four corners make a rectangle to within 1 mm (SOLIDS.md, "Dormers"): the right cheek at right angles to the
/// front, and the last corner where the first and the right cheek put it.
pub(crate) fn rectangle(p: &[P2; 4]) -> bool {
    let (f, r) = ([p[1][0] - p[0][0], p[1][1] - p[0][1]], [p[2][0] - p[1][0], p[2][1] - p[1][1]]);
    let w = libm::hypot(f[0], f[1]);
    let square = w >= 1.0 && (f[0] * r[0] + f[1] * r[1]).abs() / w <= 1.0;
    let fourth = [p[0][0] + r[0], p[0][1] + r[1]];
    square && libm::hypot(p[3][0] - fourth[0], p[3][1] - fourth[1]) <= 1.0
}

/// Lowers `h` by perpendicular thickness `t` (mm).
fn lower_height(h: Height, t: f64) -> Height {
    if t <= 0.0 {
        return h;
    }
    let dz = t * (1.0 + h.a * h.a + h.b * h.b).sqrt();
    Height { a: h.a, b: h.b, c: h.c - dz }
}

/// The roof over a part, with each valid dormer's footprint cut out of the host roof and replaced by the dormer's own
/// roof underside.
pub(crate) fn surface_with_dormers(b: &Building, part: &Part) -> Option<Surface> {
    let mut s = Surface::of(part);
    if part.dormers.is_empty() {
        return s;
    }
    let mut dormer_outlines: Vec<Vec<P2>> = Vec::new();
    let mut dormer_faces: Vec<(Height, Option<Vec<P2>>)> = Vec::new();
    for d in &part.dormers {
        let Some(regions) = roof_regions(d) else { continue };
        let t_roof = thickness(b, d.roof_construction.as_ref());
        dormer_outlines.push(floats(&d.outline));
        for (region, upper_h) in regions {
            dormer_faces.push((lower_height(upper_h, t_roof), Some(region)));
        }
    }
    if dormer_faces.is_empty() {
        return s;
    }
    let surface = s.get_or_insert_with(Surface::default);
    let host_count = surface.faces.len();
    surface.holes.resize_with(host_count, Vec::new);
    for holes in &mut surface.holes {
        holes.extend(dormer_outlines.iter().cloned());
    }
    for f in dormer_faces {
        surface.faces.push(f);
        surface.holes.push(Vec::new());
    }
    s
}

/// Intersection of two 2D lines `p + s * u` and `q + t * v`; none if parallel.
fn line_meet(p: P2, u: P2, q: P2, v: P2) -> Option<P2> {
    let den = u[0] * v[1] - u[1] * v[0];
    if den.abs() < 1e-9 {
        return None;
    }
    let r = [q[0] - p[0], q[1] - p[1]];
    let s = (r[0] * v[1] - r[1] * v[0]) / den;
    Some([p[0] + u[0] * s, p[1] + u[1] * s])
}

/// Unit direction and inward (left) normal of edge `a -> b`.
fn edge_frame(a: P2, b: P2) -> Option<(P2, P2)> {
    let l = libm::hypot(b[0] - a[0], b[1] - a[1]);
    if l < 1.0 {
        return None;
    }
    let dir = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    Some((dir, [-dir[1], dir[0]]))
}

/// The host roof's lower height plane under dormer `d`; none where `d.bottom` is absent and no host roof stands under
/// it.
fn dormer_bottom(part: &Part, d: &Dormer, plated: &dyn Fn(&[Id]) -> bool) -> Option<Height> {
    if let Some(z) = d.bottom {
        return Some(Height { a: 0.0, b: 0.0, c: z as f64 });
    }
    if let Some(host_id) = &d.host {
        let rp = part.roofs.iter().find(|r| r.id == *host_id && !plated(&r.elements))?;
        let ((h, _), _) = lower(&rp.plate)?;
        return Some(h);
    }
    // Unhosted dormer: find the lowest roof plate covering its centre, else the drawn roof.
    let cx = d.outline.iter().map(|p| p[0] as f64).sum::<f64>() / d.outline.len() as f64;
    let cy = d.outline.iter().map(|p| p[1] as f64).sum::<f64>() / d.outline.len() as f64;
    let c = [cx, cy];
    let mut best: Option<(f64, Height)> = None;
    for rp in &part.roofs {
        let Some(((h, Some(region)), holes)) = lower(&rp.plate) else { continue };
        if (inside(c, &region) || on_edge(c, &region)) && !holes.iter().any(|x| inside(c, x)) {
            let z = h.at(c);
            if best.is_none_or(|(bz, _)| z < bz) {
                best = Some((z, h));
            }
        }
    }
    if let Some((_, h)) = best {
        return Some(h);
    }
    part.roof.as_ref().and_then(|r| Surface::drawn_plane_at(r, c))
}

/// Builds the solids of a part's dormers: each dormer's walls, roof, and openings.
pub(crate) fn dormers(b: &Building, part: &Part, pi: usize, plated: &dyn Fn(&[Id]) -> bool, out: &mut Vec<Solid>) {
    let here = Place { part: pi, storey: None };
    for d in &part.dormers {
        if let Some(host_id) = &d.host {
            let ok = part.roofs.iter().any(|r| {
                r.id == *host_id && !plated(&r.elements) && r.plate.frame().is_some() && r.plate.outline.len() >= 3
            });
            if !ok {
                continue;
            }
        }
        let Some(regions) = roof_regions(d) else {
            continue;
        };
        let t_roof = thickness(b, d.roof_construction.as_ref());
        let under_regions: Vec<(Vec<P2>, Height)> =
            regions.iter().map(|(r, h)| (r.clone(), lower_height(*h, t_roof))).collect();

        // 1. Dormer walls (openings emitted after the roof, matching SOLIDS.md's order).
        let mut pending_openings: Vec<(&Id, Vec<Cell>)> = Vec::new();
        let t_front = thickness(b, d.front_construction.as_ref());
        let t_cheek = thickness(b, d.cheek_construction.as_ref());
        if (t_front >= 1.0 || t_cheek >= 1.0)
            && let Some(bot_h) = dormer_bottom(part, d, plated)
        {
            let p: [P2; 4] = [0, 1, 2, 3].map(|i| [d.outline[i][0] as f64, d.outline[i][1] as f64]);
            if let (Some((df, nf)), Some((dr, nr)), Some((db, _)), Some((dl, nl))) =
                (edge_frame(p[0], p[1]), edge_frame(p[1], p[2]), edge_frame(p[2], p[3]), edge_frame(p[3], p[0]))
            {
                let pf = [p[0][0] + nf[0] * t_front, p[0][1] + nf[1] * t_front];
                let pr = [p[1][0] + nr[0] * t_cheek, p[1][1] + nr[1] * t_cheek];
                let pl = [p[3][0] + nl[0] * t_cheek, p[3][1] + nl[1] * t_cheek];
                let q0 = if t_front >= 1.0 && t_cheek >= 1.0 {
                    line_meet(pf, df, pl, dl)
                } else if t_front >= 1.0 {
                    Some([p[0][0] + nf[0] * t_front, p[0][1] + nf[1] * t_front])
                } else {
                    Some([p[0][0] + nl[0] * t_cheek, p[0][1] + nl[1] * t_cheek])
                };
                let q1 = if t_front >= 1.0 && t_cheek >= 1.0 {
                    line_meet(pf, df, pr, dr)
                } else if t_front >= 1.0 {
                    Some([p[1][0] + nf[0] * t_front, p[1][1] + nf[1] * t_front])
                } else {
                    Some([p[1][0] + nr[0] * t_cheek, p[1][1] + nr[1] * t_cheek])
                };
                let q2 = line_meet(pr, dr, p[2], db);
                let q3 = line_meet(pl, dl, p[2], db);
                if let (Some(q0), Some(q1), Some(q2), Some(q3)) = (q0, q1, q2, q3) {
                    let sides = [
                        (DormerSide::Front, t_front >= 1.0, [p[0], p[1], q1, q0], p[0], df),
                        (DormerSide::Right, t_cheek >= 1.0, [p[1], p[2], q2, q1], p[1], dr),
                        (DormerSide::Left, t_cheek >= 1.0, [p[3], p[0], q0, q3], p[3], dl),
                    ];
                    let mut wall_cells: Vec<Cell> = Vec::new();
                    let mut opening_cells: Vec<(&Id, Vec<Cell>)> =
                        d.openings.iter().map(|o| (&o.id, Vec::new())).collect();
                    for (side, built_side, quad, base, along_dir) in sides {
                        if !built_side || column::twice_area(&quad) <= 1.0 {
                            continue;
                        }
                        let along = Height {
                            a: along_dir[0],
                            b: along_dir[1],
                            c: -(along_dir[0] * base[0] + along_dir[1] * base[1]),
                        };
                        let side_openings: Vec<(usize, Void)> = d
                            .openings
                            .iter()
                            .enumerate()
                            .filter(|(_, o)| o.side == Some(side) && o.width > 0 && o.height > 0)
                            .map(|(idx, o)| {
                                (
                                    idx,
                                    Void {
                                        along,
                                        from: o.offset as f64,
                                        to: (o.offset + o.width) as f64,
                                        z0: o.bottom as f64,
                                        z1: (o.bottom + o.height) as f64,
                                    },
                                )
                            })
                            .collect();
                        let voids: Vec<Void> = side_openings
                            .iter()
                            .map(|(_, v)| Void { along: v.along, from: v.from, to: v.to, z0: v.z0, z1: v.z1 })
                            .collect();
                        for (region, top_h) in &under_regions {
                            let Some(sub) = column::clip_convex(quad.to_vec(), region) else { continue };
                            wall_cells.extend(column::cell_pieces(sub.clone(), bot_h, *top_h, &voids));
                            for (idx, v) in &side_openings {
                                opening_cells[*idx].1.extend(column::void_pieces(&sub, bot_h, *top_h, v));
                            }
                        }
                    }
                    let wall_faces = column::faces(&wall_cells);
                    if !wall_faces.is_empty() {
                        out.push(here.solid(Kind::Wall, &d.id, wall_faces));
                        pending_openings = opening_cells;
                    }
                }
            }
        }

        // 2. Dormer roof solid (or surface if no roof build-up).
        if t_roof > 0.0 {
            let cells: Vec<Cell> = regions
                .iter()
                .zip(&under_regions)
                .map(|((region, upper_h), (_, lower_h))| (region.clone(), vec![(*lower_h, *upper_h)]))
                .collect();
            let faces = column::faces(&cells);
            if !faces.is_empty() {
                out.push(here.solid(Kind::Roof, &d.id, faces));
            }
        } else {
            let faces: Vec<Face> = regions
                .iter()
                .filter_map(|(region, upper_h)| {
                    let ring: Vec<P3> = region.iter().map(|&q| [q[0], q[1], upper_h.at(q)]).collect();
                    face(vec![ring], height_normal(*upper_h))
                })
                .collect();
            if !faces.is_empty() {
                let mut solid = here.solid(Kind::Roof, &d.id, faces);
                solid.sheet = true;
                out.push(solid);
            }
        }

        // 3. Dormer openings.
        for (oid, cells) in pending_openings {
            let faces = column::faces(&cells);
            if !faces.is_empty() {
                out.push(here.solid(Kind::Opening, oid, faces));
            }
        }
    }
}
