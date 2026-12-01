// SPDX-License-Identifier: Apache-2.0 OR MIT
//! The rules of SOLIDS.md on small buildings: every solid closed, with the volumes the rules give, at walls' ends,
//! under roofs and around openings.

use bzf_solids::{Building, Kind, Rule, Solid, Why, solids, without};
use serde_json::{Value, json};

/// A building of one part with these storeys and roof plates; the build-ups `w365` (two layers, 300 and 65 mm), `w115`
/// and `slab200`.
fn building(storeys: Value, part: Value) -> Building {
    let mut p = json!({ "id": "part", "storeys": storeys });
    for (k, v) in part.as_object().into_iter().flatten() {
        p[k] = v.clone();
    }
    serde_json::from_value(json!({
        "schema": "bzf/1",
        "id": "building",
        "parts": [p],
        "constructions": [
            { "id": "w365", "name": "Außenwand", "layers": [
                { "material": { "name": "Ziegel" }, "thickness": 0.3 },
                { "material": { "name": "Putz" }, "thickness": 0.065 }
            ] },
            { "id": "w115", "name": "Innenwand", "layers": [{ "material": { "name": "Ziegel" }, "thickness": 0.115 }] },
            { "id": "slab200", "name": "Decke", "layers": [{ "material": { "name": "Beton" }, "thickness": 0.2 }] }
        ]
    }))
    .expect("a building")
}

fn wall(id: &str, line: [[i64; 2]; 2], construction: &str, exterior: bool) -> Value {
    json!({ "id": id, "line": line, "construction": construction, "exterior": exterior })
}

fn storey(walls: Value, openings: Value) -> Value {
    json!([{ "id": "eg", "level": 0, "height": 2800, "walls": walls, "openings": openings }])
}

/// The solids, every one closed and the right way round.
fn all(b: &Building) -> Vec<Solid> {
    let (out, _) = solids(b);
    for s in out.iter().filter(|s| !s.sheet) {
        assert!(s.closed(), "{:?} {:?} layer {:?} is open: {:#?}", s.kind, s.id, s.layer, s.faces);
        assert!(s.volume() > 0.0, "{:?} {:?} is inside out", s.kind, s.id);
        for f in &s.faces {
            let n = bzf_solids::newell(&f.rings[0]);
            let dot: f64 = (0..3).map(|k| n[k] * f.normal[k]).sum();
            assert!(dot > 0.0, "{:?} {:?}: a face's ring runs against its normal", s.kind, s.id);
        }
    }
    out
}

/// The whole wall `id`.
fn whole<'a>(out: &'a [Solid], id: &str) -> &'a Solid {
    out.iter().find(|s| s.kind == Kind::Wall && s.id.0 == id && s.layer.is_none()).expect("the wall")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0 + b.abs() * 1e-9
}

/// The lowest and highest z of a solid.
fn heights(s: &Solid) -> (f64, f64) {
    let zs = || s.faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[2]);
    (zs().fold(f64::MAX, f64::min), zs().fold(f64::MIN, f64::max))
}

#[test]
fn a_wall_is_a_box_and_its_layers_fill_it() {
    let b = building(storey(json!([wall("w", [[0, 0], [4000, 0]], "w365", true)]), json!([])), json!({}));
    let out = all(&b);
    let w = whole(&out, "w");
    assert_eq!(w.faces.len(), 6);
    assert!(close(w.volume(), 4000.0 * 365.0 * 2800.0));
    let layers: Vec<&Solid> = out.iter().filter(|s| s.layer.is_some()).collect();
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].material.as_deref(), Some("Ziegel"));
    // The first layer lies at the line, the second to its left.
    let ys = |s: &Solid| {
        let y = || s.faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[1]);
        (y().fold(f64::MAX, f64::min), y().fold(f64::MIN, f64::max))
    };
    assert_eq!(ys(layers[0]), (0.0, 300.0));
    assert_eq!(ys(layers[1]), (300.0, 365.0));
    assert!(close(layers.iter().map(|s| s.volume()).sum::<f64>(), w.volume()));
}

#[test]
fn openings_are_cut_out_and_their_solids_fill_the_wall_again() {
    let openings = json!([
        { "id": "window", "host": "w", "offset": 500, "sill": 900, "width": 1200, "height": 1300 },
        { "id": "door", "host": "w", "kind": "door", "offset": 2500, "sill": 0, "width": 1000, "height": 2100 },
        { "id": "top", "host": "w", "offset": 3600, "sill": 2000, "width": 300, "height": 800 },
        { "id": "none", "host": "w", "offset": 100, "sill": 0, "width": 0, "height": 2000 }
    ]);
    let b = building(storey(json!([wall("w", [[0, 0], [4000, 0]], "w365", true)]), openings), json!({}));
    let out = all(&b);
    let w = whole(&out, "w");
    let holes = 1200.0 * 1300.0 + 1000.0 * 2100.0 + 300.0 * 800.0;
    assert!(close(w.volume(), (4000.0 * 2800.0 - holes) * 365.0), "{}", w.volume());
    // Two long faces, two ends, the bottom in two pieces, the top in two, and ten reveals.
    assert_eq!(w.faces.len(), 2 + 2 + 2 + 2 + 4 + 3 + 3);
    let voids: Vec<&Solid> = out.iter().filter(|s| s.kind == Kind::Opening).collect();
    assert_eq!(voids.iter().map(|s| s.id.0.as_str()).collect::<Vec<_>>(), ["window", "door", "top"]);
    assert!(close(voids.iter().map(|s| s.volume()).sum::<f64>(), holes * 365.0));
    // Each layer has the same openings.
    let layers: f64 = out.iter().filter(|s| s.layer.is_some()).map(|s| s.volume()).sum();
    assert!(close(layers, w.volume()));
}

