//! A station's floor plan: rooms off a central spine, split until they are small enough.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Style, Title};
use std::f32::consts::{FRAC_PI_4, PI, TAU};

const WALL: f32 = 7.0;
const DOOR: f32 = 26.0;
/// Metres to a unit of the page.
const METRES: f32 = 0.028;

/// A wall from `a` to `b` along one axis, with a gap and a swinging door at each of `doors`.
fn wall(d: &mut Draft, level: bool, fixed: f32, (a, b): (f32, f32), mut doors: Vec<f32>, th: f32) {
    let at = |u: f32, off: f32| -> Point {
        if level {
            (u, fixed + off)
        } else {
            (fixed + off, u)
        }
    };
    let line = |d: &mut Draft, p: Point, q: Point, style: Style| d.path([p, q], style);
    doors.sort_by(f32::total_cmp);
    let mut from = a;
    for door in doors.into_iter().map(Some).chain([None]) {
        let to = door.map_or(b, |door| door - DOOR / 2.0);
        if to > from {
            line(d, at(from, 0.0), at(to, 0.0), INK.width(th).alpha(0.16));
            for off in [-th / 2.0, th / 2.0] {
                line(d, at(from, off), at(to, off), INK.width(1.3));
            }
        }
        let Some(door) = door else { continue };
        let side = if d.rng.chance(0.5) { -1.0 } else { 1.0 };
        let leaf = at(door - DOOR / 2.0, side * DOOR);
        let hinge = at(door - DOOR / 2.0, 0.0);
        let end = at(door + DOOR / 2.0, 0.0);
        for jamb in [door - DOOR / 2.0, door + DOOR / 2.0] {
            line(d, at(jamb, -th / 2.0), at(jamb, th / 2.0), INK);
        }
        line(d, hinge, leaf, ACCENT);
        let a0 = (end.1 - hinge.1).atan2(end.0 - hinge.0);
        let mut swing = (leaf.1 - hinge.1).atan2(leaf.0 - hinge.0) - a0;
        if swing > PI {
            swing -= TAU;
        }
        if swing < -PI {
            swing += TAU;
        }
        d.arc(
            hinge.0,
            hinge.1,
            DOOR,
            a0,
            a0 + swing,
            DIM.dashed(&[3.0, 3.0]),
        );
        from = door + DOOR / 2.0;
    }
}

/// Cuts a room in two, again and again, leaving the rooms in `rooms`.
fn split(d: &mut Draft, r: Area, depth: u32, rooms: &mut Vec<Area>) {
    let upright = r.w > r.h * 1.15;
    let span = if upright { r.w } else { r.h };
    let least = 85.0;
    if depth > 4 || span < least * 2.0 || (depth > 2 && d.rng.chance(0.35)) {
        rooms.push(r);
        return;
    }
    let cut = d.rng.range(least, span - least);
    if upright {
        let x = r.x + cut;
        split(d, Area { w: cut, ..r }, depth + 1, rooms);
        split(
            d,
            Area {
                x,
                w: r.w - cut,
                ..r
            },
            depth + 1,
            rooms,
        );
        let door = r.y + d.rng.range(24.0, r.h - 24.0);
        wall(d, false, x, (r.y, r.y + r.h), vec![door], WALL);
    } else {
        let y = r.y + cut;
        split(d, Area { h: cut, ..r }, depth + 1, rooms);
        split(
            d,
            Area {
                y,
                h: r.h - cut,
                ..r
            },
            depth + 1,
            rooms,
        );
        let door = r.x + d.rng.range(24.0, r.w - 24.0);
        wall(d, true, y, (r.x, r.x + r.w), vec![door], WALL);
    }
}

