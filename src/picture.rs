//! Draws sheets without a window and saves them, to look at a change:
//! `cargo test --release -- --ignored`. The pictures are target/picture-*.png.

use crate::drafting::KINDS;
use crate::paint::{Painter, THEMES};
use crate::terminal::{Phase, Rules, Terminal};
use std::time::Instant;

/// A terminal with a sheet of one kind, moved on until it is `share` drawn.
fn terminal(kind: usize, share: f32, aspect: f32) -> Terminal {
    let rules = Rules {
        kinds: vec![kind],
        draw_seconds: 40.0,
        panels: true,
    };
    let mut terminal = Terminal::new(rules, aspect, 11 + kind as u64);
    while terminal.phase == Phase::Plot && terminal.progress() < share {
        terminal.step(1.0 / 30.0);
    }
    terminal
}

fn save(terminal: &Terminal, rows: u32, theme: usize, name: &str) {
    let mut painter = Painter::new(terminal.page, rows, Some(theme)).unwrap();
    let started = Instant::now();
    painter.paint(terminal, (21, 47, 3)).unwrap();
    let first = started.elapsed();
    let started = Instant::now();
    painter.paint(terminal, (21, 47, 3)).unwrap();
    println!("{name}: first {first:?}, then {:?}", started.elapsed());
    let path = format!("{}/target/picture-{name}.png", env!("CARGO_MANIFEST_DIR"));
    painter.frame.save_png(path).unwrap();
}

#[test]
#[ignore = "is for looking at"]
fn sheets_draw_pictures() {
    for kind in 0..KINDS.len() {
        let t = terminal(kind, 1.0, 16.0 / 9.0);
        save(&t, 1080, 0, &format!("sheet-{}", kind + 1));
    }
    for (theme, _) in THEMES.iter().enumerate() {
        save(
            &terminal(3, 1.0, 16.0 / 9.0),
            1080,
            theme,
            &format!("theme-{theme}"),
        );
    }
    save(&terminal(2, 0.5, 16.0 / 9.0), 1080, 0, "plotting");
    save(&terminal(1, 1.0, 9.0 / 16.0), 1440, 0, "upright");
    save(&terminal(0, 1.0, 16.0 / 9.0), 540, 0, "small");
}