#[test]
fn walls_meeting_at_a_corner_are_mitred_and_fill_it_once() {
    // An L of two exterior walls, the layers to the left of each line.
    let walls =
        json!([wall("a", [[0, 0], [5000, 0]], "w365", true), wall("b", [[5000, 0], [5000, 4000]], "w365", true)]);
    let out = all(&building(storey(walls, json!([])), json!({})));
    let (a, b) = (whole(&out, "a"), whole(&out, "b"));
    // Each a trapezoid in plan: the outer face as long as the line, the inner shorter by the other's thickness.
    assert!(close(a.volume(), (5000.0 + 4635.0) / 2.0 * 365.0 * 2800.0), "{}", a.volume());
    assert!(close(b.volume(), (4000.0 + 3635.0) / 2.0 * 365.0 * 2800.0), "{}", b.volume());
    assert_eq!(a.faces.len(), 6);
}

#[test]
fn a_separation_line_at_a_corner_changes_no_wall() {
    let corner = |more: Value| {
        let mut walls =
            vec![wall("a", [[0, 0], [4000, 0]], "w365", true), wall("b", [[4000, 0], [4000, 3000]], "w365", true)];
        walls.extend(more.as_array().unwrap().iter().cloned());
        all(&building(storey(json!(walls), json!([])), json!({})))
    };
    let line = |id: &str, line: [[i64; 2]; 2]| json!({ "id": id, "line": line, "kind": "separation" });
    let plain = corner(json!([]));
    // A separation line ending in the corner: the two walls are mitred as without it, and it has no solid.
    let with = corner(json!([line("s", [[4000, 0], [2000, 2000]])]));
    assert_eq!(with.len(), plain.len());
    for id in ["a", "b"] {
        assert!(close(whole(&with, id).volume(), whole(&plain, id).volume()), "{id}");
    }
    // One ending at a wall's free end leaves that end square.
    let free = corner(json!([line("s", [[0, 0], [0, 2000]])]));
    assert!(close(whole(&free, "a").volume(), whole(&plain, "a").volume()));
}

#[test]
fn an_inner_wall_ends_at_the_face_of_the_wall_it_runs_into() {
    // The inner wall's line runs on to the exterior wall's line, its outer face.
    let walls = json!([
        wall("outer", [[0, 0], [6000, 0]], "w365", true),
        wall("inner", [[3000, 3000], [3000, 0]], "w115", false)
    ]);
    let out = all(&building(storey(walls, json!([])), json!({})));
    let inner = whole(&out, "inner");
    assert!(close(inner.volume(), (3000.0 - 365.0) * 115.0 * 2800.0), "{}", inner.volume());
    assert!(close(whole(&out, "outer").volume(), 6000.0 * 365.0 * 2800.0));
}

#[test]
fn a_wall_ends_under_the_drawn_roof_across_its_thickness() {
    // A gable roof over 10 by 8 m, its eaves at 2,8 m, its ridge along x at 5,8 m; a storey 6 m high under it.
    let roof = json!({ "roof": { "kind": "gable", "rect": { "x": [0, 10000], "y": [0, 8000] }, "ridge": "x",
        "eaves": 2800, "top": 5800 } });
    let walls = json!([
        wall("eaves", [[0, 0], [10000, 0]], "w365", true),
        wall("gable", [[10000, 0], [10000, 8000]], "w365", true)
    ]);
    let st = json!([{ "id": "eg", "level": 0, "height": 6000, "walls": walls }]);
    let out = all(&building(st, roof));
    // The roof rises 0,75 mm per mm from the eaves.
    let eaves = whole(&out, "eaves");
    assert_eq!(heights(eaves), (0.0, 2800.0 + 0.75 * 365.0));
    // The wall under the eaves is a trapezoid across its thickness, mitred at the gable.
    let across = (2800.0 + 2800.0 + 0.75 * 365.0) / 2.0 * 365.0;
    let mitre = {
        // The wedge the mitre takes: over the triangle 365 by 365 in plan, the height at each point.
        let h = |y: f64| 2800.0 + 0.75 * y;
        // ∫ over y from 0 to 365 of (365 − y) · h(y): the triangle's width at y is what lies beyond the mitre.
        let n = 10_000;
        (0..n).map(|i| (i as f64 + 0.5) * 365.0 / n as f64).map(|y| y * h(y) * 365.0 / n as f64).sum::<f64>()
    };
    assert!(
        (eaves.volume() - (across * 10000.0 - mitre)).abs() < 1e4,
        "{} {}",
        eaves.volume(),
        across * 10000.0 - mitre
    );
    // The gable wall follows both slopes up to the ridge.
    let gable = whole(&out, "gable");
    assert_eq!(heights(gable), (0.0, 5800.0));
    let n = 80_000;
    let area: f64 = (0..n)
        .map(|i| (i as f64 + 0.5) * 8000.0 / n as f64)
        .map(|y| {
            let h = 2800.0 + 0.75 * y.min(8000.0 - y);
            // The wall's width at y: less at its mitred end, whole at its free one.
            let width = y.min(365.0);
            h * width * 8000.0 / n as f64
        })
        .sum();
    assert!((gable.volume() - area).abs() < area * 1e-6, "{} {}", gable.volume(), area);
}

/// A level roof plate 200 mm thick with its upper face at `top`, from x0 to x1 over y from 0 to 8 m.
fn level(id: &str, top: i64, x0: i64, x1: i64, holes: Value) -> Value {
    json!({ "id": id, "plate": {
        "plane": { "points": [[x0, 0, top], [x1, 0, top], [x0, 8000, top]] },
        "outline": [[0, 0], [x1 - x0, 0], [x1 - x0, 8000], [0, 8000]],
        "holes": holes,
        "thickness": 200
    } })
}

