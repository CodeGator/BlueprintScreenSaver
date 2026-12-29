//! A circuit board's schematic: chips and passives, joined by traces routed on a grid.

use super::{ACCENT, Align, Area, DIM, Draft, INK, Point, Title};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::f32::consts::{PI, TAU};

type Cell = (i32, i32);

struct Grid {
    cols: i32,
    rows: i32,
    /// Taken by a part.
    blocked: Vec<bool>,
    /// Holding a level trace, and an upright one.
    level: Vec<bool>,
    upright: Vec<bool>,
}

const WAYS: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Grid {
    fn index(&self, (i, j): Cell) -> usize {
        (j * self.cols + i) as usize
    }

    /// The cheapest way from `a` to `b`, turning and crossing as little as it can (A*).
    fn route(&self, a: Cell, b: Cell) -> Option<Vec<Cell>> {
        let states = (self.cols * self.rows) as usize * 4;
        let mut cost = vec![u32::MAX; states];
        let mut before = vec![usize::MAX; states];
        let mut open = BinaryHeap::new();
        for way in 0..4 {
            let state = self.index(a) * 4 + way;
            cost[state] = 0;
            open.push(Reverse((0, state)));
        }
        let mut looked = 0;
        while let Some(Reverse((_, state))) = open.pop() {
            looked += 1;
            if looked > 30_000 {
                break;
            }
            let (cell, way) = (state / 4, state % 4);
            let (i, j) = (cell as i32 % self.cols, cell as i32 / self.cols);
            if (i, j) == b {
                let mut path = Vec::new();
                let mut at = state;
                loop {
                    let c = (at / 4) as i32;
                    path.push((c % self.cols, c / self.cols));
                    if at / 4 == self.index(a) {
                        return Some(path);
                    }
                    at = before[at];
                }
            }
            for (next_way, (di, dj)) in WAYS.iter().enumerate() {
                let (ni, nj) = (i + di, j + dj);
                if ni < 1 || nj < 1 || ni >= self.cols - 1 || nj >= self.rows - 1 {
                    continue;
                }
                let next = self.index((ni, nj));
                if self.blocked[next] && (ni, nj) != b {
                    continue;
                }
                // Never along a trace that is already there.
                let along = if next_way < 2 {
                    &self.level
                } else {
                    &self.upright
                };
                if along[next] || along[cell] {
                    continue;
                }
                let turn = if next_way == way { 0 } else { 2 };
                let crossing = if self.level[next] || self.upright[next] {
                    3
                } else {
                    0
                };
                let total = cost[state] + 1 + turn + crossing;
                let to = next * 4 + next_way;
                if total < cost[to] {
                    cost[to] = total;
                    before[to] = state;
                    let left = (ni - b.0).unsigned_abs() + (nj - b.1).unsigned_abs();
                    open.push(Reverse((total + left, to)));
                }
            }
        }
        None
    }
}

