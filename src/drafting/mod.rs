//! What goes on a sheet. Nothing here draws.
//!
//! A sheet is a list of strokes in the order the plotter makes them, placed on a page at least
//! 1600 by 900 units, stretched one way or the other to the screen's shape.

mod circuit;
mod floor;
mod orbit;
mod plant;
mod quantum;
mod ship;
mod shuttle;
mod warp;

use std::f32::consts::{PI, TAU};

/// Draws one kind of sheet.
type Drawer = fn(&mut Draft, Area) -> Title;

/// The kinds of sheet: the name the settings know each by, and what draws it.
pub const KINDS: [(&str, Drawer); 8] = [
    ("Ships", ship::draw),
    ("Circuit boards", circuit::draw),
    ("Floor plans", floor::draw),
    ("Warp drives", warp::draw),
    ("Shuttles", shuttle::draw),
    ("Star charts", orbit::draw),
    ("Plant flows", plant::draw),
    ("Quantum circuits", quantum::draw),
];

/// A small random number generator (xorshift).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// From 0 up to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// From `low` to `high`, both included.
    pub fn int(&mut self, low: i32, high: i32) -> i32 {
        low + (self.unit() * (high - low + 1) as f32) as i32
    }

    /// Below `length`, which must not be 0.
    pub fn index(&mut self, length: usize) -> usize {
        ((self.unit() * length as f32) as usize).min(length - 1)
    }

    pub fn chance(&mut self, odds: f32) -> bool {
        self.unit() < odds
    }

    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.index(list.len())]
    }

    pub fn hex(&mut self, digits: usize) -> String {
        (0..digits)
            .map(|_| char::from(b"0123456789ABCDEF"[self.index(16)]))
            .collect()
    }

    /// A made up part number.
    pub fn code(&mut self) -> String {
        let letters = self.pick(&["KV", "TR", "MX", "HX", "QN", "VD", "AE"]);
        format!("{letters}-{}", self.int(100, 999))
    }
}

/// Which of the theme's colors a stroke is in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tone {
    Ink,
    Dim,
    Accent,
}

#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub tone: Tone,
    pub width: f32,
    pub alpha: f32,
    pub dash: Option<&'static [f32]>,
}

pub const INK: Style = Style {
    tone: Tone::Ink,
    width: 1.0,
    alpha: 1.0,
    dash: None,
};
pub const DIM: Style = Style {
    tone: Tone::Dim,
    ..INK
};
pub const ACCENT: Style = Style {
    tone: Tone::Accent,
    ..INK
};

impl Style {
    pub const fn width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    pub const fn alpha(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }

    pub const fn dashed(self, dash: &'static [f32]) -> Self {
        Self {
            dash: Some(dash),
            ..self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub type Point = (f32, f32);

#[derive(Debug)]
pub enum Op {
    Path {
        points: Vec<Point>,
        style: Style,
    },
    Dot {
        at: Point,
        radius: f32,
        style: Style,
    },
    Text {
        text: String,
        at: Point,
        size: f32,
        align: Align,
        /// Turned a quarter to the right, to read downwards.
        turned: bool,
        style: Style,
    },
    /// Rubs out a rectangle, to make room for a label.
    Clear {
        at: Point,
        size: (f32, f32),
    },
}

impl Op {
    /// How much of the plotter's time the stroke takes, as a distance.
    pub fn length(&self) -> f32 {
        match self {
            Op::Path { points, .. } => points
                .windows(2)
                .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
                .sum(),
            Op::Text { text, .. } => text.chars().count() as f32 * 5.0,
            Op::Dot { .. } | Op::Clear { .. } => 4.0,
        }
    }
}

/// The part of the page a sheet may use.
#[derive(Debug, Clone, Copy)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// What a sheet is called, for its title block.
pub struct Title {
    pub name: String,
    pub kind: &'static str,
}

/// The strokes of a sheet as they are put together.
pub struct Draft {
    pub ops: Vec<Op>,
    pub rng: Rng,
}

impl Draft {
    pub fn new(rng: Rng) -> Self {
        Self {
            ops: Vec::new(),
            rng,
        }
    }

    pub fn path(&mut self, points: impl Into<Vec<Point>>, style: Style) {
        let op = Op::Path {
            points: points.into(),
            style,
        };
        if op.length() > 0.0 {
            self.ops.push(op);
        }
    }

    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, style: Style) {
        self.path([(x1, y1), (x2, y2)], style);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, style: Style) {
        self.path(
            [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)],
            style,
        );
    }

    /// Part of a circle, from one angle to another.
    pub fn arc(&mut self, x: f32, y: f32, r: f32, from: f32, to: f32, style: Style) {
        let steps = ((to - from).abs() * r.max(0.0).sqrt() * 1.6)
            .ceil()
            .max(6.0) as usize;
        let points: Vec<Point> = (0..=steps)
            .map(|i| {
                let a = from + (to - from) * i as f32 / steps as f32;
                (x + a.cos() * r, y + a.sin() * r)
            })
            .collect();
        self.path(points, style);
    }

    pub fn circle(&mut self, x: f32, y: f32, r: f32, style: Style) {
        self.arc(x, y, r, 0.0, TAU, style);
    }

    /// Part of an ellipse, tilted by `tilt`.
    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(
        &mut self,
        (x, y): Point,
        (rx, ry): (f32, f32),
        from: f32,
        to: f32,
        tilt: f32,
        style: Style,
    ) {
        let points: Vec<Point> = (0..=96)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 96.0;
                let (u, v) = (a.cos() * rx, a.sin() * ry);
                (
                    x + u * tilt.cos() - v * tilt.sin(),
                    y + u * tilt.sin() + v * tilt.cos(),
                )
            })
            .collect();
        self.path(points, style);
    }

    pub fn dot(&mut self, x: f32, y: f32, radius: f32, style: Style) {
        self.ops.push(Op::Dot {
            at: (x, y),
            radius,
            style,
        });
    }

    pub fn label(
        &mut self,
        text: impl Into<String>,
        (x, y): Point,
        size: f32,
        align: Align,
        style: Style,
    ) {
        self.ops.push(Op::Text {
            text: text.into(),
            at: (x, y),
            size,
            align,
            turned: false,
            style,
        });
    }

    pub fn text(&mut self, text: impl Into<String>, x: f32, y: f32, size: f32, style: Style) {
        self.label(text, (x, y), size, Align::Left, style);
    }

    pub fn centered(&mut self, text: impl Into<String>, x: f32, y: f32, size: f32, style: Style) {
        self.label(text, (x, y), size, Align::Center, style);
    }

    pub fn clear(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.ops.push(Op::Clear {
            at: (x, y),
            size: (w, h),
        });
    }

    /// Section lining at 45 degrees, clipped to a box.
    pub fn hatch(&mut self, x: f32, y: f32, w: f32, h: f32, gap: f32, style: Style) {
        let mut d = gap;
        while d < w + h {
            self.line(
                x + d.min(w),
                y + (d - w).max(0.0),
                x + (d - h).max(0.0),
                y + d.min(h),
                style,
            );
            d += gap;
        }
    }

    /// A dimension line with arrows and its measure, either level or upright.
    pub fn dimension(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, text: impl Into<String>) {
        const HEAD: f32 = 6.0;
        let a = (y2 - y1).atan2(x2 - x1);
        self.line(x1, y1, x2, y2, DIM);
        for (x, y, d) in [(x1, y1, a), (x2, y2, a + PI)] {
            self.path(
                [
                    (x + (d + 0.4).cos() * HEAD, y + (d + 0.4).sin() * HEAD),
                    (x, y),
                    (x + (d - 0.4).cos() * HEAD, y + (d - 0.4).sin() * HEAD),
                ],
                DIM,
            );
            let (sx, sy) = (a.sin() * HEAD, a.cos() * HEAD);
            self.line(x + sx, y - sy, x - sx, y + sy, DIM);
        }
        let upright = (x2 - x1).abs() < (y2 - y1).abs();
        let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
        self.ops.push(Op::Text {
            text: text.into(),
            at: if upright {
                (mx + 5.0, my)
            } else {
                (mx, my - 5.0)
            },
            size: 9.0,
            align: Align::Center,
            turned: upright,
            style: DIM,
        });
    }

    /// A leader line from a part to its name.
    pub fn callout(&mut self, (x, y): Point, (tx, ty): Point, title: &str, sub: String) {
        let dir = if tx > x { 1.0 } else { -1.0 };
        self.dot(x, y, 2.5, ACCENT);
        self.path([(x, y), (tx - dir * 18.0, ty), (tx, ty)], ACCENT.alpha(0.8));
        let align = if dir > 0.0 { Align::Left } else { Align::Right };
        self.label(title, (tx + dir * 4.0, ty - 2.0), 10.0, align, ACCENT);
        self.label(sub, (tx + dir * 4.0, ty + 10.0), 8.5, align, DIM);
    }

    /// A graph of up to two curves, each from 0 to 1 over 0 to 1.
    pub fn graph(&mut self, area: Area, title: &str, curves: &[&dyn Fn(f32) -> f32]) {
        let Area { x, y, w, h } = area;
        self.rect(x, y, w, h, INK);
        for i in 1..8 {
            let gx = x + w * i as f32 / 8.0;
            self.line(gx, y, gx, y + h, DIM.alpha(0.35));
        }
        for i in 1..4 {
            let gy = y + h * i as f32 / 4.0;
            self.line(x, gy, x + w, gy, DIM.alpha(0.35));
        }
        for (k, curve) in curves.iter().enumerate() {
            let points: Vec<Point> = (0..=90)
                .map(|i| {
                    let u = i as f32 / 90.0;
                    (x + w * u, y + h - curve(u).clamp(0.0, 1.0) * h)
                })
                .collect();
            self.path(points, if k == 0 { ACCENT.width(1.6) } else { DIM });
        }
        self.text(title, x, y - 6.0, 9.5, INK);
    }

    /// A two column table.
    pub fn table(&mut self, x: f32, y: f32, w: f32, head: [&str; 2], rows: &[[String; 2]]) {
        const ROW: f32 = 16.0;
        let height = ROW * (rows.len() + 1) as f32;
        self.rect(x, y, w, height, INK);
        self.line(x + w * 0.58, y, x + w * 0.58, y + height, DIM);
        let head = head.map(str::to_string);
        for (i, row) in std::iter::once(&head).chain(rows).enumerate() {
            let top = y + ROW * i as f32;
            if i > 0 {
                self.line(x, top, x + w, top, DIM);
            }
            let style = if i > 0 { INK } else { ACCENT };
            self.text(row[0].clone(), x + 5.0, top + 11.5, 8.5, style);
            self.text(row[1].clone(), x + w * 0.58 + 5.0, top + 11.5, 8.5, style);
        }
    }
}