#[test]
fn a_wall_ends_under_a_roof_plate_and_one_standing_on_it_does_not() {
    // A flat roof with its top at 3,0 m; under it a wall with a top of its own at 3,6 m, on it an Attika.
    let mut under = wall("under", [[0, 4000], [10000, 4000]], "w365", false);
    under["top"] = json!(3600);
    let mut attika = wall("attika", [[0, 2000], [10000, 2000]], "w365", false);
    (attika["bottom"], attika["top"]) = (json!(3000), json!(3600));
    let b = building(
        storey(json!([under, attika]), json!([])),
        json!({ "roofs": [level("roof", 3000, 0, 10000, json!([]))] }),
    );
    let out = all(&b);
    assert_eq!(heights(whole(&out, "under")), (0.0, 2800.0));
    assert_eq!(heights(whole(&out, "attika")), (3000.0, 3600.0));
    let roof = out.iter().find(|s| s.kind == Kind::Roof).expect("the roof plate");
    assert!(close(roof.volume(), 10000.0 * 8000.0 * 200.0));
    assert_eq!(roof.storey, None);
}

#[test]
fn a_wall_under_a_hole_in_the_roof_goes_through_it() {
    // A dormer's opening in the plate from x = 2 to 4 m: the wall, 4 m high of its own, ends at the plate's underside
    // (2,8 m) but for those 2 m.
    let hole = json!([[[2000, 3000], [2000, 5000], [4000, 5000], [4000, 3000]]]);
    let mut w = wall("w", [[0, 4000], [10000, 4000]], "w115", false);
    w["top"] = json!(4000);
    let b = building(storey(json!([w]), json!([])), json!({ "roofs": [level("roof", 3000, 0, 10000, hole)] }));
    let out = all(&b);
    assert!(close(whole(&out, "w").volume(), (10000.0 * 2800.0 + 2000.0 * 1200.0) * 115.0));
    let roof = out.iter().find(|s| s.kind == Kind::Roof).expect("the roof plate");
    assert!(close(roof.volume(), (10000.0 * 8000.0 - 2000.0 * 2000.0) * 200.0));
}

#[test]
fn a_storey_set_back_on_a_roof_terrace_ends_under_the_roof_above_it() {
    // The terrace's plate up to 3,0 m over x from 0 to 4 m, the main roof's up to 6,0 m over everything. A wall of the
    // upper storey (floor at 3,0 m) over both: under the main roof's underside all along.
    let roofs = json!([level("terrace", 3000, 0, 4000, json!([])), level("main", 6000, 0, 10000, json!([]))]);
    let st = json!([{ "id": "og", "level": 3000, "height": 3000,
        "walls": [wall("w", [[0, 4000], [10000, 4000]], "w115", false)] }]);
    let out = all(&building(st, json!({ "roofs": roofs })));
    assert_eq!(heights(whole(&out, "w")), (3000.0, 5800.0));
    assert!(close(whole(&out, "w").volume(), 10000.0 * 2800.0 * 115.0));
}

#[test]
fn a_window_under_a_roof_slope_is_open_to_the_roof() {
    // A mono-pitch roof from 2,0 m at x = 0 up to 4,0 m at x = 10 m; a window whose top the roof cuts.
    let roof = json!({ "roofs": [{ "id": "roof", "plate": {
        "plane": { "points": [[0, 0, 2000], [0, 8000, 2000], [10000, 0, 4000]] },
        "outline": [[0, 0], [8000, 0], [8000, 10200], [0, 10200]],
        "thickness": 0
    } }] });
    let openings = json!([{ "id": "window", "host": "w", "offset": 500, "sill": 1000, "width": 2000, "height": 1300 }]);
    let st = json!([{ "id": "eg", "level": 0, "height": 5000,
        "walls": [wall("w", [[0, 4000], [10000, 4000]], "w115", false)], "openings": openings }]);
    let out = all(&building(st, roof));
    // The wall without the window, under the roof: a trapezoid from 2,0 to 4,0 m.
    let full = 10000.0 * 3000.0 * 115.0;
    let window = out.iter().find(|s| s.kind == Kind::Opening).expect("the window");
    assert!(
        close(whole(&out, "w").volume() + window.volume(), full),
        "{} {}",
        whole(&out, "w").volume(),
        window.volume()
    );
    // The window from 1,0 m up to 2,3 m, less what the roof cuts off between x = 0,5 and 1,5 m (2,1 to 2,3 m).
    assert!(close(window.volume(), (2000.0 * 1300.0 - 1000.0 * 200.0 / 2.0) * 115.0), "{}", window.volume());
    // The plate without thickness is a surface.
    assert!(out.iter().any(|s| s.kind == Kind::Roof && s.sheet));
}

#[test]
fn slabs_elements_and_what_has_no_solid() {
    let element = json!({ "id": "e1", "kind": "wall", "of": "plated", "layer": 0, "label": "BSP 100", "plate": {
        "plane": { "points": [[0, 6000, 0], [4000, 6000, 0], [0, 6000, 2800]] },
        "outline": [[0, 0], [4000, 0], [4000, 2800], [0, 2800]],
        "thickness": 100
    } });
    let st = json!([{ "id": "eg", "level": 0, "height": 2800,
        "walls": [
            { "id": "plated", "line": [[0, 6000], [4000, 6000]], "elements": ["e1"] },
            { "id": "bare", "line": [[0, 7000], [4000, 7000]] },
            { "id": "line", "line": [[0, 3000], [4000, 3000]], "kind": "separation" }
        ],
        "slabs": [
            { "id": "slab", "outline": [[0, 0], [6000, 0], [6000, 5000], [0, 5000]],
              "holes": [[[1000, 1000], [1000, 2000], [3000, 2000], [3000, 1000]]], "top": 0, "construction": "slab200" },
            { "id": "unbuilt", "outline": [[0, 0], [6000, 0], [6000, 5000]], "top": 0 }
        ],
        "elements": [element] }]);
    let b = building(st, json!({}));
    let (_, left) = solids(&b);
    assert_eq!(
        left.iter().map(|l| (l.id.0.as_str(), l.why)).collect::<Vec<_>>(),
        [("bare", Why::NoBody), ("unbuilt", Why::NoBuildUp)]
    );
    let out = all(&b);
    assert_eq!(out.len(), 2);
    let slab = out.iter().find(|s| s.kind == Kind::Slab).expect("the slab");
    assert!(close(slab.volume(), (6000.0 * 5000.0 - 2000.0 * 1000.0) * 200.0));
    assert_eq!(heights(slab), (-200.0, 0.0));
    let plate = out.iter().find(|s| s.element.is_some()).expect("the element's plate");
    assert_eq!(
        (plate.kind, plate.id.0.as_str(), plate.layer, plate.material.as_deref()),
        (Kind::Wall, "plated", Some(0), Some("BSP 100"))
    );
    assert!(close(plate.volume(), 4000.0 * 2800.0 * 100.0));
}