/// Fills a room with what its use calls for, and says what that is.
fn furnish(d: &mut Draft, r: Area) -> &'static str {
    let Area { x, y, w, h } = r;
    match d.rng.index(7) {
        0 => {
            let mut ry = y + 18.0;
            while ry < y + h - 30.0 {
                let mut rx = x + 16.0;
                while rx < x + w - 30.0 {
                    d.rect(rx, ry, 13.0, 18.0, DIM);
                    d.line(rx, ry + 4.0, rx + 13.0, ry + 4.0, DIM);
                    rx += 17.0;
                }
                ry += 30.0;
            }
            "SERVER VAULT"
        }
        1 => {
            let mut ry = y + 20.0;
            while ry < y + h - 36.0 {
                d.rect(x + 18.0, ry, w - 36.0, 13.0, DIM);
                let mut rx = x + 30.0;
                while rx < x + w - 26.0 {
                    d.circle(rx, ry + 22.0, 5.0, DIM);
                    rx += 24.0;
                }
                ry += 42.0;
            }
            "LAB"
        }
        2 => {
            let mut rx = x + 14.0;
            while rx < x + w - 32.0 {
                d.rect(rx, y + 14.0, 22.0, 44.0, DIM);
                d.rect(rx + 3.0, y + 17.0, 16.0, 9.0, DIM);
                rx += 34.0;
            }
            "CREW BERTHS"
        }
        3 => {
            let tank = w.min(h) * 0.17;
            let mut ry = y + tank + 14.0;
            while ry < y + h - tank {
                let mut rx = x + tank + 14.0;
                while rx < x + w - tank - 8.0 {
                    d.circle(rx, ry, tank, DIM);
                    d.circle(rx, ry, tank * 0.3, DIM);
                    d.line(rx - tank, ry, rx + tank, ry, DIM);
                    rx += tank * 2.4;
                }
                ry += tank * 2.4;
            }
            "TANK FARM"
        }
        4 => {
            let (cx, cy, core) = (x + w / 2.0, y + h / 2.0, w.min(h) * 0.32);
            d.circle(cx, cy, core, INK);
            d.circle(cx, cy, core * 0.75, INK);
            d.circle(cx, cy, core * 0.4, ACCENT);
            for i in 0..8 {
                let (q, c) = (i as f32 * FRAC_PI_4).sin_cos();
                d.line(
                    cx + c * core * 0.4,
                    cy + q * core * 0.4,
                    cx + c * core * 1.2,
                    cy + q * core * 1.2,
                    DIM,
                );
            }
            "REACTOR BAY"
        }
        5 => {
            for _ in 0..7 {
                let side = d.rng.range(14.0, 26.0);
                let cx = d.rng.range(x + 12.0, x + w - side - 12.0);
                let cy = d.rng.range(y + 12.0, y + h - side - 12.0);
                d.rect(cx, cy, side, side, DIM);
                d.line(cx, cy, cx + side, cy + side, DIM);
            }
            "STORES"
        }
        _ => {
            let flight = w * 0.4;
            let mut ry = y + 16.0;
            while ry < y + h - 20.0 {
                d.line(x + 14.0, ry, x + 14.0 + flight, ry, DIM);
                ry += 8.0;
            }
            let shaft = x + w - flight - 10.0;
            d.rect(shaft, y + 16.0, flight, flight, DIM);
            d.line(shaft, y + 16.0, shaft + flight, y + 16.0 + flight, DIM);
            "STAIR / LIFT"
        }
    }
}

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (x0, y0) = (a.x + a.w * 0.08, a.y + a.h * 0.13);
    let (x1, y1) = (a.x + a.w * 0.92, a.y + a.h * 0.83);
    let spine = y0 + (y1 - y0) * d.rng.range(0.4, 0.58);
    let wide = ((y1 - y0) * 0.11).max(36.0);
    let metres = |v: f32| format!("{:.1}", v * METRES);

    let outer = WALL * 1.6;
    wall(d, true, y0, (x0, x1), vec![], outer);
    wall(d, true, y1, (x0, x1), vec![], outer);
    let hatch = vec![spine + wide / 2.0];
    wall(d, false, x0, (y0, y1), hatch.clone(), outer);
    wall(d, false, x1, (y0, y1), hatch, outer);
    // Windows.
    for y in [y0, y1] {
        let mut x = x0 + 40.0;
        while x < x1 - 70.0 {
            d.rect(x, y - WALL * 0.8, 34.0, WALL * 1.6, ACCENT);
            d.line(x, y, x + 34.0, y, ACCENT);
            x += d.rng.range(75.0, 130.0);
        }
    }

    // Bays on each side of the spine, each with its own door onto it.
    let mut rooms = Vec::new();
    for (top, bottom, edge) in [(y0, spine, spine), (spine + wide, y1, spine + wide)] {
        let mut bays = Vec::new();
        let mut x = x0;
        while x < x1 {
            let mut w = d.rng.range(150.0, 330.0);
            if x1 - x - w < 150.0 {
                w = x1 - x;
            }
            bays.push(Area {
                x,
                y: top,
                w,
                h: bottom - top,
            });
            x += w;
        }
        let doors = bays
            .iter()
            .map(|b| b.x + d.rng.range(20.0, b.w - 20.0))
            .collect();
        wall(d, true, edge, (x0, x1), doors, WALL);
        for (i, bay) in bays.iter().enumerate() {
            if i > 0 {
                wall(d, false, bay.x, (top, bottom), vec![], WALL);
            }
            split(d, *bay, 1, &mut rooms);
        }
    }
    let middle = spine + wide / 2.0;
    d.line(
        x0 + 10.0,
        middle,
        x1 - 10.0,
        middle,
        DIM.dashed(&[16.0, 5.0, 3.0, 5.0]),
    );
    d.centered(
        "MAIN SPINE — PRESSURISED",
        (x0 + x1) / 2.0,
        middle - 6.0,
        10.0,
        DIM,
    );

    for (i, room) in rooms.iter().enumerate() {
        let use_ = furnish(d, *room);
        let (cx, cy) = (room.x + room.w / 2.0, room.y + room.h / 2.0);
        d.clear(cx - 44.0, cy - 11.0, 88.0, 26.0);
        d.centered(use_, cx, cy, 9.5, INK);
        let size = room.w * METRES * room.h * METRES;
        d.centered(
            format!("{} · {size:.1} m²", 101 + i),
            cx,
            cy + 11.0,
            8.0,
            ACCENT,
        );
    }

    // Grid axes and the chains of dimensions.
    let axis = DIM.dashed(&[8.0, 3.0, 2.0, 3.0]);
    let nx = d.rng.int(5, 7);
    let step = (x1 - x0) / (nx - 1) as f32;
    for i in 0..nx {
        let x = x0 + step * i as f32;
        d.line(x, y0 - 44.0, x, y0 - WALL, axis);
        d.circle(x, y0 - 54.0, 10.0, DIM);
        let letter = char::from(b'A' + i as u8);
        d.centered(letter.to_string(), x, y0 - 50.0, 10.0, INK);
        if i > 0 {
            d.dimension(x - step, y0 - 24.0, x, y0 - 24.0, metres(step) + " m");
        }
    }
    let step = (y1 - y0) / 3.0;
    for j in 0..4 {
        let y = y0 + step * j as f32;
        d.line(x0 - 44.0, y, x0 - WALL, y, axis);
        d.circle(x0 - 54.0, y, 10.0, DIM);
        d.centered((j + 1).to_string(), x0 - 54.0, y + 4.0, 10.0, INK);
        if j > 0 {
            d.dimension(x0 - 24.0, y - step, x0 - 24.0, y, metres(step) + " m");
        }
    }
    d.dimension(
        x0,
        y1 + 26.0,
        x1,
        y1 + 26.0,
        metres(x1 - x0) + " m  OVERALL",
    );

    // North arrow and scale bar.
    let (ax, ay) = (x0 + 20.0, y1 + 70.0);
    d.circle(ax, ay, 16.0, INK);
    d.path(
        [
            (ax, ay - 22.0),
            (ax + 7.0, ay + 8.0),
            (ax, ay + 2.0),
            (ax - 7.0, ay + 8.0),
            (ax, ay - 22.0),
        ],
        ACCENT,
    );
    d.text("N", ax + 22.0, ay - 10.0, 10.0, ACCENT);
    for i in 0..5 {
        let x = ax + 60.0 + i as f32 * 36.0;
        d.rect(x, ay, 36.0, 6.0, INK);
        if i % 2 == 0 {
            d.hatch(x, ay, 36.0, 6.0, 3.0, INK);
        }
        d.text(format!("{i} m"), x, ay - 5.0, 8.0, DIM);
    }

    let place = d.rng.pick(&["OUTPOST", "STATION", "ARCOLOGY", "HABITAT"]);
    let name = d.rng.pick(&["EREBUS", "TALOS", "NIMBUS", "CALDERA"]);
    let level = d.rng.int(-4, 12);
    Title {
        name: format!("{place} {name} — LEVEL {level}"),
        kind: "FLOOR PLAN",
    }
}