pub(super) fn draw(d: &mut Draft, a: Area) -> Title {
    let c = 13.0;
    let (cols, rows) = ((a.w / c) as i32, (a.h / c) as i32);
    let x = |i: i32| a.x + i as f32 * c;
    let y = |j: i32| a.y + j as f32 * c;
    let cells = (cols * rows) as usize;
    let mut grid = Grid {
        cols,
        rows,
        blocked: vec![false; cells],
        level: vec![false; cells],
        upright: vec![false; cells],
    };
    let mut pins: Vec<Cell> = Vec::new();
    // The room each part has taken, as a corner and a size.
    let mut boxes: Vec<[i32; 4]> = Vec::new();
    let free = |boxes: &[[i32; 4]], i: i32, j: i32, w: i32, h: i32| {
        i > 2
            && j > 2
            && i + w < cols - 3
            && j + h < rows - 3
            && !boxes.iter().any(|&[bi, bj, bw, bh]| {
                i < bi + bw + 4 && i + w + 4 > bi && j < bj + bh + 3 && j + h + 3 > bj
            })
    };

    let mut unit = 0;
    for _ in 0..200 {
        if unit == 9 {
            break;
        }
        let (w, h) = (d.rng.int(7, 12), d.rng.int(6, 14));
        let (i, j) = (d.rng.int(3, cols - w - 4), d.rng.int(3, rows - h - 4));
        if !free(&boxes, i, j, w, h) {
            continue;
        }
        unit += 1;
        boxes.push([i, j, w, h]);
        d.rect(x(i), y(j), w as f32 * c, h as f32 * c, INK.width(2.0));
        d.circle(x(i) + c, y(j) + c, c * 0.28, INK);
        d.text(format!("U{unit}"), x(i), y(j) - 5.0, 10.0, ACCENT);
        let name = d.rng.pick(&[
            "QUANTUM PHY",
            "NAV CORE",
            "PWR SEQ",
            "DAC ARRAY",
            "LATTICE FPGA",
            "SYNC PLL",
            "FLUX ADC",
            "CRYPTO",
            "BUS ARB",
            "IMU FUSE",
        ]);
        let mid = (x(i) + w as f32 * c / 2.0, y(j) + h as f32 * c / 2.0);
        d.centered(name, mid.0, mid.1, 9.0, INK);
        let part = format!("{}{}", d.rng.code(), d.rng.pick(&["A", "B", "X", "LP"]));
        d.centered(part, mid.0, mid.1 + 11.0, 8.0, DIM);
        for cj in j..=j + h {
            for ci in i..=i + w {
                let at = grid.index((ci, cj));
                grid.blocked[at] = true;
            }
        }
        let mut number = 0;
        for side in [-1, 1] {
            let mut pj = j + 1;
            while pj < j + h {
                number += 1;
                let edge = if side < 0 { i } else { i + w };
                let end = edge + side * 2;
                d.line(x(edge), y(pj), x(end), y(pj), INK);
                let at = grid.index((edge + side, pj));
                grid.blocked[at] = true;
                let (outer, inner) = if side < 0 {
                    (Align::Right, Align::Left)
                } else {
                    (Align::Left, Align::Right)
                };
                let off = side as f32 * 3.0;
                d.label(
                    number.to_string(),
                    (x(edge) + off, y(pj) - 2.0),
                    7.0,
                    outer,
                    DIM,
                );
                let signal = d
                    .rng
                    .pick(&["D", "A", "CLK", "SDA", "VCC", "EN", "IRQ", "RX", "TX", "GP"]);
                let signal = format!("{signal}{}", d.rng.int(0, 7));
                d.label(signal, (x(edge) - off, y(pj) + 3.0), 7.5, inner, DIM);
                pins.push((end, pj));
                pj += 2;
            }
        }
    }

    // Resistors, capacitors, coils and diodes.
    let mut counts = [0u32; 4];
    let mut made = 0;
    for _ in 0..500 {
        if made == 22 {
            break;
        }
        let (i, j) = (d.rng.int(3, cols - 9), d.rng.int(3, rows - 6));
        if !free(&boxes, i, j, 4, 2) {
            continue;
        }
        made += 1;
        boxes.push([i, j, 4, 2]);
        let kind = d.rng.pick(&[0, 0, 1, 1, 2, 3]);
        let (px, py, long) = (x(i), y(j + 1), 4.0 * c);
        let heavy = INK.width(2.0);
        match kind {
            0 => {
                let mut points: Vec<Point> = vec![(px, py), (px + c, py)];
                for q in 0..6 {
                    let side = if q % 2 == 1 { 0.45 } else { -0.45 };
                    points.push((px + c + (q as f32 + 0.5) * c / 3.0, py + side * c));
                }
                points.extend([(px + 3.0 * c, py), (px + long, py)]);
                d.path(points, INK);
            }
            1 => {
                d.line(px, py, px + 1.7 * c, py, INK);
                d.line(
                    px + 1.7 * c,
                    py - c * 0.7,
                    px + 1.7 * c,
                    py + c * 0.7,
                    heavy,
                );
                d.line(
                    px + 2.3 * c,
                    py - c * 0.7,
                    px + 2.3 * c,
                    py + c * 0.7,
                    heavy,
                );
                d.line(px + 2.3 * c, py, px + long, py, INK);
            }
            2 => {
                d.line(px, py, px + c, py, INK);
                for q in 0..3 {
                    let mid = px + c + (q as f32 + 0.5) * c * 2.0 / 3.0;
                    d.arc(mid, py, c / 3.0, PI, TAU, INK);
                }
                d.line(px + 3.0 * c, py, px + long, py, INK);
            }
            _ => {
                d.line(px, py, px + 1.4 * c, py, INK);
                d.path(
                    [
                        (px + 1.4 * c, py - c * 0.6),
                        (px + 2.6 * c, py),
                        (px + 1.4 * c, py + c * 0.6),
                        (px + 1.4 * c, py - c * 0.6),
                    ],
                    INK,
                );
                d.line(
                    px + 2.6 * c,
                    py - c * 0.6,
                    px + 2.6 * c,
                    py + c * 0.6,
                    heavy,
                );
                d.line(px + 2.6 * c, py, px + long, py, INK);
            }
        }
        counts[kind] += 1;
        let name = format!("{}{}", ["R", "C", "L", "D"][kind], counts[kind]);
        d.centered(name, px + 2.0 * c, py - c * 0.9, 8.5, ACCENT);
        let value = match kind {
            0 => format!("{}k", d.rng.int(1, 99)),
            1 => format!("{}nF", d.rng.int(1, 470)),
            2 => format!("{}µH", d.rng.int(1, 99)),
            _ => format!("BAT{}", d.rng.int(10, 99)),
        };
        d.centered(value, px + 2.0 * c, py + c * 1.6, 7.5, DIM);
        for q in 1..4 {
            let at = grid.index((i + q, j + 1));
            grid.blocked[at] = true;
        }
        pins.extend([(i, j + 1), (i + 4, j + 1)]);
    }

    // Nets between nearby pins.
    let mut left = Vec::new();
    let mut net = 1;
    while pins.len() > 1 && net < 60 {
        let from = pins.swap_remove(d.rng.index(pins.len()));
        pins.sort_by_key(|&(i, j)| (i - from.0).pow(2) + (j - from.1).pow(2));
        let to = d.rng.index(pins.len().min(6));
        let Some(path) = grid.route(from, pins[to]) else {
            left.push(from);
            continue;
        };
        pins.remove(to);
        for pair in path.windows(2) {
            let ends = [grid.index(pair[0]), grid.index(pair[1])];
            let level = pair[0].1 == pair[1].1;
            for at in ends {
                if level {
                    grid.level[at] = true;
                } else {
                    grid.upright[at] = true;
                }
            }
        }
        let corners: Vec<Point> = path
            .iter()
            .enumerate()
            .filter(|&(k, _)| {
                k == 0
                    || k == path.len() - 1
                    || (path[k - 1].0 != path[k + 1].0 && path[k - 1].1 != path[k + 1].1)
            })
            .map(|(_, &(i, j))| (x(i), y(j)))
            .collect();
        let style = if net % 9 == 0 { ACCENT } else { INK };
        d.path(corners.clone(), style.alpha(0.85));
        for &(i, j) in [path.first(), path.last()].into_iter().flatten() {
            d.dot(x(i), y(j), 2.0, INK);
        }
        if net % 5 == 0 && corners.len() > 2 {
            let (px, py) = corners[1];
            let tag = format!("NET_{}", d.rng.hex(3));
            d.text(tag, px + 3.0, py - 3.0, 7.5, DIM);
        }
        net += 1;
    }

    // Grounds and supply rails on the pins left over.
    for (i, j) in left.into_iter().chain(pins) {
        let (px, py) = (x(i), y(j));
        if d.rng.chance(0.55) {
            d.line(px, py, px, py + c * 0.8, INK);
            for q in 0..3 {
                let half = c * (0.6 - q as f32 * 0.2);
                let low = py + c * (0.8 + q as f32 * 0.3);
                d.line(px - half, low, px + half, low, INK);
            }
        } else {
            d.line(px, py, px, py - c * 0.8, ACCENT);
            d.line(
                px - c * 0.6,
                py - c * 0.8,
                px + c * 0.6,
                py - c * 0.8,
                ACCENT,
            );
            let rail = d.rng.pick(&["+3V3", "+12V", "+1V8", "VBUS"]);
            d.centered(rail, px, py - c * 1.1, 7.5, ACCENT);
        }
    }

    let board = d.rng.pick(&[
        "MAIN LOGIC",
        "ATTITUDE CONTROL",
        "LIFE SUPPORT TELEMETRY",
        "DRIVE IGNITION",
    ]);
    Title {
        name: format!("{board} BOARD"),
        kind: "SCHEMATIC",
    }
}
