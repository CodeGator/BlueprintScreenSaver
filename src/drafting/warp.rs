//! A warp nacelle cut open, with its field and what it does to space.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Title};
use std::f32::consts::{FRAC_PI_6, PI, TAU};

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (cx, cy) = (a.x + a.w * 0.44, a.y + a.h * 0.32);
    let (long, r) = (a.w * 0.54, a.h * 0.085);
    let (x0, x1) = (cx - long / 2.0, cx + long / 2.0);
    let coils = d.rng.int(10, 16);
    let step = long * 0.8 / coils as f32;

    // The field around it.
    for k in 1..=4 {
        let k = k as f32;
        d.ellipse(
            (cx, cy),
            (long * (0.52 + k * 0.045), r * (1.2 + k * 0.52)),
            0.0,
            TAU,
            0.0,
            DIM.alpha(0.7 - k * 0.1).dashed(&[7.0, 5.0]),
        );
    }
    // Shell and intake.
    d.path(
        [
            (x0, cy - r * 0.55),
            (x0 + long * 0.08, cy - r),
            (x1 - long * 0.1, cy - r),
            (x1, cy - r * 0.3),
            (x1, cy + r * 0.3),
            (x1 - long * 0.1, cy + r),
            (x0 + long * 0.08, cy + r),
            (x0, cy + r * 0.55),
            (x0, cy - r * 0.55),
        ],
        INK.width(2.0),
    );
    d.line(
        x0 - 40.0,
        cy,
        x1 + 40.0,
        cy,
        DIM.dashed(&[14.0, 4.0, 3.0, 4.0]),
    );
    for i in 0..coils {
        let x = x0 + long * 0.1 + step * (i as f32 + 0.5);
        let coil = r * 0.82 * (1.0 - 0.18 * i as f32 / coils as f32);
        d.ellipse((x, cy), (step * 0.3, coil), 0.0, TAU, 0.0, INK.width(1.6));
        d.ellipse((x, cy), (step * 0.14, coil * 0.72), 0.0, TAU, 0.0, DIM);
        d.rect(x - step * 0.18, cy - r - 9.0, step * 0.36, 9.0, DIM);
        d.centered((i + 1).to_string(), x, cy + r + 12.0, 8.0, DIM);
    }
    d.rect(x0 + long * 0.1, cy - r * 0.17, long * 0.8, r * 0.34, ACCENT);
    let mut x = x0 + long * 0.12;
    while x < x0 + long * 0.88 {
        d.line(x, cy - r * 0.17, x + 9.0, cy + r * 0.17, ACCENT.alpha(0.6));
        x += 18.0;
    }
    // Pylon.
    d.path(
        [
            (cx - long * 0.1, cy + r),
            (cx - long * 0.2, cy + r * 2.3),
            (cx - long * 0.04, cy + r * 2.3),
            (cx + long * 0.08, cy + r),
        ],
        INK.width(1.6),
    );
    for i in 1..4 {
        let i = i as f32;
        d.line(
            cx - long * (0.1 + 0.025 * i),
            cy + r * (1.0 + 0.32 * i),
            cx + long * (0.08 - 0.03 * i),
            cy + r * (1.0 + 0.32 * i),
            DIM,
        );
    }
    let sub = format!(
        "P/N {} · {}.{} TJ",
        d.rng.code(),
        d.rng.int(2, 9),
        d.rng.int(0, 9)
    );
    d.callout(
        (x0 + long * 0.1 + step * 1.5, cy - r * 0.6),
        (x0 + long * 0.02, cy - r * 2.9),
        "BUSSARD INTAKE COIL",
        sub,
    );
    let sub = format!("{coils} STAGE · PHASE {}°", d.rng.int(1, 89));
    d.callout(
        (cx + step * 0.5, cy - r * 0.7),
        (cx + long * 0.16, cy - r * 3.2),
        "FIELD COIL STACK",
        sub,
    );
    let sub = format!("{:.1} MK · SHIELDED", d.rng.range(1.0, 9.0));
    d.callout(
        (x0 + long * 0.75, cy),
        (x1 + 25.0, cy + r * 2.0),
        "PLASMA CONDUIT",
        sub,
    );
    let length = d.rng.range(40.0, 160.0);
    d.dimension(
        x0,
        cy + r * 2.75,
        x1,
        cy + r * 2.75,
        format!("{length:.1} m  NACELLE"),
    );

    // End view.
    let (ex, er) = (a.x + a.w * 0.89, (r * 1.25).min(a.w * 0.09));
    for f in [1.0, 0.88, 0.6, 0.25] {
        d.circle(ex, cy, er * f, INK.width(if f == 1.0 { 2.0 } else { 1.0 }));
    }
    for i in 0..12 {
        let (q, c) = (i as f32 * FRAC_PI_6).sin_cos();
        d.line(
            ex + c * er * 0.25,
            cy + q * er * 0.25,
            ex + c * er * 0.88,
            cy + q * er * 0.88,
            DIM,
        );
    }
    d.centered("END VIEW", ex, cy + er + 18.0, 10.0, INK);

    // Space squeezed ahead and stretched behind.
    let (mx, my) = (a.x + a.w * 0.03, a.y + a.h * 0.66);
    let (mw, mh) = (a.w * 0.44, a.h * 0.3);
    let depth = d.rng.range(0.3, 0.5);
    let warped = |u: f32, v: f32| -> Point {
        let dip = |at: f32| (-((u - at).powi(2) * 60.0 + (v - 0.5).powi(2) * 14.0)).exp();
        (
            mx + mw * u + (v - 0.5) * mw * 0.12,
            my + mh * v + mh * depth * (dip(0.3) - dip(0.7)),
        )
    };
    for j in 0..=10 {
        let row: Vec<Point> = (0..=48)
            .map(|i| warped(i as f32 / 48.0, j as f32 / 10.0))
            .collect();
        d.path(row, if j == 5 { ACCENT } else { DIM });
    }
    for i in 0..=16 {
        let column: Vec<Point> = (0..=20)
            .map(|j| warped(i as f32 / 16.0, j as f32 / 20.0))
            .collect();
        d.path(column, DIM.alpha(0.7));
    }
    d.text(
        "METRIC DEFORMATION  (CONTRACTION ◄ ► EXPANSION)",
        mx,
        my - 20.0,
        9.5,
        INK,
    );

    let ripple = d.rng.range(4.0, 7.0);
    let graph = |y: f32| Area {
        x: a.x + a.w * 0.55,
        y: a.y + a.h * y,
        w: a.w * 0.41,
        h: a.h * 0.13,
    };
    d.graph(
        graph(0.63),
        "FIELD INTENSITY vs STATION",
        &[
            &|u| 0.15 + 0.7 * (PI * u).sin() * (0.75 + 0.25 * (u * coils as f32 * TAU).sin()),
            &|u| 0.1 + 0.5 * (PI * u).sin(),
        ],
    );
    d.graph(
        graph(0.83),
        "POWER DRAW vs WARP FACTOR",
        &[&|u| 0.05 + 0.9 * u.powf(2.4), &|u| {
            0.1 + 0.25 * u + 0.08 * (u * ripple * TAU).sin() * u
        }],
    );

    let drive = d
        .rng
        .pick(&["ALCUBIERRE", "FOLD-SPACE", "SUBSPACE", "SLIPSTREAM"]);
    let mark = d.rng.pick(&["II", "IV", "VII", "IX"]);
    Title {
        name: format!("{drive} DRIVE MK {mark}"),
        kind: "PROPULSION STUDY",
    }
}
