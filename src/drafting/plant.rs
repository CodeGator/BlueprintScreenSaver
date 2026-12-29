//! A process flow diagram: a reactor's loop, or how the air and water are reclaimed.

use super::{ACCENT, Area, DIM, Draft, INK, Point, Style, Title};
use std::f32::consts::{FRAC_PI_4, PI, TAU};

const COLS: usize = 4;
const ROWS: usize = 3;

struct Plant {
    name: &'static str,
    fluids: [&'static str; 5],
    units: [&'static str; COLS * ROWS],
}

const PLANTS: [Plant; 2] = [
    Plant {
        name: "PRIMARY FUSION LOOP",
        fluids: ["D-T FEED", "PLASMA", "He COOLANT", "STEAM", "RETURN"],
        units: [
            "INJECTOR",
            "TOKAMAK CORE",
            "HEAT EXCHANGER",
            "TURBINE",
            "CONDENSER",
            "CRYOSTAT",
            "He PUMP",
            "DIVERTOR",
            "BUFFER TANK",
            "GENERATOR",
            "RADIATOR",
            "TRITIUM BRED",
        ],
    },
    Plant {
        name: "LIFE SUPPORT RECLAIM",
        fluids: ["CABIN AIR", "CO2", "O2", "GREY WATER", "POTABLE"],
        units: [
            "INTAKE FAN",
            "CO2 SCRUBBER",
            "SABATIER UNIT",
            "ELECTROLYSER",
            "O2 BUFFER",
            "ALGAE VAT",
            "DISTILLER",
            "FILTER BED",
            "UV STERILISER",
            "WATER TANK",
            "HUMIDIFIER",
            "METHANE VENT",
        ],
    },
];

#[derive(Clone, Copy)]
struct Node {
    at: Point,
    r: f32,
    col: usize,
    row: usize,
}

fn arrow(d: &mut Draft, x: f32, y: f32, angle: f32, style: Style) {
    let barb = |a: f32| (x - a.cos() * 8.0, y - a.sin() * 8.0);
    d.path([barb(angle - 0.45), (x, y), barb(angle + 0.45)], style);
}

fn valve(d: &mut Draft, x: f32, y: f32, style: Style) {
    let q = 7.0;
    d.path(
        [
            (x - q, y - q * 0.7),
            (x + q, y + q * 0.7),
            (x + q, y - q * 0.7),
            (x - q, y + q * 0.7),
            (x - q, y - q * 0.7),
        ],
        style,
    );
    d.line(x, y, x, y - q * 1.5, style);
    d.line(x - q * 0.6, y - q * 1.5, x + q * 0.6, y - q * 1.5, style);
}

/// A vessel, a pump, a heat exchanger or a core.
fn unit(d: &mut Draft, (x, y): Point, r: f32) {
    let heavy = INK.width(2.0);
    match d.rng.int(0, 3) {
        0 => {
            d.rect(x - r * 0.7, y - r * 0.8, r * 1.4, r * 1.6, heavy);
            let dome = (r * 0.7, r * 0.25);
            d.ellipse((x, y - r * 0.8), dome, PI, TAU, 0.0, heavy);
            d.ellipse((x, y + r * 0.8), dome, 0.0, PI, 0.0, heavy);
            for k in 0..3 {
                let level = y - r * 0.1 + k as f32 * r * 0.3;
                d.line(
                    x - r * 0.7,
                    level,
                    x + r * 0.7,
                    level,
                    DIM.dashed(&[5.0, 3.0]),
                );
            }
        }
        1 => {
            d.circle(x, y, r * 0.85, heavy);
            d.path(
                [
                    (x - r * 0.45, y - r * 0.72),
                    (x + r * 0.85, y),
                    (x - r * 0.45, y + r * 0.72),
                ],
                INK,
            );
            d.circle(x, y, r * 0.18, INK);
        }
        2 => {
            d.rect(x - r, y - r * 0.7, r * 2.0, r * 1.4, heavy);
            let coil: Vec<Point> = (0..=10)
                .map(|k| {
                    let side = match k {
                        0 | 10 => 0.0,
                        _ if k % 2 == 1 => -1.0,
                        _ => 1.0,
                    };
                    (x - r + r * 0.2 * k as f32, y + side * r * 0.45)
                })
                .collect();
            d.path(coil, ACCENT);
        }
        _ => {
            d.circle(x, y, r, heavy);
            d.circle(x, y, r * 0.75, INK);
            d.circle(x, y, r * 0.35, ACCENT);
            for k in 0..8 {
                let (q, c) = (k as f32 * FRAC_PI_4).sin_cos();
                d.line(
                    x + c * r * 0.35,
                    y + q * r * 0.35,
                    x + c * r * 0.75,
                    y + q * r * 0.75,
                    DIM,
                );
            }
        }
    }
}

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let (cw, rh) = (a.w / COLS as f32, a.h * 0.96 / ROWS as f32);
    let plant = &PLANTS[d.rng.index(PLANTS.len())];
    let mut names = plant.units.to_vec();
    let mut nodes = Vec::new();
    for row in 0..ROWS {
        for col in 0..COLS {
            let x = a.x + cw * (col as f32 + 0.5);
            let y = a.y + rh * (row as f32 + 0.45);
            let r = cw.min(rh) * 0.2;
            nodes.push(Node {
                at: (x, y),
                r,
                col,
                row,
            });
            unit(d, (x, y), r);
            let name = names.swap_remove(d.rng.index(names.len()));
            d.text(name, x + r * 0.25, y + r * 1.45, 9.5, ACCENT);
            let kind = d.rng.pick(&["E", "P", "T", "V"]);
            let number = d.rng.int(100, 499);
            let measure = d.rng.int(20, 980);
            let measured = d.rng.pick(&["kPa", "K", "L/s", "kW"]);
            let reading = format!("{kind}-{number}  {measure} {measured}");
            d.text(reading, x + r * 0.25, y + r * 1.45 + 11.0, 8.0, DIM);
            // Its sensor.
            d.line(x - r * 0.7, y - r * 0.7, x - r * 1.35, y - r * 1.25, DIM);
            d.circle(x - r * 1.35 - 9.0, y - r * 1.25 - 7.0, 11.0, DIM);
            let sensor = d.rng.pick(&["PT", "TT", "FT", "LT"]);
            d.centered(sensor, x - r * 1.35 - 9.0, y - r * 1.25 - 4.0, 8.0, INK);
        }
    }

    // One loop through every unit, back and forth down the page.
    let mut order = nodes.clone();
    order.sort_by_key(|n| {
        let col = if n.row % 2 == 1 { COLS - n.col } else { n.col };
        (n.row, col)
    });
    for (k, pair) in order.windows(2).enumerate() {
        let (from, to) = (pair[0], pair[1]);
        let style = if k % 3 == 2 { ACCENT } else { INK }.width(1.6);
        let (ax, ay) = from.at;
        let (bx, by) = to.at;
        if from.row == to.row {
            let dir = (bx - ax).signum();
            d.line(ax + dir * from.r, ay, bx - dir * to.r, by, style);
            let heading = if dir > 0.0 { 0.0 } else { PI };
            arrow(d, bx - dir * to.r, by, heading, style);
            let middle = (ax + bx) / 2.0;
            if d.rng.chance(0.7) {
                valve(d, middle, ay, style);
            }
            let fluid = d.rng.pick(&plant.fluids);
            d.centered(fluid, middle, ay + 16.0, 7.5, DIM);
        } else {
            let dir = if from.col == COLS - 1 { 1.0 } else { -1.0 };
            let out = ax + dir * cw * 0.38;
            d.path(
                [
                    (ax + dir * from.r, ay),
                    (out, ay),
                    (out, by),
                    (bx + dir * to.r, by),
                ],
                style,
            );
            let heading = if dir > 0.0 { PI } else { 0.0 };
            arrow(d, bx + dir * to.r, by, heading, style);
            valve(d, out - dir * 14.0, by, style);
        }
    }
    // Bypass lines.
    for col in 0..COLS {
        if !d.rng.chance(0.6) {
            continue;
        }
        let row = d.rng.index(ROWS - 1);
        let (from, to) = (nodes[col + COLS * row], nodes[col + COLS * (row + 1)]);
        let out = from.at.0 - cw * 0.3;
        let style = DIM.dashed(&[7.0, 4.0]);
        d.path(
            [
                (from.at.0 - from.r, from.at.1 + 8.0),
                (out, from.at.1 + 8.0),
                (out, to.at.1 - 8.0),
                (to.at.0 - to.r, to.at.1 - 8.0),
            ],
            style,
        );
        arrow(d, to.at.0 - to.r, to.at.1 - 8.0, 0.0, DIM);
    }

    Title {
        name: plant.name.to_string(),
        kind: "PROCESS FLOW",
    }
}