/// A finished sheet.
pub struct Sheet {
    pub ops: Vec<Op>,
    pub number: String,
    pub kind: &'static str,
    /// The plotter's way through all the strokes.
    pub length: f32,
}

/// Draws a sheet of one of `KINDS` to fit `area`, with its title block in the lower right.
pub fn compose(kind: usize, area: Area, count: u32, rng: Rng) -> Sheet {
    let mut draft = Draft::new(rng);
    let inner = Area {
        x: area.x + 14.0,
        y: area.y + 10.0,
        w: area.w - 28.0,
        h: area.h - 84.0,
    };
    let title = KINDS[kind].1(&mut draft, inner);
    let number = format!("{}-{count:03}", draft.rng.code());

    let d = &mut draft;
    let w = 360.0f32.min(area.w * 0.5);
    let h = 58.0;
    let (x, y) = (area.x + area.w - w - 6.0, area.y + area.h - h - 6.0);
    d.clear(x, y, w, h);
    d.rect(x, y, w, h, INK.width(2.0));
    d.line(x, y + 24.0, x + w, y + 24.0, INK);
    d.line(x + w * 0.62, y + 24.0, x + w * 0.62, y + h, INK);
    d.text(title.name, x + 8.0, y + 17.0, 12.0, ACCENT);
    d.text(title.kind, x + 8.0, y + 39.0, 9.0, INK);
    let scale = d.rng.pick(&[20, 50, 100, 250]);
    let revision = d.rng.pick(&['A', 'B', 'C', 'D', 'E', 'F']);
    d.text(
        format!("SCALE 1:{scale}  REV {revision}"),
        x + 8.0,
        y + 51.0,
        8.5,
        DIM,
    );
    let right = x + w * 0.62 + 8.0;
    d.text(format!("DWG {number}"), right, y + 39.0, 9.0, INK);
    let check = d.rng.hex(4);
    d.text(format!("CHK: AUTO / {check}"), right, y + 51.0, 8.5, DIM);

    let length = draft.ops.iter().map(Op::length).sum();
    Sheet {
        ops: draft.ops,
        number,
        kind: title.kind,
        length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_draws_on_any_shape_of_screen() {
        // Wide, very wide, and upright.
        for (w, h) in [(1176.0, 818.0), (1700.0, 818.0), (1580.0, 2760.0)] {
            let area = Area {
                x: 232.0,
                y: 46.0,
                w,
                h,
            };
            for (kind, (name, _)) in KINDS.iter().enumerate() {
                for seed in 0..40 {
                    let sheet = compose(kind, area, 1, Rng::new(seed));
                    assert!(sheet.ops.len() > 40, "{name} {seed}");
                    assert!(sheet.length.is_finite(), "{name} {seed}");
                }
            }
        }
    }

    #[test]
    fn numbers_stay_in_range() {
        let mut rng = Rng::new(5);
        for _ in 0..10_000 {
            assert!((2..=4).contains(&rng.int(2, 4)));
            assert!(rng.index(3) < 3);
        }
    }
}
