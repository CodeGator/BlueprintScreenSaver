//! A quantum processor: its gates, how its qubits are coupled and how well they hold.

use super::{ACCENT, Align, Area, DIM, Draft, INK, Point, Title};
use std::f32::consts::{PI, TAU};

/// A gate's box, centered on its wire.
fn gate(d: &mut Draft, x: f32, y: f32, name: &str) {
    const HALF: f32 = 12.0;
    d.clear(x - HALF, y - HALF, HALF * 2.0, HALF * 2.0);
    d.rect(x - HALF, y - HALF, HALF * 2.0, HALF * 2.0, INK.width(1.6));
    d.centered(name, x, y + 4.0, 10.0, INK);
}

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let q = d.rng.int(6, 8) as usize;
    let (top, gap) = (a.y + a.h * 0.06, a.h * 0.56 / (q - 1) as f32);
    let (x0, x1, step) = (a.x + a.w * 0.09, a.x + a.w * 0.97, 46.0);
    let y = |i: usize| top + gap * i as f32;
    for i in 0..q {
        d.label(
            format!("q[{i}] |0>"),
            (x0 - 10.0, y(i) + 4.0),
            11.0,
            Align::Right,
            ACCENT,
        );
        d.line(x0, y(i), x1, y(i), DIM);
    }
    let n = ((x1 - x0 - 90.0) / step) as usize;
    for c in 0..n {
        let x = x0 + 30.0 + step * c as f32;
        let mut busy = vec![false; q];
        for _ in 0..q {
            let i = d.rng.index(q);
            if busy[i] {
                continue;
            }
            if d.rng.chance(0.3) {
                let j = d.rng.index(q);
                let (low, high) = (i.min(j), i.max(j));
                if i == j || high - low > 3 || busy[low..=high].iter().any(|&b| b) {
                    continue;
                }
                busy[low..=high].fill(true);
                d.dot(x, y(i), 4.0, ACCENT);
                d.line(x, y(i), x, y(j), ACCENT);
                if d.rng.chance(0.7) {
                    d.circle(x, y(j), 9.0, ACCENT);
                    d.line(x - 9.0, y(j), x + 9.0, y(j), ACCENT);
                    d.line(x, y(j) - 9.0, x, y(j) + 9.0, ACCENT);
                } else {
                    d.dot(x, y(j), 4.0, ACCENT);
                }
            } else if d.rng.chance(0.7) {
                busy[i] = true;
                let name = d
                    .rng
                    .pick(&["H", "X", "Y", "Z", "S", "T", "Rx", "Rz", "√X"]);
                gate(d, x, y(i), name);
            }
        }
    }
    // Every wire is measured at its end.
    for i in 0..q {
        let x = x1 - 30.0;
        gate(d, x, y(i), "");
        d.arc(x, y(i) + 5.0, 8.0, PI, TAU, INK);
        d.line(x, y(i) + 5.0, x + 7.0, y(i) - 6.0, ACCENT);
    }
    for k in 1..4 {
        let x = x0 + 30.0 + step * (n * k / 4) as f32 - step / 2.0;
        d.line(x, y(0) - 20.0, x, y(q - 1) + 20.0, DIM.dashed(&[2.0, 4.0]));
        d.centered(format!("STAGE {k}"), x, y(q - 1) + 34.0, 8.0, DIM);
    }

    // How the qubits are coupled.
    let (lx, ly) = (a.x + a.w * 0.05, a.y + a.h * 0.74);
    let s = (a.h * 0.07).min(a.w * 0.05);
    let sites: Vec<Point> = (0..4)
        .flat_map(|j| {
            (0..6).map(move |i| {
                (
                    lx + i as f32 * s + (j % 2) as f32 * s * 0.5,
                    ly + j as f32 * s * 0.8,
                )
            })
        })
        .collect();
    for (i, p) in sites.iter().enumerate() {
        for r in &sites[i + 1..] {
            if (p.0 - r.0).hypot(p.1 - r.1) < s * 1.05 {
                d.path([*p, *r], DIM);
            }
        }
    }
    for (i, &(px, py)) in sites.iter().enumerate() {
        let style = if d.rng.chance(0.2) { ACCENT } else { INK };
        d.clear(px - s * 0.2, py - s * 0.2, s * 0.4, s * 0.4);
        d.circle(px, py, s * 0.2, style.width(1.6));
        d.centered(i.to_string(), px, py + 2.5, 7.0, INK);
    }
    d.text("COUPLING LATTICE", lx, ly - s * 0.45, 9.5, INK);

    let f = d.rng.range(5.0, 11.0);
    d.graph(
        Area {
            x: a.x + a.w * 0.43,
            y: a.y + a.h * 0.74,
            w: a.w * 0.27,
            h: a.h * 0.2,
        },
        "RABI OSCILLATION",
        &[
            &|u| 0.5 + 0.45 * (u * f * TAU).cos() * (-u * 1.8).exp(),
            &|u| 0.5 + 0.45 * (-u * 1.8).exp(),
        ],
    );
    let rows = [
        ["T1", &format!("{} µs", d.rng.int(80, 400))],
        ["T2", &format!("{} µs", d.rng.int(40, 300))],
        ["1Q FIDELITY", &format!("99.{}%", d.rng.int(80, 99))],
        ["2Q FIDELITY", &format!("99.{:02}%", d.rng.int(1, 79))],
        ["CRYO STAGE", &format!("{} mK", d.rng.int(8, 19))],
    ]
    .map(|row| row.map(str::to_string));
    d.table(
        a.x + a.w * 0.74,
        a.y + a.h * 0.72,
        a.w * 0.23,
        ["METRIC", "READING"],
        &rows,
    );

    Title {
        name: format!("ENTANGLEMENT CORE {}", d.rng.code()),
        kind: "QUANTUM CIRCUIT",
    }
}