#[test]
fn between_walls_of_abutting_parts_meet_without_overlap() {
    let b: Building = serde_json::from_value(json!({
        "schema": "1.2",
        "id": "b",
        "parts": [
            {
                "id": "p1",
                "storeys": [{
                    "id": "s1", "level": 0, "height": 2800,
                    "walls": [
                        { "id": "w1", "line": [[5000, 0], [5000, 4000]], "construction": "half", "exterior": true, "between": "w2" }
                    ]
                }]
            },
            {
                "id": "p2",
                "storeys": [{
                    "id": "s2", "level": 0, "height": 2800,
                    "walls": [
                        { "id": "w2", "line": [[5000, 4000], [5000, 0]], "construction": "half", "exterior": true, "between": "w1" }
                    ]
                }]
            }
        ],
        "constructions": [
            { "id": "half", "name": "Trennwand halb", "layers": [{ "material": { "name": "KS" }, "thickness": 0.12 }] }
        ]
    }))
    .unwrap();
    assert_eq!(b.parts[0].storeys[0].walls[0].between.as_ref().map(|id| id.0.as_str()), Some("w2"));
    let out = all(&b);
    let xs = |id: &str| {
        let s = whole(&out, id);
        let x = || s.faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[0]);
        (x().fold(f64::MAX, f64::min), x().fold(f64::MIN, f64::max))
    };
    // Part 1's half-wall sits to the left of (5000,0)->(5000,4000), Part 2's to the left of (5000,4000)->(5000,0).
    assert_eq!(xs("w1"), (4880.0, 5000.0));
    assert_eq!(xs("w2"), (5000.0, 5120.0));
    assert!(close(whole(&out, "w1").volume() + whole(&out, "w2").volume(), 4000.0 * 240.0 * 2800.0));
}

#[test]
fn an_opening_in_a_wall_between_parts_goes_through_both_halves() {
    // Two halves of 120 mm on x = 5000, the second part's storey 300 mm higher. A door in the first half and a window
    // in the second: each takes its box out of both halves, at its own storey's heights and along its own wall's line.
    let b: Building = serde_json::from_value(json!({
        "schema": "1.2",
        "id": "b",
        "parts": [
            {
                "id": "p1",
                "storeys": [{
                    "id": "s1", "level": 0, "height": 2800,
                    "walls": [
                        { "id": "w1", "line": [[5000, 0], [5000, 4000]], "construction": "half", "exterior": true, "between": "w2" }
                    ],
                    "openings": [
                        { "id": "door", "host": "w1", "kind": "door", "offset": 500, "sill": 0, "width": 1000, "height": 2100 }
                    ]
                }]
            },
            {
                "id": "p2",
                "storeys": [{
                    "id": "s2", "level": 300, "height": 2800,
                    "walls": [
                        { "id": "w2", "line": [[5000, 4000], [5000, 0]], "construction": "two", "exterior": true, "between": "w1" }
                    ],
                    "openings": [
                        { "id": "window", "host": "w2", "offset": 500, "sill": 900, "width": 800, "height": 1000 }
                    ]
                }]
            }
        ],
        "constructions": [
            { "id": "half", "name": "Trennwand halb", "layers": [{ "material": { "name": "KS" }, "thickness": 0.12 }] },
            { "id": "two", "name": "Trennwand halb", "layers": [
                { "material": { "name": "KS" }, "thickness": 0.1 },
                { "material": { "name": "Putz" }, "thickness": 0.02 }
            ] }
        ]
    }))
    .unwrap();
    let out = all(&b);
    let (door, window) = (1000.0 * 2100.0 * 120.0, 800.0 * 1000.0 * 120.0);
    // Each half loses both boxes: the door (y 500 to 1500, z 0 to 2100, in the second half from its floor at 300) and
    // the window (y 2700 to 3500 by the second wall's line, z 1200 to 2200).
    assert!(
        close(whole(&out, "w1").volume(), 4000.0 * 120.0 * 2800.0 - door - window),
        "{}",
        whole(&out, "w1").volume()
    );
    let door_in_w2 = 1000.0 * (2100.0 - 300.0) * 120.0;
    assert!(close(whole(&out, "w2").volume(), 4000.0 * 120.0 * 2800.0 - door_in_w2 - window));
    let layers: f64 = out.iter().filter(|s| s.id.0 == "w2" && s.layer.is_some()).map(|s| s.volume()).sum();
    assert!(close(layers, whole(&out, "w2").volume()), "the layers have the same openings");
    // Each opening has a solid in each half: the host's first (its own part and storey), then the partner's.
    let pieces = |id: &str| -> Vec<(usize, Option<usize>, f64)> {
        (out.iter())
            .filter(|s| s.kind == Kind::Opening && s.id.0 == id)
            .map(|s| (s.part, s.storey, s.volume()))
            .collect()
    };
    let d = pieces("door");
    assert_eq!(d.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), [(0, Some(0)), (1, Some(0))]);
    assert!(close(d[0].2, door) && close(d[1].2, door_in_w2), "{d:?}");
    let w = pieces("window");
    assert_eq!(w.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), [(0, Some(0)), (1, Some(0))]);
    assert!(close(w[0].2, window) && close(w[1].2, window), "{w:?}");
    let xs = |s: &Solid| {
        let x = || s.faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[0]);
        (x().fold(f64::MAX, f64::min), x().fold(f64::MIN, f64::max))
    };
    let window_pieces: Vec<&Solid> = out.iter().filter(|s| s.kind == Kind::Opening && s.id.0 == "window").collect();
    assert_eq!(xs(window_pieces[0]), (4880.0, 5000.0));
    assert_eq!(xs(window_pieces[1]), (5000.0, 5120.0));
    assert_eq!(heights(window_pieces[0]), (1200.0, 2200.0));
    // Nothing is left without a solid; a wall that names a partner who does not name it back cuts nothing of it.
    assert!(without(&b, &out).is_empty());
    let mut one_way = b.clone();
    one_way.parts[1].storeys[0].walls[0].between = None;
    let out = all(&one_way);
    assert!(close(whole(&out, "w1").volume(), 4000.0 * 120.0 * 2800.0 - door));
    assert_eq!(out.iter().filter(|s| s.kind == Kind::Opening && s.id.0 == "door").count(), 1);
}

