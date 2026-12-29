//! A ship's general arrangement: side view, sections and parts list.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Title};
use std::f32::consts::{PI, TAU};

const PARTS: [&str; 9] = [
    "FUSION CONTAINMENT",
    "COOLANT MANIFOLD",
    "CRYO STORAGE",
    "GYRO ASSEMBLY",
    "PLASMA CONDUIT",
    "SENSOR SPINE",
    "HAB RING MOUNT",
    "FLUX CAPTURE VANE",
    "REACTION CONTROL",
];

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (x0, x1) = (a.x + a.w * 0.13, a.x + a.w * 0.84);
    let (cy, long, tall) = (a.y + a.h * 0.31, x1 - x0, a.h * 0.19);
    let n = d.rng.int(9, 13) as usize;
    // Where each section starts, and half its height.
    let st: Vec<Point> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let envelope = (PI * (0.12 + t * 0.82)).sin();
            let h = tall * (envelope * d.rng.range(0.55, 1.05)).max(0.18);
            (x0 + long * t, h)
        })
        .collect();

    d.line(
        x0 - 60.0,
        cy,
        x1 + 60.0,
        cy,
        DIM.dashed(&[14.0, 4.0, 3.0, 4.0]),
    );
    // The same numbers for both halves, so that they mirror each other.
    let start = d.rng.clone();
    for side in [-1.0, 1.0] {
        d.rng = start.clone();
        let mut hull = vec![(st[0].0, cy + side * st[0].1)];
        for pair in st.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let step = from.0 + (to.0 - from.0) * d.rng.range(0.55, 0.8);
            hull.push((step, cy + side * from.1));
            hull.push((to.0, cy + side * to.1));
        }
        d.path(hull, INK.width(2.0));
    }
    d.line(x0, cy - st[0].1, x0, cy + st[0].1, INK.width(2.0));
    d.line(x1, cy - st[n].1, x1, cy + st[n].1, INK.width(2.0));

    // Bulkheads, decks and what is between them.
    for i in 1..n {
        let (x, half) = st[i];
        let w = st[i + 1].0 - x;
        let h = half.min(st[i + 1].1) * 0.86;
        d.line(x, cy - half, x, cy + half, INK.alpha(0.8));
        match d.rng.int(0, 3) {
            0 => {
                let mut y = -h + h * 0.25;
                while y < h {
                    d.line(x + 4.0, cy + y, x + w - 4.0, cy + y, DIM);
                    y += h * 0.33;
                }
            }
            1 => {
                for side in [-1.0, 1.0] {
                    let (mid, y, r) = (x + w / 2.0, cy + side * h * 0.5, (w * 0.3).min(h * 0.3));
                    d.circle(mid, y, r, INK);
                    d.circle(mid, y, r * 0.6, DIM);
                    d.line(mid - r * 1.3, y, mid + r * 1.3, y, DIM);
                }
            }
            2 => {
                d.rect(x + w * 0.15, cy - h * 0.75, w * 0.7, h * 0.5, INK);
                d.hatch(
                    x + w * 0.15,
                    cy - h * 0.75,
                    w * 0.7,
                    h * 0.5,
                    7.0,
                    INK.alpha(0.45),
                );
                for j in 0..4 {
                    let bx = x + w * (0.15 + j as f32 * 0.19);
                    d.rect(bx, cy + h * 0.2, w * 0.13, h * 0.55, DIM);
                }
            }
            _ => {
                let zigzag: Vec<Point> = (0..=10)
                    .map(|j| {
                        let side = if j % 2 == 1 { -1.0 } else { 1.0 };
                        (x + w * (0.1 + 0.08 * j as f32), cy + side * h * 0.55)
                    })
                    .collect();
                d.path(zigzag, DIM);
            }
        }
        d.centered(format!("{i:02}"), x + w / 2.0, cy - 4.0, 8.0, DIM);
    }

    // Drive nozzles.
    let nozzles = d.rng.int(2, 4);
    let each = st[0].1 * 2.0 / nozzles as f32;
    for i in 0..nozzles {
        let y = cy - st[0].1 + each * (i as f32 + 0.5);
        let len = d.rng.range(30.0, 55.0);
        d.path(
            [
                (x0, y - each * 0.18),
                (x0 - len, y - each * 0.42),
                (x0 - len, y + each * 0.42),
                (x0, y + each * 0.18),
            ],
            INK,
        );
        for j in 1..4 {
            let q = j as f32 / 4.0;
            let half = each * (0.18 + 0.24 * q);
            d.line(x0 - len * q, y - half, x0 - len * q, y + half, DIM);
        }
    }
    // Forward array.
    let tip = x1 + d.rng.range(30.0, 70.0);
    d.path(
        [
            (x1, cy - st[n].1 * 0.6),
            (tip, cy),
            (x1, cy + st[n].1 * 0.6),
        ],
        INK,
    );
    d.line(tip, cy, tip + 40.0, cy, INK.width(2.0));

    let dy = cy + tall + 50.0;
    d.dimension(x0, dy, x1, dy, format!("{:.2} m  LOA", long * 0.42));
    let mut i = 0;
    while i < n {
        let j = n.min(i + 2);
        d.dimension(
            st[i].0,
            dy - 14.0,
            st[j].0,
            dy - 14.0,
            format!("{:.1}", (st[j].0 - st[i].0) * 0.42),
        );
        i += d.rng.int(2, 3) as usize;
    }

    // Three names above and three below, one from each third of the hull, so that none collide.
    let third = (n as i32 - 1) / 3;
    for (side, rows) in [
        (-1.0, [a.y + 28.0, a.y + 56.0, a.y + 28.0]),
        (1.0, [cy + tall - 10.0, cy + tall + 12.0, cy + tall - 10.0]),
    ] {
        for (slot, ty) in rows.into_iter().enumerate() {
            let low = 1 + third * slot as i32;
            let high = if slot == 2 {
                n as i32 - 1
            } else {
                low + third - 1
            };
            let i = d.rng.int(low, high) as usize;
            let px = (st[i].0 + st[i + 1].0) / 2.0;
            let tx = px + if slot == 0 { -60.0 } else { 50.0 };
            let name = d.rng.pick(&PARTS);
            let sub = format!("P/N {} · TOL ±0.0{}", d.rng.code(), d.rng.int(1, 9));
            d.callout((px, cy + side * st[i].1 * 0.5), (tx, ty), name, sub);
        }
    }

    // Lower views: a radial section, a detail and the parts list.
    let ly = a.y + a.h * 0.79;
    let r = (a.h * 0.16).min(a.w * 0.11);
    let cx = a.x + a.w * 0.17;
    let spokes = d.rng.int(6, 16);
    for f in [1.0, 0.93, 0.7, 0.42, 0.18] {
        d.circle(cx, ly, r * f, INK.width(if f == 1.0 { 2.0 } else { 1.0 }));
    }
    for i in 0..spokes {
        let (q, c) = (i as f32 / spokes as f32 * TAU).sin_cos();
        d.line(
            cx + c * r * 0.42,
            ly + q * r * 0.42,
            cx + c * r * 0.7,
            ly + q * r * 0.7,
            INK,
        );
        d.circle(cx + c * r * 0.81, ly + q * r * 0.81, r * 0.07, DIM);
    }
    for i in 0..72 {
        let (q, c) = (i as f32 / 72.0 * TAU).sin_cos();
        let e = if i % 6 == 0 { 1.09 } else { 1.04 };
        d.line(cx + c * r, ly + q * r, cx + c * r * e, ly + q * r * e, DIM);
    }
    let axis = DIM.dashed(&[10.0, 3.0, 2.0, 3.0]);
    d.line(cx - r * 1.2, ly, cx + r * 1.2, ly, axis);
    d.line(cx, ly - r * 1.2, cx, ly + r * 1.2, axis);
    d.centered("SECTION A–A", cx, ly + r * 1.34, 11.0, INK);

    let dx = a.x + a.w * 0.43;
    d.circle(dx, ly, r, ACCENT.dashed(&[5.0, 4.0]));
    let corners: Vec<Point> = (0..=6)
        .map(|i| {
            let (q, c) = (i as f32 * PI / 3.0).sin_cos();
            (dx + c * r * 0.62, ly + q * r * 0.62)
        })
        .collect();
    d.path(corners.clone(), INK.width(2.0));
    for &(px, py) in &corners[..6] {
        d.line(dx, ly, px, py, DIM);
        d.circle(px, py, r * 0.1, INK);
    }
    d.circle(dx, ly, r * 0.26, INK);
    d.circle(dx, ly, r * 0.12, ACCENT.width(2.0));
    for f in [0.34, 0.5] {
        for i in 0..3 {
            let from = i as f32 * 2.09;
            d.arc(dx, ly, r * f, from, from + 1.4, DIM);
        }
    }
    let times = d.rng.int(4, 12);
    d.centered(
        format!("DETAIL B  ({times}:1)"),
        dx,
        ly + r * 1.34,
        11.0,
        INK,
    );

    let (tx, ty, tw) = (a.x + a.w * 0.59, ly - r, a.w * 0.38);
    let rows = 7;
    let rh = 17.0f32.min(r * 1.5 / rows as f32);
    d.rect(tx, ty, tw, rh * rows as f32, INK);
    let columns = [0.0, 0.14, 0.52, 0.74];
    for c in &columns[1..] {
        d.line(tx + tw * c, ty, tx + tw * c, ty + rh * rows as f32, DIM);
    }
    for row in 0..rows {
        let top = ty + rh * row as f32;
        let cells = if row == 0 {
            ["ITEM", "ASSEMBLY", "PART", "RATING"].map(str::to_string)
        } else {
            d.line(tx, top, tx + tw, top, DIM);
            let unit = d.rng.pick(&["MW", "kN", "t", "kPa", "K"]);
            [
                format!("{row:02}"),
                d.rng.pick(&PARTS).to_string(),
                d.rng.code(),
                format!("{:.2} {unit}", d.rng.range(0.1, 99.0)),
            ]
        };
        for (text, c) in cells.into_iter().zip(columns) {
            let style = if row == 0 { ACCENT } else { INK };
            d.text(text, tx + tw * c + 4.0, top + rh * 0.7, 8.5, style);
        }
    }

    let class = d.rng.pick(&[
        "LONG-RANGE TENDER",
        "DEEP SURVEY HULL",
        "TUG / SALVAGE FRAME",
        "COURIER SPINE",
    ]);
    let name = d
        .rng
        .pick(&["HALCYON", "VANTA", "ORRERY", "KESTREL-9", "MERIDIAN"]);
    Title {
        name: format!("{class} “{name}”"),
        kind: "GENERAL ARRANGEMENT",
    }
}
