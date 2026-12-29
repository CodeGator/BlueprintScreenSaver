//! Lettering in Consolas, which comes with Windows.

use crate::drafting::Align;
use fontdue::{Font, FontSettings, Metrics};
use std::collections::HashMap;
use tiny_skia::{Color, Pixmap};

pub struct Text {
    font: Font,
    /// Letters already drawn, by the letter and its size in quarter pixels.
    known: HashMap<(char, u32), (Metrics, Vec<u8>)>,
}

impl Text {
    pub fn load() -> Result<Self, String> {
        let windows = std::env::var_os("WINDIR").ok_or("WINDIR is not set")?;
        let path = std::path::Path::new(&windows)
            .join("Fonts")
            .join("consola.ttf");
        let bytes = std::fs::read(path).map_err(|e| format!("Consolas could not be read: {e}"))?;
        let font = Font::from_bytes(bytes, FontSettings::default()).map_err(str::to_string)?;
        Ok(Self {
            font,
            known: HashMap::new(),
        })
    }

    /// Writes with the baseline at `y`, in pixels. `turned` reads downwards, about the same point.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        target: &mut Pixmap,
        text: &str,
        (x, y): (f32, f32),
        px: f32,
        align: Align,
        color: Color,
        turned: bool,
    ) {
        let px = (px.max(4.0) * 4.0).round() / 4.0;
        let width = self.font.metrics('M', px).advance_width * text.chars().count() as f32;
        let mut pen = match align {
            Align::Left => 0.0,
            Align::Center => -width / 2.0,
            Align::Right => -width,
        };
        let color = color.to_color_u8();
        let ink = [color.red(), color.green(), color.blue()].map(u32::from);
        let strength = u32::from(color.alpha());
        let (wide, high) = (target.width() as i32, target.height() as i32);
        let pixels = target.data_mut();
        for letter in text.chars() {
            let (metrics, coverage) = self
                .known
                .entry((letter, (px * 4.0) as u32))
                .or_insert_with(|| self.font.rasterize(letter, px));
            // Where the letter's top left corner is, along the line and across it.
            let along = (pen + metrics.xmin as f32).round() as i32;
            let across = -(metrics.height as i32 + metrics.ymin);
            for row in 0..metrics.height {
                for column in 0..metrics.width {
                    let alpha = u32::from(coverage[row * metrics.width + column]) * strength / 255;
                    if alpha == 0 {
                        continue;
                    }
                    let (u, v) = (along + column as i32, across + row as i32);
                    let (dx, dy) = if turned { (-v, u) } else { (u, v) };
                    let (tx, ty) = (x.round() as i32 + dx, y.round() as i32 + dy);
                    if tx < 0 || ty < 0 || tx >= wide || ty >= high {
                        continue;
                    }
                    let at = (ty * wide + tx) as usize * 4;
                    // Premultiplied source over what is there.
                    let keep = 255 - alpha;
                    for k in 0..3 {
                        let under = u32::from(pixels[at + k]);
                        pixels[at + k] = ((ink[k] * alpha + under * keep + 127) / 255) as u8;
                    }
                    let under = u32::from(pixels[at + 3]);
                    pixels[at + 3] = (alpha + (under * keep + 127) / 255).min(255) as u8;
                }
            }
            pen += metrics.advance_width;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drafting::{Area, KINDS, Op, Rng, compose};

    #[test]
    fn the_font_has_every_letter_the_sheets_use() {
        let text = Text::load().unwrap();
        let area = Area {
            x: 232.0,
            y: 46.0,
            w: 1136.0,
            h: 818.0,
        };
        let mut used = String::from("♦");
        for kind in 0..KINDS.len() {
            for seed in 0..20 {
                for op in compose(kind, area, 1, Rng::new(seed)).ops {
                    if let Op::Text { text, .. } = op {
                        used += &text;
                    }
                }
            }
        }
        for letter in used.chars() {
            assert!(text.font.lookup_glyph_index(letter) != 0, "{letter:?}");
        }
    }
}