#[test]
fn roof_openings_cut_their_host_plate_and_work_on_drawn_roofs() {
    // 3:4 gable roof plate (slope length 5000, cos = 0.8, thickness 200) + a flat plate + a drawn gable.
    let roof_s = json!({ "id": "rs", "plate": {
        "plane": { "points": [[0, 0, 3000], [10000, 0, 3000], [0, 4000, 6000]] },
        "outline": [[0, 0], [10000, 0], [10000, 5000], [0, 5000]],
        "thickness": 200
    } });
    let flat_p = level("flat", 3000, 0, 6000, json!([]));
    let b = building(
        json!([]),
        json!({
            "roof": { "kind": "gable", "rect": { "x": [0, 10000], "y": [0, 8000] }, "ridge": "x", "eaves": 3000, "top": 6000 },
            "roofs": [roof_s, flat_p],
            "roofOpenings": [
                { "id": "dff", "host": "rs", "at": [5000, 2000], "width": 780, "height": 1400 },
                { "id": "dome", "host": "flat", "at": [3000, 4000], "width": 1000, "height": 800, "angle": 45.0 },
                { "id": "drawn_dff", "at": [5000, 6000], "width": 780, "height": 1400 },
                { "id": "outside", "host": "rs", "at": [15000, 2000], "width": 780, "height": 1400 },
                { "id": "bad_host", "host": "missing", "at": [5000, 2000], "width": 780, "height": 1400 }
            ]
        }),
    );
    let out = all(&b);
    let rs = out.iter().find(|s| s.kind == Kind::Roof && s.id.0 == "rs").unwrap();
    let dff = out.iter().find(|s| s.kind == Kind::Opening && s.id.0 == "dff").unwrap();
    assert!(close(dff.volume(), 780.0 * 1400.0 * 200.0), "{}", dff.volume());
    assert!(close(rs.volume() + dff.volume(), 10000.0 * 5000.0 * 200.0));

    let flat = out.iter().find(|s| s.kind == Kind::Roof && s.id.0 == "flat").unwrap();
    let dome = out.iter().find(|s| s.kind == Kind::Opening && s.id.0 == "dome").unwrap();
    assert!(close(dome.volume(), 1000.0 * 800.0 * 200.0), "{}", dome.volume());
    assert!(close(flat.volume() + dome.volume(), 6000.0 * 8000.0 * 200.0));

    // Unhosted DFF on the drawn roof is a sheet with area 780 × 1400.
    let drawn_dff = out.iter().find(|s| s.kind == Kind::Opening && s.id.0 == "drawn_dff").unwrap();
    assert!(drawn_dff.sheet);
    let n = bzf_solids::newell(&drawn_dff.faces[0].rings[0]);
    let area = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() / 2.0;
    assert!(close(area, 780.0 * 1400.0), "{area}");

    let missing = without(&b, &out);
    assert!(missing.iter().any(|w| w.id.0 == "outside" && w.rule == Rule::NoBody));
    assert!(missing.iter().any(|w| w.id.0 == "bad_host" && w.rule == Rule::Host));
}

