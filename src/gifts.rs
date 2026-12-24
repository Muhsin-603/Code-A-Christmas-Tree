use crate::canvas::{Canvas, Color};
use crate::rng::Rng;

/// Pre-defined floor slots under the tree and beside the fireplace (clear of trunk & stand).
const GIFT_SLOTS: [(i32, i32, i32, i32); 6] = [
    (28, 26, 5, 3),
    (33, 26, 5, 3),
    (45, 26, 5, 3),
    (51, 26, 5, 3),
    (26, 27, 2, 2),
    (56, 27, 3, 2),
];

const SURPRISES: [&str; 6] = ["♥", "✦", "♪", "♛", "♦", "★"];

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: u8,
    ch: char,
    color: Color,
}

#[derive(Clone)]
pub struct Gift {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    wrap: Color,
    ribbon: Color,
    surprise_idx: usize,
    /// `None` = wrapped & closed; `Some(t)` = opening/opened for `t` ticks.
    open_tick: Option<u32>,
}

pub struct GiftManager {
    gifts: Vec<Gift>,
    particles: Vec<Particle>,
}

impl GiftManager {
    pub fn new(rng: &mut Rng) -> Self {
        let mut mgr = Self {
            gifts: Vec::new(),
            particles: Vec::new(),
        };
        // Start with 3 gifts under the tree so users can click immediately.
        for slot in [0, 1, 2] {
            mgr.spawn_in_slot(slot, rng);
        }
        mgr
    }

    pub fn add_gift_from_santa(&mut self, rng: &mut Rng) {
        if let Some(empty_slot) = (0..GIFT_SLOTS.len()).find(|&idx| {
            let (sx, sy, _, _) = GIFT_SLOTS[idx];
            !self.gifts.iter().any(|g| g.x == sx && g.y == sy)
        }) {
            self.spawn_in_slot(empty_slot, rng);
            return;
        }
        // If all slots full, refresh one already-opened gift so Santa always delivers.
        if let Some(g) = self.gifts.iter_mut().find(|g| g.open_tick.is_some()) {
            g.open_tick = None;
            g.wrap = pick_wrap_color(rng);
            g.ribbon = pick_ribbon_color(rng);
            g.surprise_idx = rng.range(SURPRISES.len() as u64) as usize;
        }
    }

    fn spawn_in_slot(&mut self, slot_idx: usize, rng: &mut Rng) {
        let (x, y, w, h) = GIFT_SLOTS[slot_idx];
        self.gifts.push(Gift {
            x,
            y,
            w,
            h,
            wrap: pick_wrap_color(rng),
            ribbon: pick_ribbon_color(rng),
            surprise_idx: rng.range(SURPRISES.len() as u64) as usize,
            open_tick: None,
        });
    }

    /// Handles a click at character cell `(col, row)`. Returns `true` if a gift was triggered.
    pub fn handle_click(&mut self, col: i32, row: i32, rng: &mut Rng) -> bool {
        // Generous ±1 cell hit margin makes small gifts effortless to click.
        let hit = self.gifts.iter_mut().find(|g| {
            col >= g.x - 1 && col <= g.x + g.w && row >= g.y - 2 && row <= g.y + g.h
        });
        if let Some(gift) = hit {
            gift.open_tick = Some(0);
            let cx = gift.x as f32 + gift.w as f32 * 0.5;
            let cy = gift.y as f32;
            spawn_popper_burst(&mut self.particles, cx, cy, rng);
            true
        } else {
            false
        }
    }

    pub fn update(&mut self) {
        for g in &mut self.gifts {
            if let Some(t) = &mut g.open_tick {
                *t = t.saturating_add(1);
            }
        }
        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += 0.14; // gravity
            p.life = p.life.saturating_sub(1);
        }
        self.particles.retain(|p| p.life > 0);
    }

    pub fn draw(&self, canvas: &mut Canvas, frame: u32) {
        for g in &self.gifts {
            draw_gift(canvas, g, frame);
        }
        // Draw confetti / popper particles on top of everything.
        for p in &self.particles {
            canvas.set_depth(p.x.round() as i32, p.y.round() as i32, p.ch, p.color, 320.0);
        }
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.gifts.len()
    }

    #[cfg(test)]
    pub fn is_open(&self, idx: usize) -> bool {
        self.gifts.get(idx).and_then(|g| g.open_tick).is_some()
    }
}

