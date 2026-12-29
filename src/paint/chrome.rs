//! The terminal around the sheet: header, status bar and side panels.

use super::{Surface, Theme, text::Text};
use crate::drafting::{Align, Point, Tone};
use crate::terminal::{Phase, SIDE, Terminal};
use std::f32::consts::{FRAC_PI_6, TAU};

const SYSTEMS: [&str; 10] = [
    "REACTOR", "COOLANT", "SHIELD", "NAV", "COMMS", "O2 LOOP", "GRAV", "HULL", "DRIVE", "AUX",
];

#[derive(Clone, Copy)]
struct Bounds {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

/// The side panels: log, memory, signals, orientation and subsystems.
fn panels(t: &Terminal) -> [Bounds; 5] {
    let (x, y, w) = (10.0, t.area.y, SIDE - 16.0);
    let h = t.area.h;
    let right = t.page.0 - SIDE + 6.0;
    let log = h * 0.68;
    let (first, second) = (h * 0.27, h * 0.34);
    [
        Bounds { x, y, w, h: log },
        Bounds {
            x,
            y: y + log + 8.0,
            w,
            h: h - log - 8.0,
        },
        Bounds {
            x: right,
            y,
            w,
            h: first,
        },
        Bounds {
            x: right,
            y: y + first + 8.0,
            w,
            h: second,
        },
        Bounds {
            x: right,
            y: y + first + second + 16.0,
            w,
            h: h - first - second - 16.0,
        },
    ]
}

fn write(
    s: &mut Surface,
    text: &mut Text,
    theme: &Theme,
    words: &str,
    (x, y): Point,
    (tone, size, align): (Tone, f32, Align),
) {
    let at = (x * s.scale, y * s.scale);
    text.draw(
        &mut s.pixmap,
        words,
        at,
        size * s.scale,
        align,
        theme.color(tone, 1.0),
        false,
    );
}

/// What never changes while a theme is up.
pub(super) fn fixed(s: &mut Surface, text: &mut Text, theme: &Theme, t: &Terminal) {
    write(
        s,
        text,
        theme,
        "♦ ORBITAL DRAFTING TERMINAL // KERNEL 9.4",
        (12.0, 24.0),
        (Tone::Ink, 13.0, Align::Left),
    );
    if !t.panels {
        return;
    }
    let names = [
        "PROCESS LOG",
        "MEMORY MAP",
        "SIGNAL ANALYSIS",
        "ORIENTATION",
        "SUBSYSTEMS",
    ];
    let dim = theme.color(Tone::Dim, 1.0);
    for (b, name) in panels(t).into_iter().zip(names) {
        s.frame(b.x, b.y, b.w, b.h, dim);
        s.fill(b.x, b.y, b.w, 15.0, dim);
        let at = ((b.x + 5.0) * s.scale, (b.y + 11.0) * s.scale);
        text.draw(
            &mut s.pixmap,
            name,
            at,
            9.0 * s.scale,
            Align::Left,
            theme.background(),
            false,
        );
    }
}

/// What moves.
pub(super) fn live(
    s: &mut Surface,
    text: &mut Text,
    theme: &Theme,
    t: &Terminal,
    pen: Point,
    (hour, minute, second): (u16, u16, u16),
) {
    let (width, height) = t.page;
    let ink = theme.color(Tone::Ink, 1.0);
    let accent = theme.color(Tone::Accent, 1.0);
    write(
        s,
        text,
        theme,
        &format!("SHEET {}   {}", t.sheet.number, t.sheet.kind),
        (width / 2.0, 24.0),
        (Tone::Accent, 12.0, Align::Center),
    );
    write(
        s,
        text,
        theme,
        &format!("{hour:02}:{minute:02}:{second:02}"),
        (width - 12.0, 24.0),
        (Tone::Ink, 12.0, Align::Right),
    );

    let low = height - 10.0;
    let stage = match t.phase {
        Phase::Plot => "PLOTTING",
        Phase::Hold => "VERIFYING",
        Phase::Wipe => "PURGING",
    };
    let progress = t.progress();
    write(
        s,
        text,
        theme,
        stage,
        (12.0, low),
        (Tone::Accent, 11.0, Align::Left),
    );
    s.frame(100.0, low - 9.0, 180.0, 9.0, theme.color(Tone::Dim, 1.0));
    s.fill(102.0, low - 7.0, 176.0 * progress, 5.0, ink);
    write(
        s,
        text,
        theme,
        &format!("{:>3}%", (progress * 100.0) as u32),
        (290.0, low),
        (Tone::Ink, 11.0, Align::Left),
    );
    write(
        s,
        text,
        theme,
        &format!("X {:>7.1}  Y {:>7.1}", pen.0, pen.1),
        (370.0, low),
        (Tone::Dim, 11.0, Align::Left),
    );
    write(
        s,
        text,
        theme,
        &format!("THEME {}", theme.name.to_uppercase()),
        (width - 12.0, low),
        (Tone::Dim, 10.0, Align::Right),
    );
    if !t.panels {
        return;
    }
    let [log, memory, signals, globe, systems] = panels(t);
    let time = t.time;

    let line = 13.0;
    let room = ((log.h - 24.0) / line) as usize;
    let first = t.log.len().saturating_sub(room);
    for (i, words) in t.log[first..].iter().enumerate() {
        let tone = if words.starts_with('!') {
            Tone::Accent
        } else {
            Tone::Ink
        };
        let short: String = words.chars().take(34).collect();
        write(
            s,
            text,
            theme,
            &short,
            (log.x + 6.0, log.y + 28.0 + i as f32 * line),
            (tone, 9.0, Align::Left),
        );
    }

    let cell = (memory.w - 12.0) / 16.0;
    let rows = ((memory.h - 28.0) / cell) as usize;
    for j in 0..rows {
        for i in 0..16 {
            let beat = (time * 1.5 + i as f32 * 0.3 + j as f32 * 0.7).floor();
            let noise = ((i as f32 * 12.9898 + j as f32 * 78.233 + beat * 3.7).sin() * 43_758.547)
                .rem_euclid(1.0);
            let alpha = if noise > 0.9 { 1.0 } else { noise * 0.45 };
            let tone = if noise > 0.96 {
                Tone::Accent
            } else {
                Tone::Ink
            };
            s.fill(
                memory.x + 6.0 + i as f32 * cell,
                memory.y + 20.0 + j as f32 * cell,
                cell - 2.0,
                cell - 2.0,
                theme.color(tone, alpha),
            );
        }
    }

    let each = (signals.h - 15.0) / 3.0;
    for k in 0..3 {
        let middle = signals.y + 15.0 + each * (k as f32 + 0.5);
        let k_ = k as f32;
        let wave: Vec<Point> = (0..=80)
            .map(|i| {
                let u = i as f32 / 80.0;
                let v = (u * (14.0 + k_ * 9.0) + time * (2.0 + k_)).sin()
                    * (u * (3.0 + k_) - time * 0.7).sin()
                    + (u * 97.0 + time * 13.0).sin() * 0.12;
                (
                    signals.x + 6.0 + u * (signals.w - 12.0),
                    middle + v * each * 0.39,
                )
            })
            .collect();
        s.stroke(&wave, 1.0, if k == 1 { accent } else { ink }, None);
        write(
            s,
            text,
            theme,
            &format!("CH{}", k + 1),
            (signals.x + 6.0, middle - each * 0.33),
            (Tone::Dim, 8.0, Align::Left),
        );
    }

    // A turning globe with something in orbit around it.
    let r = globe.w.min(globe.h - 20.0) * 0.38;
    let (cx, cy) = (
        globe.x + globe.w / 2.0,
        globe.y + 15.0 + (globe.h - 15.0) / 2.0,
    );
    let ring = |x: f32, y: f32, rx: f32, ry: f32, tilt: f32| -> Vec<Point> {
        (0..=64)
            .map(|i| {
                let (q, c) = (i as f32 / 64.0 * TAU).sin_cos();
                let (u, v) = (c * rx, q * ry);
                (
                    x + u * tilt.cos() - v * tilt.sin(),
                    y + u * tilt.sin() + v * tilt.cos(),
                )
            })
            .collect()
    };
    let faint = theme.color(Tone::Ink, 0.7);
    for i in 0..6 {
        let turn = i as f32 * FRAC_PI_6 + time * 0.4;
        let rx = (turn.cos().abs() * r).max(0.5);
        s.stroke(&ring(cx, cy, rx, r, 0.0), 1.0, faint, None);
    }
    for i in -2..=2 {
        let (q, c) = (i as f32 * FRAC_PI_6).sin_cos();
        s.stroke(
            &ring(cx, cy + q * r, c * r, c * r * 0.22, 0.0),
            1.0,
            faint,
            None,
        );
    }
    let (rx, ry, tilt) = (r * 1.25, r * 0.34, -0.35f32);
    s.stroke(&ring(cx, cy, rx, ry, tilt), 1.0, accent, None);
    let (u, v) = (time.cos() * rx, time.sin() * ry);
    s.fill(
        cx + u * tilt.cos() - v * tilt.sin() - 3.0,
        cy + u * tilt.sin() + v * tilt.cos() - 3.0,
        6.0,
        6.0,
        accent,
    );

    let step = 20.0f32.min((systems.h - 22.0) / SYSTEMS.len() as f32);
    let bar = (systems.w - 106.0) / 20.0;
    for (i, name) in SYSTEMS.iter().enumerate() {
        let i_ = i as f32;
        let level = 0.55
            + 0.3 * (time * (0.2 + i_ * 0.037) + i_ * 2.0).sin()
            + 0.08 * (time * 2.3 + i_).sin();
        let y = systems.y + 28.0 + i_ * step;
        write(
            s,
            text,
            theme,
            name,
            (systems.x + 6.0, y),
            (Tone::Ink, 9.0, Align::Left),
        );
        for q in 0..20 {
            let color = if (q as f32) / 20.0 < level {
                if level > 0.85 { accent } else { ink }
            } else {
                theme.color(Tone::Ink, 0.07)
            };
            s.fill(
                systems.x + 66.0 + q as f32 * bar,
                y - 7.0,
                bar - 1.5,
                7.0,
                color,
            );
        }
        write(
            s,
            text,
            theme,
            &format!("{:.0}%", level * 100.0),
            (systems.x + systems.w - 6.0, y),
            (Tone::Dim, 9.0, Align::Right),
        );
    }
}