#[test]
fn dormers_of_every_kind_produce_closed_walls_roof_and_openings() {
    // 3:4 gable roof (eaves 3000, top 6000) with roof plate (thickness 200, lower face 2750 + 0.75*y).
    let roof_s = json!({ "id": "rs", "plate": {
        "plane": { "points": [[0, 0, 3000], [16000, 0, 3000], [0, 4000, 6000]] },
        "outline": [[0, 0], [16000, 0], [16000, 5000], [0, 5000]],
        "thickness": 200
    } });
    let b = building(
        // An attic interior wall running under the flat dormer (x = 1500, y = 800..2400) rises to its roof (5000),
        // well above the main roof's underside (3350..4550).
        json!([{
            "id": "dg", "level": 2800, "height": 3200,
            "walls": [wall("attic", [[1500, 800], [1500, 2400]], "w115", false)]
        }]),
        json!({
            "roofs": [roof_s],
            "dormers": [
                {
                    "id": "flat_d", "kind": "flat",
                    "outline": [[500, 800], [2500, 800], [2500, 2400], [500, 2400]],
                    "eaves": 5200, "host": "rs",
                    "frontConstruction": "slab200", "cheekConstruction": "slab200", "roofConstruction": "slab200",
                    "openings": [
                        { "id": "w_front", "side": "front", "offset": 400, "bottom": 3800, "width": 1200, "height": 1000 },
                        { "id": "w_left", "side": "left", "offset": 900, "bottom": 4200, "width": 400, "height": 600 }
                    ]
                },
                {
                    "id": "gable_d", "kind": "gable",
                    "outline": [[4000, 800], [6000, 800], [6000, 2800], [4000, 2800]],
                    "eaves": 5000, "top": 5800, "host": "rs",
                    "frontConstruction": "slab200", "cheekConstruction": "slab200", "roofConstruction": "slab200"
                },
                {
                    "id": "hip_d", "kind": "hip",
                    "outline": [[8000, 800], [10000, 800], [10000, 2800], [8000, 2800]],
                    "eaves": 5000, "top": 5800, "hipRun": 800, "host": "rs",
                    "frontConstruction": "slab200", "cheekConstruction": "slab200", "roofConstruction": "slab200"
                },
                {
                    "id": "flush_d", "kind": "shed",
                    "outline": [[12000, 0], [14000, 0], [14000, 2400], [12000, 2400]],
                    "bottom": 2800, "eaves": 5000, "top": 5400, "host": "rs",
                    "frontConstruction": "slab200", "cheekConstruction": "slab200", "roofConstruction": "slab200"
                },
                {
                    "id": "bad_d", "kind": "flat",
                    "outline": [[0, 0], [1000, 0], [1000, 1000], [0, 1000]],
                    "eaves": 5000, "host": "missing"
                }
            ]
        }),
    );
    let out = all(&b);
    for id in ["flat_d", "gable_d", "hip_d", "flush_d"] {
        assert!(out.iter().any(|s| s.kind == Kind::Wall && s.id.0 == id), "{id} walls");
        assert!(out.iter().any(|s| s.kind == Kind::Roof && s.id.0 == id), "{id} roof");
    }
    // Flat dormer roof: 2000 × 1600 × 200 exact.
    let flat_roof = out.iter().find(|s| s.kind == Kind::Roof && s.id.0 == "flat_d").unwrap();
    assert!(close(flat_roof.volume(), 2000.0 * 1600.0 * 200.0), "{}", flat_roof.volume());
    // Front window of flat dormer: 1200 × 1000 × 200 exact.
    let wf = out.iter().find(|s| s.kind == Kind::Opening && s.id.0 == "w_front").unwrap();
    assert!(close(wf.volume(), 1200.0 * 1000.0 * 200.0), "{}", wf.volume());
    assert!(out.iter().any(|s| s.kind == Kind::Opening && s.id.0 == "w_left"));
    // Attic wall under the flat dormer reaches 5000 (flat dormer roof underside), above the main roof at y = 800 (3350).
    let attic = whole(&out, "attic");
    assert_eq!(heights(attic), (2800.0, 5000.0));
    // Host roof plate has all 4 dormer cutouts (including flush_d notched cleanly at v = 0!).
    let rs = out.iter().find(|s| s.kind == Kind::Roof && s.id.0 == "rs").unwrap();
    let cut_plan = 2000.0 * 1600.0 + 2000.0 * 2000.0 + 2000.0 * 2000.0 + 2000.0 * 2400.0;
    assert!(close(rs.volume(), (16000.0 * 5000.0 - cut_plan / 0.8) * 200.0), "{}", rs.volume());

    let missing = without(&b, &out);
    assert!(missing.iter().any(|w| w.id.0 == "bad_d" && w.rule == Rule::Host));
}

#[test]
fn a_half_of_a_wall_between_parts_is_cut_as_an_exterior_wall_whatever_it_says() {
    // Two parts on x = 5000, each a ring of four walls of 365 mm; the halves on the shared line of 120 mm. The halves
    // say `exterior: false` as SOLIDS.md has them write; with `true` they give the same solids.
    let ring = |p: &str, x0: i64, x1: i64, half: &str, partner: &str, exterior: bool| {
        let (a, b, c, d) = ([x0, 0], [x1, 0], [x1, 4000], [x0, 4000]);
        let lines = [[a, b], [b, c], [c, d], [d, a]];
        let walls: Vec<Value> = (lines.iter().enumerate())
            .map(|(k, l)| {
                let on_line = l[0][0] == 5000 && l[1][0] == 5000;
                if on_line {
                    json!({ "id": half, "line": l, "construction": "half", "exterior": exterior, "between": partner })
                } else {
                    wall(&format!("{p}{k}"), *l, "w365", true)
                }
            })
            .collect();
        json!({ "id": p, "storeys": [{ "id": format!("{p}-eg"), "level": 0, "height": 2800, "walls": walls }] })
    };
    let make = |exterior: bool| -> Building {
        serde_json::from_value(json!({
            "schema": "1.2",
            "id": "b",
            "parts": [ring("p1", 0, 5000, "h1", "h2", exterior), ring("p2", 5000, 9000, "h2", "h1", exterior)],
            "constructions": [
                { "id": "w365", "name": "Außenwand", "layers": [{ "material": { "name": "Ziegel" }, "thickness": 0.365 }] },
                { "id": "half", "name": "Trennwand", "layers": [{ "material": { "name": "KS" }, "thickness": 0.12 }] }
            ]
        }))
        .unwrap()
    };
    let (a, b) = (all(&make(false)), all(&make(true)));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!((&x.id, x.kind, x.layer), (&y.id, y.kind, y.layer));
        assert_eq!(x.faces, y.faces, "{:?}", x.id);
    }
}

