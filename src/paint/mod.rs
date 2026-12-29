//! Draws the terminal: the strokes of its sheet as the plotter gets to them, and the panels around
//! them.

mod chrome;
mod text;

use crate::drafting::{Op, Point, Style, Tone};
use crate::terminal::{Phase, Terminal, WIPE};
use text::Text;
use tiny_skia::{
    Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, StrokeDash, Transform,
};

/// A set of colors.
pub struct Theme {
    pub name: &'static str,
    background: [u8; 3],
    ink: [u8; 3],
    dim: [u8; 3],
    accent: [u8; 3],
    grid: [u8; 4],
}

pub const THEMES: [Theme; 4] = [
    Theme {
        name: "Blueprint",
        background: [6, 32, 63],
        ink: [214, 236, 255],
        dim: [95, 147, 196],
        accent: [255, 209, 102],
        grid: [140, 190, 255, 23],
    },
    Theme {
        name: "Phosphor",
        background: [2, 11, 5],
        ink: [141, 255, 173],
        dim: [47, 138, 76],
        accent: [232, 255, 138],
        grid: [90, 255, 140, 20],
    },
    Theme {
        name: "Amber",
        background: [13, 7, 2],
        ink: [255, 194, 102],
        dim: [153, 100, 31],
        accent: [255, 241, 201],
        grid: [255, 170, 60, 20],
    },
    Theme {
        name: "Deep field",
        background: [3, 7, 13],
        ink: [127, 233, 255],
        dim: [46, 114, 133],
        accent: [255, 107, 139],
        grid: [100, 220, 255, 18],
    },
];

impl Theme {
    fn color(&self, tone: Tone, alpha: f32) -> Color {
        let [r, g, b] = match tone {
            Tone::Ink => self.ink,
            Tone::Dim => self.dim,
            Tone::Accent => self.accent,
        };
        Color::from_rgba8(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0) as u8)
    }

    fn background(&self) -> Color {
        let [r, g, b] = self.background;
        Color::from_rgba8(r, g, b, 255)
    }
}

/// A picture, and how page units become its pixels.
struct Surface {
    pixmap: Pixmap,
    scale: f32,
}

impl Surface {
    fn new(width: u32, height: u32, scale: f32) -> Result<Self, String> {
        let pixmap = Pixmap::new(width, height).ok_or("The picture is too large to draw.")?;
        Ok(Self { pixmap, scale })
    }

    fn stroke(&mut self, points: &[Point], width: f32, color: Color, dash: Option<&[f32]>) {
        let Some((&first, rest)) = points.split_first() else {
            return;
        };
        let mut builder = PathBuilder::new();
        builder.move_to(first.0, first.1);
        for &(x, y) in rest {
            builder.line_to(x, y);
        }
        let Some(path) = builder.finish() else {
            return;
        };
        let mut paint = Paint {
            anti_alias: true,
            ..Default::default()
        };
        paint.set_color(color);
        let stroke = Stroke {
            // Never so thin that it fades away on a small screen.
            width: (width * self.scale).max(width.min(1.0) * 0.8) / self.scale,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            dash: dash.and_then(|d| StrokeDash::new(d.to_vec(), 0.0)),
            ..Default::default()
        };
        let transform = Transform::from_scale(self.scale, self.scale);
        self.pixmap
            .stroke_path(&path, &paint, &stroke, transform, None);
    }

    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let Some(rect) = Rect::from_xywh(x, y, w, h) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(color);
        let transform = Transform::from_scale(self.scale, self.scale);
        self.pixmap.fill_rect(rect, &paint, transform, None);
    }

    fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        self.stroke(
            &[(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)],
            1.0,
            color,
            None,
        );
    }

    /// Makes a rectangle see through again.
    fn rub_out(&mut self, (x, y): Point, (w, h): (f32, f32)) {
        let (wide, high) = (self.pixmap.width() as usize, self.pixmap.height() as usize);
        let at = |v: f32, most: usize| ((v * self.scale).round().max(0.0) as usize).min(most);
        let (left, right) = (at(x, wide), at(x + w, wide));
        let pixels = self.pixmap.data_mut();
        for row in at(y, high)..at(y + h, high) {
            pixels[(row * wide + left) * 4..(row * wide + right) * 4].fill(0);
        }
    }
}

/// How far the plotter's strokes have been drawn onto their layer.
#[derive(Default)]
struct Drawn {
    /// Which sheet the layer holds.
    sheet: u32,
    /// The next stroke, and how much of it is there already.
    stroke: usize,
    part: f32,
    /// The distance drawn in all.
    total: f32,
    /// Where the plotter's head is.
    pen: Point,
}

