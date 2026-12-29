//! A star system's chart, with a course from one world to another.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Title};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};

struct World {
    orbit: f32,
    angle: f32,
    name: &'static str,
}

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (cx, cy) = (a.x + a.w * 0.38, a.y + a.h * 0.5);
    let r = (a.w * 0.36).min(a.h * 0.72);
    let squash = d.rng.range(0.52, 0.66);
    let tilt = d.rng.range(-0.12, 0.12);
    let at = |radius: f32, angle: f32| -> Point {
        let (u, v) = (angle.cos() * radius, angle.sin() * radius * squash);
        (
            cx + u * tilt.cos() - v * tilt.sin(),
            cy + u * tilt.sin() + v * tilt.cos(),
        )
    };

    // Stars.
    for _ in 0..110 {
        let (x, y) = (d.rng.range(a.x, a.x + a.w), d.rng.range(a.y, a.y + a.h));
        if d.rng.chance(0.1) {
            d.line(x - 3.0, y, x + 3.0, y, DIM);
            d.line(x, y - 3.0, x, y + 3.0, DIM);
        } else {
            let size = d.rng.range(0.4, 1.4);
            d.dot(x, y, size, DIM);
        }
    }
    for i in 0..36 {
        let angle = i as f32 * PI / 18.0;
        d.path([at(r * 1.02, angle), at(r * 1.06, angle)], DIM);
        if i % 3 == 0 {
            let (x, y) = at(r * 1.11, angle);
            d.centered(format!("{}°", i * 10), x, y + 3.0, 8.0, DIM);
        }
    }
    d.ellipse((cx, cy), (r, r * squash), 0.0, TAU, tilt, DIM);
    for i in 0..4 {
        let angle = i as f32 * FRAC_PI_2;
        d.path(
            [at(r * 0.1, angle), at(r, angle)],
            DIM.alpha(0.5).dashed(&[3.0, 6.0]),
        );
    }
    // The star.
    d.circle(cx, cy, 14.0, ACCENT.width(2.0));
    d.circle(cx, cy, 7.7, ACCENT.width(2.0));
    for i in 0..12 {
        let (q, c) = (i as f32 * FRAC_PI_6).sin_cos();
        d.line(
            cx + c * 18.0,
            cy + q * 18.0,
            cx + c * 26.0,
            cy + q * 26.0,
            ACCENT,
        );
    }

    let count = d.rng.int(4, 6);
    let mut names = vec![
        "VESTA", "ORIN", "KALE", "NYX", "TETHYS", "BRIGID", "SABLE", "UMBER",
    ];
    let mut worlds = Vec::new();
    for i in 0..count {
        let orbit = r * (0.2 + 0.74 * i as f32 / (count - 1) as f32);
        let angle = d.rng.range(0.0, TAU);
        let (x, y) = at(orbit, angle);
        let size = d.rng.range(4.0, 11.0);
        d.ellipse(
            (cx, cy),
            (orbit, orbit * squash),
            0.0,
            TAU,
            tilt,
            INK.alpha(0.75),
        );
        d.circle(x, y, size, INK.width(2.0));
        d.dot(x, y, size * 0.4, INK);
        if d.rng.chance(0.5) {
            d.circle(x, y, size * 2.2, DIM);
            d.dot(x + size * 2.2, y, 2.0, INK);
        }
        let name = names.swap_remove(d.rng.index(names.len()));
        d.text(name, x + size + 5.0, y - size, 10.0, ACCENT);
        let distance = format!("{:.2} AU", orbit / r * 9.4);
        d.text(distance, x + size + 5.0, y - size + 11.0, 8.0, DIM);
        worlds.push(World { orbit, angle, name });
    }

    // The course between two of them.
    let (from, to) = (&worlds[1], &worlds[worlds.len() - 1]);
    let sweep = d.rng.range(2.2, 3.6);
    let course: Vec<Point> = (0..80)
        .map(|i| {
            let t = i as f32 / 79.0;
            let radius = from.orbit + (to.orbit - from.orbit) * (1.0 - (t * PI).cos()) / 2.0;
            at(radius, from.angle + sweep * t)
        })
        .collect();
    d.path(course.clone(), ACCENT.width(2.0).dashed(&[9.0, 5.0]));
    for (i, stage) in [
        (0, "DEPART"),
        (26, "BURN 1"),
        (53, "BURN 2"),
        (79, "ARRIVE"),
    ] {
        let (x, y) = course[i];
        d.path(
            [
                (x, y - 6.0),
                (x + 6.0, y),
                (x, y + 6.0),
                (x - 6.0, y),
                (x, y - 6.0),
            ],
            ACCENT,
        );
        d.centered(stage, x, y + 18.0, 8.5, ACCENT);
    }
    let title = format!("TRANSFER {} ► {}", from.name, to.name);

    let (px, pw) = (a.x + a.w * 0.79, a.w * 0.2);
    let periods: Vec<[String; 2]> = worlds
        .iter()
        .map(|w| {
            let days = 90.0 + (w.orbit / r).powf(1.5) * 4000.0;
            [w.name.to_string(), format!("{days:.0} d")]
        })
        .collect();
    d.table(px, a.y + a.h * 0.06, pw, ["BODY", "PERIOD"], &periods);
    let burns = ["DEPART", "BURN 1", "BURN 2", "CAPTURE"]
        .map(|m| [m.to_string(), format!("{:.3}", d.rng.range(0.2, 4.8))]);
    d.table(px, a.y + a.h * 0.34, pw, ["MANEUVER", "Δv km/s"], &burns);
    let graph = |y: f32| Area {
        x: px,
        y: a.y + a.h * y,
        w: pw,
        h: a.h * 0.12,
    };
    d.graph(
        graph(0.62),
        "VELOCITY",
        &[&|u| 0.3 + 0.55 * (-u * 5.0).exp() + 0.45 * (-(1.0 - u) * 7.0).exp()],
    );
    d.graph(
        graph(0.81),
        "RANGE TO TARGET",
        &[&|u| 0.92 - 0.86 * (1.0 - (u * PI).cos()) / 2.0],
    );

    Title {
        name: title,
        kind: "NAVIGATION CHART",
    }
}