#[test]
fn a_dormer_whose_outline_is_no_rectangle_has_no_solid() {
    let roof_s = json!({ "id": "rs", "plate": {
        "plane": { "points": [[0, 0, 3000], [16000, 0, 3000], [0, 4000, 6000]] },
        "outline": [[0, 0], [16000, 0], [16000, 5000], [0, 5000]],
        "thickness": 200
    } });
    let dormer = |outline: Value| {
        json!({ "id": "d", "kind": "shed", "outline": outline, "eaves": 5200, "top": 5600, "host": "rs",
                "frontConstruction": "slab200", "cheekConstruction": "slab200", "roofConstruction": "slab200" })
    };
    let solids_of = |outline: Value| {
        let b = building(json!([]), json!({ "roofs": [roof_s.clone()], "dormers": [dormer(outline)] }));
        let out = all(&b);
        (out.iter().filter(|s| s.id.0 == "d").count(), without(&b, &out))
    };
    let (n, left) = solids_of(json!([[1000, 800], [3000, 800], [3000, 2400], [1000, 2400]]));
    assert_eq!(n, 2, "a rectangle: its walls and its roof");
    assert!(left.is_empty());
    let (n, left) = solids_of(json!([[1000, 800], [3000, 800], [2800, 2400], [1200, 2400]]));
    assert_eq!(n, 0, "a trapezoid has no rule yet");
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].id.0.as_str(), left[0].kind, left[0].rule), ("d", Kind::Roof, Rule::NoBody));
}

/// A component's extrusion (SOLIDS.md, "Components"): its profile in plan where it runs straight up or down, across a
/// horizontal or sloping direction otherwise; a build-up sliced along it; and the components without a solid.
#[test]
fn components_are_their_extrusions_and_their_layers_slice_them() {
    let column = json!({ "id": "c", "kind": "column", "material": { "name": "Stahlbeton" },
        "body": { "kind": "extrusion", "profile": [[0, 0], [300, 0], [300, 300], [0, 300]], "at": [1000, 2000, 0], "length": 2800 } });
    // A pile from its head down, its profile written clockwise: the region it encloses counts.
    let pile = json!({ "id": "p", "kind": "pile",
        "body": { "kind": "extrusion", "profile": [[0, 0], [0, 400], [400, 400], [400, 0]], "at": [0, 0, -500], "direction": [0, 0, -1], "length": 6000 } });
    // A beam along y, its profile across it: u runs along -x, v upwards.
    let beam = json!({ "id": "b", "kind": "beam",
        "body": { "kind": "extrusion", "profile": [[-100, -400], [100, -400], [100, 0], [-100, 0]], "at": [3000, 0, 2800], "direction": [0, 5, 0], "length": 5000 } });
    // A stringer rising at 30° along x.
    let stringer = json!({ "id": "s", "kind": "stair",
        "body": { "kind": "extrusion", "profile": [[0, 0], [60, 0], [60, 250], [0, 250]], "at": [0, 0, 0], "direction": [1732, 0, 1000], "length": 4000 } });
    // A ceiling of two layers hung under a slab, swept downwards from the slab: battens first, then the boards.
    let covering = json!({ "id": "k", "kind": "covering", "construction": "ceiling", "of": "slab",
        "body": { "kind": "extrusion", "profile": [[0, 0], [4000, 0], [4000, 3000], [0, 3000]], "at": [0, 0, 2600], "direction": [0, 0, -1], "length": 40 } });
    let none =
        json!({ "id": "n", "kind": "railing", "quantities": [{ "quantity": "length", "value": 12.5, "unit": "m" }] });
    let kept = json!({ "id": "i", "kind": "stair", "solid": "i" });
    let crossed = json!({ "id": "x", "kind": "plate",
        "body": { "kind": "extrusion", "profile": [[0, 0], [1000, 1000], [1000, 0], [0, 1000]], "at": [0, 0, 0], "length": 10 } });
    let newer = json!({ "id": "v", "kind": "beam", "body": { "kind": "sweep", "path": [] } });
    // A hollow mullion: a 50 × 150 tube with walls of 3 mm.
    let tube = json!({ "id": "h", "kind": "member",
        "body": { "kind": "extrusion", "profile": [[0, 0], [50, 0], [50, 150], [0, 150]],
            "holes": [[[3, 3], [3, 147], [47, 147], [47, 3]]], "at": [0, 0, 0], "length": 3000 } });
    let storeys = json!([{ "id": "eg", "level": 0, "height": 2800,
        "components": [column, pile, beam, stringer, covering, none, kept, crossed, newer, tube] }]);
    let mut b = building(
        storeys,
        json!({ "components": [{ "id": "t", "kind": "column",
        "body": { "kind": "extrusion", "profile": [[0, 0], [200, 0], [200, 200]], "at": [0, 0, 0], "length": 6000 } }] }),
    );
    b.constructions.push(
        serde_json::from_value(json!({ "id": "ceiling", "name": "Abhangdecke", "layers": [
            { "material": { "name": "Lattung" }, "thickness": 0.025 },
            { "material": { "name": "Gipskarton" }, "thickness": 0.015 }
        ] }))
        .unwrap(),
    );
    let out = all(&b);
    let of = |id: &str| -> Vec<&Solid> { out.iter().filter(|s| s.kind == Kind::Component && s.id.0 == id).collect() };

    let c = of("c");
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].material.as_deref(), Some("Stahlbeton"));
    assert_eq!(c[0].storey, Some(0));
    assert!(close(c[0].volume(), 300.0 * 300.0 * 2800.0));
    assert_eq!(heights(c[0]), (0.0, 2800.0));
    let xs: Vec<f64> = c[0].faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[0]).collect();
    assert!(xs.iter().all(|x| (1000.0..=1300.0).contains(x)), "drawn as in plan: {xs:?}");

    let p = of("p");
    assert!(close(p[0].volume(), 400.0 * 400.0 * 6000.0));
    assert_eq!(heights(p[0]), (-6500.0, -500.0));

    let beam = of("b");
    assert!(close(beam[0].volume(), 200.0 * 400.0 * 5000.0));
    assert_eq!(heights(beam[0]), (2400.0, 2800.0));
    let ys: Vec<f64> = beam[0].faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[1]).collect();
    assert!(ys.iter().all(|y| (-1e-6..=5000.0 + 1e-6).contains(y)));

    let s = of("s");
    assert!(close(s[0].volume(), 60.0 * 250.0 * 4000.0));
    let (low, high) = heights(s[0]);
    assert!((high - low - (2000.0 + 250.0 * 1732.0 / 2000.0)).abs() < 1.0, "{low} {high}");

    // The whole covering, then a slice per layer from its top down, which together fill it.
    let k = of("k");
    assert_eq!(k.len(), 3);
    assert_eq!((k[0].layer, k[1].layer, k[2].layer), (None, Some(0), Some(1)));
    // Swept down from under the slab, the first layer (the battens) lies at the profile, the boards below them.
    assert_eq!(k[1].material.as_deref(), Some("Lattung"));
    assert_eq!(heights(k[1]), (2575.0, 2600.0));
    assert_eq!(heights(k[2]), (2560.0, 2575.0));
    assert!(close(k[1].volume() + k[2].volume(), k[0].volume()));

    let h = of("h");
    assert!(close(h[0].volume(), (50.0 * 150.0 - 44.0 * 144.0) * 3000.0));
    assert_eq!(h[0].faces.len(), 2 + 4 + 4);

    // A part's component stands in no storey.
    assert_eq!(of("t")[0].storey, None);
    assert!(close(of("t")[0].volume(), 200.0 * 200.0 / 2.0 * 6000.0));

    let rules: Vec<(String, Rule)> = without(&b, &out).into_iter().map(|w| (w.id.0, w.rule)).collect();
    assert_eq!(
        rules,
        vec![
            ("n".into(), Rule::NoBody),
            ("i".into(), Rule::Imported),
            ("x".into(), Rule::NoBody),
            ("v".into(), Rule::NoBody)
        ]
    );
    assert!(of("x").is_empty() && of("v").is_empty());
}