pub struct Painter {
    pub frame: Pixmap,
    /// The scale and the theme are held here and by both surfaces.
    out: Surface,
    layer: Surface,
    background: Pixmap,
    text: Text,
    drawn: Drawn,
    /// The theme asked for; None takes the next one with each sheet.
    chosen: Option<usize>,
    theme: usize,
}

impl Painter {
    /// A painter of pictures `rows` pixels high of a page of this size.
    pub fn new(page: (f32, f32), rows: u32, chosen: Option<usize>) -> Result<Self, String> {
        let scale = rows as f32 / page.1;
        let width = (page.0 * scale).round().max(1.0) as u32;
        let blank = || Pixmap::new(width, rows).ok_or("The picture is too large to draw.");
        Ok(Self {
            frame: blank()?,
            out: Surface::new(width, rows, scale)?,
            layer: Surface::new(width, rows, scale)?,
            background: blank()?,
            text: Text::load()?,
            drawn: Drawn::default(),
            chosen,
            theme: usize::MAX,
        })
    }

    /// Everything that stays put: the graph paper, the rulers and the panels' frames.
    fn lay_background(&mut self, t: &Terminal) -> Result<(), String> {
        let theme = &THEMES[self.theme];
        let mut s = Surface::new(self.frame.width(), self.frame.height(), self.out.scale)?;
        s.pixmap.fill(theme.background());
        let [r, g, b, a] = theme.grid;
        let grid = Color::from_rgba8(r, g, b, a);
        let area = t.area;
        let mut x = area.x;
        while x < area.x + area.w {
            s.stroke(&[(x, area.y), (x, area.y + area.h)], 1.0, grid, None);
            x += 25.0;
        }
        let mut y = area.y;
        while y < area.y + area.h {
            s.stroke(&[(area.x, y), (area.x + area.w, y)], 1.0, grid, None);
            y += 25.0;
        }
        let dim = theme.color(Tone::Dim, 1.0);
        s.frame(area.x, area.y, area.w, area.h, dim);
        for i in 0..(area.w / 10.0) as usize {
            let (x, long) = (
                area.x + i as f32 * 10.0,
                if i % 10 == 0 { 7.0 } else { 3.0 },
            );
            s.stroke(&[(x, area.y), (x, area.y + long)], 1.0, dim, None);
        }
        for i in 0..(area.h / 10.0) as usize {
            let (y, long) = (
                area.y + i as f32 * 10.0,
                if i % 10 == 0 { 7.0 } else { 3.0 },
            );
            s.stroke(&[(area.x, y), (area.x + long, y)], 1.0, dim, None);
        }
        chrome::fixed(&mut s, &mut self.text, theme, t);
        self.background = s.pixmap;
        Ok(())
    }

    /// Draws the strokes on from where the layer had got to, as far as `target` along them.
    fn plot(&mut self, t: &Terminal, target: f32) {
        let theme = &THEMES[self.theme];
        let scale = self.layer.scale;
        while self.drawn.total < target {
            let Some(op) = t.sheet.ops.get(self.drawn.stroke) else {
                break;
            };
            let length = op.length();
            let from = self.drawn.part;
            let to = length.min(from + (target - self.drawn.total));
            let done = to >= length;
            match op {
                Op::Path { points, style } => {
                    let Style {
                        tone,
                        width,
                        alpha,
                        dash,
                    } = *style;
                    let color = theme.color(tone, alpha);
                    // Dashed and faint strokes go down in one pass, so that no joint doubles up.
                    if dash.is_some() || alpha < 1.0 {
                        if done {
                            self.layer.stroke(points, width, color, dash);
                        }
                        self.drawn.pen = points[points.len() - 1];
                    } else {
                        let part = between(points, from, to);
                        if let Some(&end) = part.last() {
                            self.drawn.pen = end;
                        }
                        self.layer.stroke(&part, width, color, None);
                    }
                }
                Op::Dot { at, radius, style } if done => {
                    if let Some(path) = PathBuilder::from_circle(at.0, at.1, *radius) {
                        let mut paint = Paint {
                            anti_alias: true,
                            ..Default::default()
                        };
                        paint.set_color(theme.color(style.tone, style.alpha));
                        self.layer.pixmap.fill_path(
                            &path,
                            &paint,
                            tiny_skia::FillRule::Winding,
                            Transform::from_scale(scale, scale),
                            None,
                        );
                    }
                    self.drawn.pen = *at;
                }
                Op::Text {
                    text,
                    at,
                    size,
                    align,
                    turned,
                    style,
                } if done => {
                    self.text.draw(
                        &mut self.layer.pixmap,
                        text,
                        (at.0 * scale, at.1 * scale),
                        size * scale,
                        *align,
                        theme.color(style.tone, style.alpha),
                        *turned,
                    );
                    self.drawn.pen = *at;
                }
                Op::Clear { at, size } if done => self.layer.rub_out(*at, *size),
                _ => {}
            }
            self.drawn.total += to - from;
            if !done {
                self.drawn.part = to;
                // What is left of the target may be too small to add to `part`.
                break;
            }
            self.drawn.stroke += 1;
            self.drawn.part = 0.0;
        }
    }

