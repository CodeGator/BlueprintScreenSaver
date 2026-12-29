//! The drafting terminal: which sheet is up, how far the plotter has got and what the log says.
//! Nothing here draws.

use crate::drafting::{Area, KINDS, Rng, Sheet, compose};

const HOLD: f32 = 14.0;
pub const WIPE: f32 = 1.6;
const LOG_LINES: usize = 80;
/// Room for the header, the status bar and each side panel, in page units.
pub const HEADER: f32 = 38.0;
pub const FOOTER: f32 = 28.0;
pub const SIDE: f32 = 232.0;

/// The page a screen of this shape shows, in units: at least 1600 by 900.
pub fn page(aspect: f32) -> (f32, f32) {
    if aspect >= 16.0 / 9.0 {
        (900.0 * aspect, 900.0)
    } else {
        (1600.0, 1600.0 / aspect)
    }
}

/// Whether there is room for the side panels, and where the drawing goes.
pub fn drawing_area((width, height): (f32, f32), panels: bool) -> (bool, Area) {
    let panels = panels && width / height > 1.35;
    let side = if panels { SIDE } else { 10.0 };
    let area = Area {
        x: side,
        y: HEADER + 8.0,
        w: width - 2.0 * side,
        h: height - HEADER - FOOTER - 16.0,
    };
    (panels, area)
}

/// What the settings ask of the terminal.
#[derive(Debug, Clone)]
pub struct Rules {
    /// The kinds of sheet to draw, as places in `KINDS`. Empty means all of them.
    pub kinds: Vec<usize>,
    /// How long the plotter takes over a sheet, in seconds.
    pub draw_seconds: f32,
    pub panels: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    Plot,
    Hold,
    Wipe,
}

pub struct Terminal {
    pub rules: Rules,
    pub page: (f32, f32),
    pub panels: bool,
    pub area: Area,
    pub sheet: Sheet,
    /// The sheets so far, this one included, so that a new one can be told apart.
    pub count: u32,
    /// How far along its strokes the plotter is.
    pub plotted: f32,
    pub phase: Phase,
    /// How long this phase has lasted.
    pub since: f32,
    /// Seconds since the terminal started.
    pub time: f32,
    pub log: Vec<String>,
    /// The kinds still to come, so that each shows once before any repeats.
    queue: Vec<usize>,
    kind: usize,
    chatter: f32,
    rng: Rng,
}

impl Terminal {
    pub fn new(rules: Rules, aspect: f32, seed: u64) -> Self {
        let page = page(aspect);
        let (panels, area) = drawing_area(page, rules.panels);
        let mut rng = Rng::new(seed);
        // A first few draws, as the generator starts out poorly mixed.
        for _ in 0..8 {
            rng.unit();
        }
        let log = [
            "> BOOT DRAFTING KERNEL 9.4",
            "  cpu lattice .......... OK",
            "  plotter bus .......... OK",
            "  vector cache 512 TB .. OK",
            "> MOUNT ARCHIVE /dwg",
            "  4,096 sheets indexed",
        ]
        .map(str::to_string)
        .to_vec();
        let number = rng.int(1, 40) as u32;
        let mut terminal = Self {
            rules,
            page,
            panels,
            area,
            sheet: Sheet {
                ops: Vec::new(),
                number: String::new(),
                kind: "",
                length: 0.0,
            },
            count: number,
            plotted: 0.0,
            phase: Phase::Plot,
            since: 0.0,
            time: 0.0,
            log,
            queue: Vec::new(),
            kind: KINDS.len(),
            chatter: 0.0,
            rng,
        };
        terminal.next_sheet();
        terminal
    }

    fn next_kind(&mut self) -> usize {
        if self.queue.is_empty() {
            let mut all: Vec<usize> = if self.rules.kinds.is_empty() {
                (0..KINDS.len()).collect()
            } else {
                self.rules.kinds.clone()
            };
            while !all.is_empty() {
                self.queue.push(all.swap_remove(self.rng.index(all.len())));
            }
            // Not the same kind twice running.
            if self.queue.last() == Some(&self.kind) {
                self.queue.rotate_right(1);
            }
        }
        self.queue.pop().unwrap_or(0)
    }