/// A ring is simple where it has three corners or more, none twice, an area, and no edge meets another but at the
/// corner they share.
#[test]
fn which_profiles_are_simple() {
    use bzf_solids::simple;
    assert!(simple(&[[0, 0], [10, 0], [0, 10]]));
    assert!(simple(&[[0, 0], [10, 0], [10, 10], [5, 3], [0, 10]]));
    assert!(simple(&[[0, 0], [0, 10], [10, 10], [10, 0]]));
    assert!(!simple(&[[0, 0], [10, 0]]));
    assert!(!simple(&[[0, 0], [10, 0], [20, 0]]));
    assert!(!simple(&[[0, 0], [10, 0], [10, 10], [0, 0], [0, 5]]));
    assert!(!simple(&[[0, 0], [10, 10], [10, 0], [0, 10]]));
    assert!(!simple(&[[0, 0], [10, 0], [10, 10], [10, 5], [0, 10]]));
    assert!(!simple(&[[0, 0], [10, 0], [5, 0], [5, 10]]));
    assert!(!simple(&[[0, 0], [10, 0], [10, 10], [0, 10], [5, 0]]));
}

/// A hollow section's holes lie wholly inside its profile, apart from it and from one another.
#[test]
fn which_sections_have_a_solid() {
    use bzf_solids::section;
    let square = [[0, 0], [100, 0], [100, 100], [0, 100]];
    assert!(section(&square, &[]));
    assert!(section(&square, &[vec![[10, 10], [40, 10], [40, 40]], vec![[60, 60], [90, 60], [90, 90]]]));
    assert!(!section(&square, &[vec![[10, 10], [140, 10], [140, 40]]]));
    assert!(!section(&square, &[vec![[0, 10], [40, 10], [40, 40]]]));
    assert!(!section(&square, &[vec![[200, 200], [240, 200], [240, 240]]]));
    assert!(!section(&square, &[vec![[10, 10], [90, 10], [90, 90], [10, 90]], vec![[20, 20], [30, 20], [30, 30]]]));
    assert!(!section(&square, &[vec![[10, 10], [50, 10], [50, 50]], vec![[50, 10], [80, 10], [80, 50]]]));
}

/// The profile's frame is that of the direction as written: just off the vertical it turns, and downwards it mirrors,
/// so an asymmetric section (an angle) lies otherwise than on an exactly vertical direction.
#[test]
fn the_frame_is_that_of_the_direction_as_written() {
    use bzf_solids::frame;
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3);
    let (u, v, _) = frame([0, 0, -1]).unwrap();
    assert!(near(u, [1.0, 0.0, 0.0]) && near(v, [0.0, 1.0, 0.0]));
    let (u, v, _) = frame([1, 0, 1000]).unwrap();
    assert!(near(u, [0.0, 1.0, 0.0]) && near(v, [-1.0, 0.0, 0.0]), "a quarter turn: {u:?} {v:?}");
    let (u, v, _) = frame([1, 0, -1000]).unwrap();
    assert!(near(u, [0.0, 1.0, 0.0]) && near(v, [1.0, 0.0, 0.0]), "mirrored: {u:?} {v:?}");
    // An angle 100 × 50 swept down: written exactly vertical its long leg lies along x, just off the vertical along y.
    let angle = |direction: [i64; 3]| {
        let pile = json!({ "id": "a", "kind": "pile", "body": { "kind": "extrusion",
            "profile": [[0, 0], [100, 0], [100, 10], [10, 10], [10, 50], [0, 50]], "at": [0, 0, 0], "direction": direction, "length": 1000 } });
        let b = building(json!([{ "id": "eg", "level": 0, "components": [pile] }]), json!({}));
        let out = all(&b);
        let xs: Vec<f64> = out[0].faces.iter().flat_map(|f| &f.rings).flatten().map(|p| p[0]).collect();
        xs.iter().fold(f64::MIN, |a, b| a.max(*b)) - xs.iter().fold(f64::MAX, |a, b| a.min(*b))
    };
    assert!((angle([0, 0, -1]) - 100.0).abs() < 1e-6);
    assert!(angle([1, 0, -1000]) < 51.0);
}