    /// Draws the terminal as it is now into `frame`. `clock` is the time of day.
    pub fn paint(&mut self, t: &Terminal, clock: (u16, u16, u16)) -> Result<(), String> {
        let theme = self.chosen.unwrap_or(t.count as usize) % THEMES.len();
        if theme != self.theme {
            self.theme = theme;
            self.lay_background(t)?;
            self.drawn.sheet = 0;
        }
        if self.drawn.sheet != t.count {
            self.layer.pixmap.fill(Color::TRANSPARENT);
            self.drawn = Drawn {
                sheet: t.count,
                ..Drawn::default()
            };
        }
        let target = if t.phase == Phase::Plot {
            t.plotted
        } else {
            f32::INFINITY
        };
        self.plot(t, target);

        let theme = &THEMES[self.theme];
        let accent = theme.color(Tone::Accent, 1.0);
        let out = &mut self.out;
        out.pixmap
            .data_mut()
            .copy_from_slice(self.background.data());
        // A wipe takes the sheet away from the top down.
        let area = t.area;
        let cut = if t.phase == Phase::Wipe {
            area.y + area.h * (t.since / WIPE).min(1.0)
        } else {
            0.0
        };
        let width = out.pixmap.width() as usize * 4;
        let skip = ((cut * out.scale) as usize * width).min(self.layer.pixmap.data().len());
        lay_over(
            &mut out.pixmap.data_mut()[skip..],
            &self.layer.pixmap.data()[skip..],
        );
        if t.phase == Phase::Wipe {
            out.fill(area.x, cut, area.w, 2.0, accent);
        }
        if t.phase == Phase::Plot {
            let (x, y) = self.drawn.pen;
            let faint = theme.color(Tone::Accent, 0.35);
            out.stroke(&[(area.x, y), (area.x + area.w, y)], 1.0, faint, None);
            out.stroke(&[(x, area.y), (x, area.y + area.h)], 1.0, faint, None);
            out.frame(x - 5.0, y - 5.0, 10.0, 10.0, accent);
        }
        chrome::live(out, &mut self.text, theme, t, self.drawn.pen, clock);
        std::mem::swap(&mut self.frame, &mut out.pixmap);
        Ok(())
    }
}

/// Lays one premultiplied picture over another. Most of the top one is empty, and skipped.
fn lay_over(under: &mut [u8], over: &[u8]) {
    let (under, over) = (under.as_chunks_mut::<4>().0, over.as_chunks::<4>().0);
    for (to, from) in under.iter_mut().zip(over) {
        match from[3] {
            0 => {}
            255 => *to = *from,
            alpha => {
                let keep = 255 - u32::from(alpha);
                for (to, &from) in to.iter_mut().zip(from) {
                    *to = (u32::from(from) + (u32::from(*to) * keep + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}

/// The part of a line of points from one distance along it to another.
fn between(points: &[Point], from: f32, to: f32) -> Vec<Point> {
    let mut part = Vec::new();
    let mut before = 0.0;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        let (start, end) = (from.max(before), to.min(before + length));
        if end > start {
            let at = |q: f32| {
                let share = (q - before) / length;
                (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
            };
            if part.is_empty() {
                part.push(at(start));
            }
            part.push(at(end));
        }
        before += length;
    }
    part
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_part_of_a_line() {
        let corner = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(
            between(&corner, 5.0, 15.0),
            [(5.0, 0.0), (10.0, 0.0), (10.0, 5.0)]
        );
        assert!(between(&corner, 20.0, 25.0).is_empty());
    }

    #[test]
    fn lays_over_only_what_is_there() {
        let mut under = [10, 20, 30, 255, 10, 20, 30, 255];
        lay_over(&mut under, &[0, 0, 0, 0, 200, 100, 50, 255]);
        assert_eq!(under, [10, 20, 30, 255, 200, 100, 50, 255]);
    }
}