    pub fn next_sheet(&mut self) {
        self.kind = self.next_kind();
        self.count += 1;
        // Each sheet gets a generator of its own, seeded from the terminal's.
        let seed =
            (u64::from(self.rng.unit().to_bits()) << 32) | u64::from(self.rng.unit().to_bits());
        let mut rng = Rng::new(seed);
        for _ in 0..8 {
            rng.unit();
        }
        self.sheet = compose(self.kind, self.area, self.count, rng);
        self.plotted = 0.0;
        self.phase = Phase::Plot;
        self.since = 0.0;
        self.say(format!("> OPEN {}", self.sheet.number));
        self.say(format!("> PLOT {} ENTITIES", self.sheet.ops.len()));
    }

    fn say(&mut self, line: String) {
        self.log.push(line);
        if self.log.len() > LOG_LINES {
            self.log.remove(0);
        }
    }

    fn idle_talk(&mut self) -> String {
        let r = &mut self.rng;
        match r.index(8) {
            0 => format!("  vertex {}:{} snapped", r.hex(4), r.hex(4)),
            1 => format!("  solve constraint #{} OK", r.int(100, 999)),
            2 => {
                let layer = r.pick(&["STRUCT", "ELEC", "HVAC", "ANNOT", "DIM"]);
                format!("  layer {layer} flushed")
            }
            3 => format!("  crc 0x{}", r.hex(8)),
            4 => format!("  stress test {} PASS", r.code()),
            5 => format!("  sync node-{} {}ms", r.int(1, 32), r.int(2, 90)),
            6 => format!("! tolerance drift {}", r.code()),
            _ => format!("  mesh refine pass {}/9", r.int(1, 9)),
        }
    }

    /// How far through the sheet the plotter is, from 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.plotted / self.sheet.length.max(1.0)).min(1.0)
    }

    pub fn step(&mut self, seconds: f32) {
        self.time += seconds;
        self.since += seconds;
        match self.phase {
            Phase::Plot => {
                self.plotted += self.sheet.length / self.rules.draw_seconds * seconds;
                if self.plotted >= self.sheet.length {
                    self.phase = Phase::Hold;
                    self.since = 0.0;
                    self.say(format!("> {} COMPLETE", self.sheet.number));
                }
            }
            Phase::Hold if self.since > HOLD => {
                self.phase = Phase::Wipe;
                self.since = 0.0;
                self.say("> ARCHIVE + PURGE".to_string());
            }
            Phase::Wipe if self.since > WIPE => self.next_sheet(),
            _ => {}
        }
        self.chatter -= seconds;
        if self.chatter <= 0.0 {
            let line = self.idle_talk();
            self.say(line);
            self.chatter = self.rng.range(0.12, 0.8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(kinds: Vec<usize>) -> Rules {
        Rules {
            kinds,
            draw_seconds: 2.0,
            panels: true,
        }
    }

    #[test]
    fn plots_holds_wipes_and_moves_on() {
        let mut t = Terminal::new(rules(vec![]), 16.0 / 9.0, 3);
        let first = t.count;
        let mut seen = Vec::new();
        for _ in 0..30 * 400 {
            t.step(1.0 / 30.0);
            if !seen.contains(&t.sheet.kind) {
                seen.push(t.sheet.kind);
            }
        }
        assert_eq!(seen.len(), KINDS.len());
        assert!(t.count >= first + KINDS.len() as u32);
    }

    #[test]
    fn keeps_to_the_kinds_asked_for() {
        let mut t = Terminal::new(rules(vec![2]), 16.0 / 9.0, 3);
        for _ in 0..30 * 100 {
            t.step(1.0 / 30.0);
            assert_eq!(t.sheet.kind, "FLOOR PLAN");
        }
    }

    #[test]
    fn leaves_the_panels_off_a_tall_screen() {
        assert!(drawing_area(page(16.0 / 9.0), true).0);
        assert!(!drawing_area(page(9.0 / 16.0), true).0);
        assert!(!drawing_area(page(16.0 / 9.0), false).0);
    }
}
