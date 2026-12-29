//! A shuttle from above, from the side and from the front.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Title};
use std::f32::consts::PI;

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (long, left) = (a.w * 0.5, a.x + a.w * 0.05);
    let nose = d.rng.range(0.16, 0.26);
    let span = a.h * d.rng.range(0.19, 0.23);
    let body = a.h * 0.055;
    let sweep = d.rng.range(0.38, 0.52);
    let tip = d.rng.range(0.72, 0.8);
    let fin = a.h * d.rng.range(0.09, 0.13);
    let x = |u: f32| left + long * u;
    let heavy = INK.width(2.0);
    let axis = DIM.dashed(&[14.0, 4.0, 3.0, 4.0]);

    // From above: one half, and its mirror.
    let ty = a.y + a.h * 0.27;
    d.line(x(-0.05), ty, x(1.06), ty, axis);
    for side in [-1.0, 1.0] {
        let p = |u: f32, v: f32| -> Point { (x(u), ty + side * v) };
        d.path(
            [
                p(1.0, 0.0),
                p(1.0 - nose * 0.35, body * 0.55),
                p(1.0 - nose, body),
                p(0.06, body),
                p(0.02, body * 0.7),
                p(0.02, 0.0),
            ],
            heavy,
        );
        d.path(
            [
                p(0.7, body),
                p(sweep, span * 0.55),
                p(0.22, span),
                p(0.08, span),
                p(tip * 0.17, body),
            ],
            heavy,
        );
        d.path([p(0.3, body), p(0.17, span * 0.86)], DIM);
        d.path(
            [
                p(0.1, span * 0.82),
                p(0.24, span * 0.82),
                p(0.2, body * 1.2),
            ],
            DIM,
        );
        d.rect(
            x(-0.02),
            ty + side * body * 0.55 - body * 0.22,
            long * 0.07,
            body * 0.44,
            INK,
        );
        d.path(
            [
                p(1.0 - nose * 0.55, body * 0.15),
                p(1.0 - nose * 0.95, body * 0.62),
                p(1.0 - nose * 1.15, body * 0.55),
                p(1.0 - nose * 0.9, body * 0.12),
                p(1.0 - nose * 0.55, body * 0.15),
            ],
            ACCENT,
        );
    }
    let mut u = 0.14;
    while u < 1.0 - nose {
        d.line(x(u), ty - body, x(u), ty + body, DIM);
        u += 0.09;
    }
    d.rect(
        x(0.3),
        ty - body * 0.6,
        long * 0.3,
        body * 1.2,
        DIM.dashed(&[5.0, 4.0]),
    );
    d.clear(x(0.45) - 36.0, ty - 6.0, 72.0, 12.0);
    d.centered("PAYLOAD BAY", x(0.45), ty + 3.0, 8.5, DIM);
    d.centered("PLAN VIEW", x(0.45), ty + span + 28.0, 11.0, INK);
    let length = d.rng.range(18.0, 44.0);
    d.dimension(
        x(0.02),
        ty - span - 14.0,
        x(1.0),
        ty - span - 14.0,
        format!("{length:.2} m"),
    );
    let width = d.rng.range(11.0, 24.0);
    d.dimension(
        x(-0.08),
        ty - span,
        x(-0.08),
        ty + span,
        format!("{width:.2} m"),
    );

    // From the side.
    let sy = a.y + a.h * 0.73;
    d.path(
        [
            (x(0.02), sy - body),
            (x(0.62), sy - body),
            (x(1.0 - nose), sy - body * 1.25),
            (x(1.0 - nose * 0.4), sy - body * 0.5),
            (x(1.0), sy + body * 0.1),
            (x(1.0 - nose * 0.4), sy + body * 0.65),
            (x(0.7), sy + body * 0.8),
            (x(0.04), sy + body * 0.8),
            (x(0.02), sy - body),
        ],
        heavy,
    );
    d.path(
        [
            (x(0.24), sy - body),
            (x(0.08), sy - body - fin),
            (x(0.0), sy - body - fin),
            (x(0.04), sy - body),
        ],
        heavy,
    );
    d.line(x(0.19), sy - body, x(0.045), sy - body - fin * 0.8, DIM);
    d.path(
        [
            (x(0.62), sy + body * 0.45),
            (x(0.1), sy + body * 0.55),
            (x(0.08), sy + body * 0.8),
        ],
        DIM,
    );
    for i in 0..d.rng.int(4, 7) {
        d.circle(x(0.34 + i as f32 * 0.055), sy - body * 0.3, body * 0.2, DIM);
    }
    for dy in [-0.45, 0.3] {
        d.path(
            [
                (x(0.02), sy + body * (dy - 0.2)),
                (x(-0.045), sy + body * (dy - 0.35)),
                (x(-0.045), sy + body * (dy + 0.35)),
                (x(0.02), sy + body * (dy + 0.2)),
            ],
            INK,
        );
    }
    for u in [0.2, 1.0 - nose] {
        d.line(x(u), sy + body * 0.8, x(u), sy + body * 1.7, INK.width(1.6));
        d.circle(x(u), sy + body * 1.7 + 6.0, 6.0, INK);
    }
    let ground = sy + body * 1.7 + 12.0;
    d.line(x(-0.05), ground, x(1.05), ground, DIM);
    d.centered("SIDE ELEVATION", x(0.45), ground + 18.0, 11.0, INK);
    let sub = format!("CREW {}", d.rng.int(2, 7));
    d.callout(
        (x(1.0 - nose * 0.75), sy - body * 0.8),
        (x(1.0 - nose * 0.2), sy - body * 2.6),
        "FLIGHT DECK",
        sub,
    );
    let sub = format!("P/N {}", d.rng.code());
    d.callout(
        (x(0.12), sy - body - fin * 0.6),
        (x(0.26), sy - body - fin * 1.05),
        "DORSAL STABILISER",
        sub,
    );

    // From the front.
    let (fx, fy) = (a.x + a.w * 0.8, ty);
    let reach = span * (a.w * 0.17 / span).min(1.0);
    d.circle(fx, fy, body, heavy);
    d.arc(fx, fy, body * 0.7, PI * 1.15, PI * 1.85, ACCENT);
    for side in [-1.0, 1.0] {
        d.path(
            [
                (fx + side * body, fy + body * 0.1),
                (fx + side * reach, fy + body * 0.6),
                (fx + side * reach, fy + body * 0.8),
                (fx + side * body * 0.8, fy + body * 0.62),
            ],
            INK.width(1.6),
        );
        d.circle(fx + side * body * 0.55, fy + body * 0.15, body * 0.24, DIM);
        d.line(
            fx + side * body * 0.6,
            fy + body * 0.8,
            fx + side * body * 1.3,
            fy + body * 1.8,
            INK,
        );
    }
    d.path(
        [
            (fx - 3.0, fy - body),
            (fx, fy - body - fin),
            (fx + 3.0, fy - body),
        ],
        INK.width(1.6),
    );
    d.centered("FRONT ELEVATION", fx, fy + body * 1.8 + 22.0, 11.0, INK);

    let rows = [
        ["DRY MASS", &format!("{:.1} t", d.rng.range(12.0, 80.0))],
        ["PAYLOAD", &format!("{:.1} t", d.rng.range(2.0, 30.0))],
        ["Δv BUDGET", &format!("{:.2} km/s", d.rng.range(3.0, 12.0))],
        ["MAIN THRUST", &format!("{} kN", d.rng.int(200, 2200))],
        ["ENTRY HEAT", &format!("{} K", d.rng.int(1400, 2100))],
        ["ENDURANCE", &format!("{} d", d.rng.int(5, 40))],
    ]
    .map(|row| row.map(str::to_string));
    d.table(
        a.x + a.w * 0.66,
        a.y + a.h * 0.52,
        a.w * 0.31,
        ["PARAMETER", "VALUE"],
        &rows,
    );
    d.graph(
        Area {
            x: a.x + a.w * 0.66,
            y: a.y + a.h * 0.79,
            w: a.w * 0.31,
            h: a.h * 0.14,
        },
        "ENTRY PROFILE  ALT / HEAT",
        &[
            &|u| 0.95 - 0.9 * u.powf(1.6) + 0.04 * (u * 25.0).sin() * (1.0 - u),
            &|u| (-(u - 0.55).powi(2) * 22.0).exp() * 0.85,
        ],
    );

    let class = d.rng.pick(&[
        "ORBITAL SHUTTLE",
        "DROP SHUTTLE",
        "SURVEY LANDER",
        "CARGO LIGHTER",
    ]);
    let name = d.rng.pick(&["PETREL", "SKIFF-4", "MAGPIE", "TERN"]);
    Title {
        name: format!("{class} “{name}”"),
        kind: "THREE-VIEW",
    }
}