fn spawn_popper_burst(particles: &mut Vec<Particle>, cx: f32, cy: f32, rng: &mut Rng) {
    let glyphs = ['*', '+', '✦', '~', '·', 'o', '!'];
    let colors = [Color::Gold, Color::Red, Color::Cyan, Color::Magenta, Color::Star, Color::PineBright];
    for _ in 0..24 {
        let angle = -0.35 - rng.next_f32() * 2.45; // upward fan
        let speed = 0.45 + rng.next_f32() * 1.15;
        let ch = glyphs[rng.range(glyphs.len() as u64) as usize];
        let color = colors[rng.range(colors.len() as u64) as usize];
        particles.push(Particle {
            x: cx,
            y: cy,
            vx: angle.cos() * speed * 1.35,
            vy: angle.sin() * speed,
            life: 14 + rng.range(16) as u8,
            ch,
            color,
        });
    }
}

fn draw_gift(canvas: &mut Canvas, g: &Gift, frame: u32) {
    let (x, y, w, h) = (g.x, g.y, g.w, g.h);
    let mid = x + w / 2;

    match g.open_tick {
        None => {
            // Wrapped box with vertical/horizontal ribbon and bow on top.
            canvas.draw_box(x, y, w, h, g.wrap, false);
            for dy in 1..h - 1 {
                for dx in 1..w - 1 {
                    let is_rib = x + dx == mid;
                    canvas.set_depth(
                        x + dx,
                        y + dy,
                        if is_rib { '│' } else { '▒' },
                        if is_rib { g.ribbon } else { g.wrap },
                        260.0,
                    );
                }
            }
            // Tightly closed ribbon borders preserving crisp corners.
            for dx in 1..w - 1 {
                let is_mid = x + dx == mid;
                canvas.set_depth(x + dx, y, if is_mid { '┬' } else { '─' }, g.wrap, 260.0);
                canvas.set_depth(x + dx, y + h - 1, if is_mid { '┴' } else { '─' }, g.wrap, 260.0);
            }
            canvas.set_depth(x, y, '┌', g.wrap, 260.0);
            canvas.set_depth(x + w - 1, y, '┐', g.wrap, 260.0);
            canvas.set_depth(x, y + h - 1, '└', g.wrap, 260.0);
            canvas.set_depth(x + w - 1, y + h - 1, '┘', g.wrap, 260.0);
            for dy in 1..h - 1 {
                canvas.set_depth(x, y + dy, '│', g.wrap, 260.0);
                canvas.set_depth(x + w - 1, y + dy, '│', g.wrap, 260.0);
            }
            // Bow glint.
            let bow_col = if (frame / 6) % 2 == 0 { Color::Star } else { g.ribbon };
            canvas.set_depth(mid - 1, y - 1, '(', bow_col, 265.0);
            canvas.set_depth(mid, y - 1, 'o', bow_col, 265.0);
            canvas.set_depth(mid + 1, y - 1, ')', bow_col, 265.0);
        }
        Some(t) => {
            // Opened gift box! Lid flies upward then settles tilted to the right.
            for dx in 0..w {
                canvas.set_depth(x + dx, y + h - 1, '═', g.wrap, 260.0);
            }
            for dy in 1..h - 1 {
                canvas.set_depth(x, y + dy, '║', g.wrap, 260.0);
                canvas.set_depth(x + w - 1, y + dy, '║', g.wrap, 260.0);
                for dx in 1..w - 1 {
                    canvas.set_depth(x + dx, y + dy, ' ', Color::Bg, 259.0);
                }
            }
            // Popped-off lid animation.
            let lid_y = if t < 5 { y - 1 - t as i32 } else { y - 1 };
            let lid_x = if t < 5 { x + 1 } else { x + w - 1 };
            canvas.set_depth(lid_x, lid_y, '▀', g.ribbon, 262.0);
            canvas.set_depth(lid_x + 1, lid_y, '▀', g.wrap, 262.0);

            // Surprise item springing out above the open box!
            let bounce = if t < 12 {
                (t as f32 * 0.55).sin().abs() * 2.5
            } else {
                ((frame as f32 * 0.25).sin().abs()) * 0.8
            };
            let sy = y - 1 - bounce.round() as i32;
            let glyph = SURPRISES[g.surprise_idx % SURPRISES.len()];
            let scol = if (frame / 3) % 2 == 0 { Color::Star } else { g.ribbon };
            canvas.set_depth(mid, sy, glyph.chars().next().unwrap_or('★'), scol, 270.0);
            // Tiny spring coil / popper trail inside opening.
            if t < 18 {
                canvas.set_depth(mid, y, if t % 2 == 0 { '!' } else { '|' }, Color::Gold, 264.0);
            }
        }
    }
}

fn pick_wrap_color(rng: &mut Rng) -> Color {
    match rng.range(4) {
        0 => Color::Red,
        1 => Color::Blue,
        2 => Color::Magenta,
        _ => Color::Cyan,
    }
}

fn pick_ribbon_color(rng: &mut Rng) -> Color {
    if rng.range(2) == 0 { Color::Gold } else { Color::White }
}
