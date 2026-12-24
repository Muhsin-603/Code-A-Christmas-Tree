use crate::canvas::{Canvas, Color};
use crate::gifts::GiftManager;
use crate::rng::Rng;
use crate::room::{CHIMNEY_X, WIN_X, WIN_Y};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SantaState {
    Idle,
    RoofEnter,
    WalkToTree,
    PlaceGifts,
    SneakToWindow,
    WindowExit,
    SkyRide,
}

pub struct Santa {
    state: SantaState,
    tick: u32,
    countdown: u32,
}

impl Santa {
    pub fn new(rng: &mut Rng) -> Self {
        Self {
            state: SantaState::Idle,
            tick: 0,
            // First mischievous visit arrives quickly (~5s at 15 FPS), then random 9–18s.
            countdown: rng.range_inclusive(65, 95),
        }
    }

    pub fn trigger_now(&mut self) {
        if self.state == SantaState::Idle {
            self.state = SantaState::RoofEnter;
            self.tick = 0;
        }
    }

    pub fn sky_progress(&self) -> Option<f32> {
        if self.state == SantaState::SkyRide {
            Some((self.tick as f32 / 90.0).clamp(0.0, 1.0))
        } else {
            None
        }
    }

    pub fn status_label(&self) -> &'static str {
        match self.state {
            SantaState::Idle => "Cozy night — click any gift under the tree!",
            SantaState::RoofEnter => "Shh! Santa is coming down the chimney...",
            SantaState::WalkToTree => "Santa tiptoes toward the tree with his sack!",
            SantaState::PlaceGifts => "Santa secretly places shiny new gifts!",
            SantaState::SneakToWindow => "He grins mischievously and sneaks to the window...",
            SantaState::WindowExit => "Out the window he hops!",
            SantaState::SkyRide => "Look! Santa & reindeer flying across the night sky!",
        }
    }

    pub fn update(&mut self, gifts: &mut GiftManager, rng: &mut Rng) {
        self.tick = self.tick.saturating_add(1);
        match self.state {
            SantaState::Idle => {
                if self.countdown > 0 {
                    self.countdown -= 1;
                } else {
                    self.state = SantaState::RoofEnter;
                    self.tick = 0;
                }
            }
            SantaState::RoofEnter if self.tick >= 26 => {
                self.state = SantaState::WalkToTree;
                self.tick = 0;
            }
            SantaState::WalkToTree if self.tick >= 26 => {
                self.state = SantaState::PlaceGifts;
                self.tick = 0;
            }
            SantaState::PlaceGifts => {
                if self.tick == 12 {
                    gifts.add_gift_from_santa(rng);
                }
                if self.tick == 24 {
                    gifts.add_gift_from_santa(rng);
                }
                if self.tick >= 36 {
                    self.state = SantaState::SneakToWindow;
                    self.tick = 0;
                }
            }
            SantaState::SneakToWindow if self.tick >= 40 => {
                self.state = SantaState::WindowExit;
                self.tick = 0;
            }
            SantaState::WindowExit if self.tick >= 24 => {
                self.state = SantaState::SkyRide;
                self.tick = 0;
            }
            SantaState::SkyRide if self.tick >= 95 => {
                self.state = SantaState::Idle;
                self.tick = 0;
                self.countdown = rng.range_inclusive(135, 270);
            }
            _ => {}
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, frame: u32) {
        match self.state {
            SantaState::Idle | SantaState::SkyRide => {}
            SantaState::RoofEnter => {
                // Drops down through the chimney opening & hops beside the fireplace.
                let p = self.tick as f32 / 26.0;
                let sx = CHIMNEY_X + 3 + (p * 12.0) as i32;
                let sy = (4.0 + p * 20.0).min(24.0) as i32;
                draw_santa_sprite(canvas, sx, sy, frame, true, false);
                // Soot puffs in chimney.
                if self.tick % 3 == 0 {
                    canvas.set_depth(CHIMNEY_X + 4, (5 + self.tick as i32 / 2).min(16), 'o', Color::WallTrim, 285.0);
                    canvas.set_depth(CHIMNEY_X + 6, (4 + self.tick as i32 / 3).min(16), '·', Color::White, 285.0);
                }
            }
            SantaState::WalkToTree => {
                let p = self.tick as f32 / 26.0;
                let sx = 18 + (p * 14.0) as i32;
                draw_santa_sprite(canvas, sx, 24, frame, true, false);
            }
            SantaState::PlaceGifts => {
                let wink = self.tick >= 16;
                draw_santa_sprite(canvas, 32, 25, frame, false, wink);
                // Sparkle over newly placed gift!
                if self.tick >= 10 && self.tick <= 28 {
                    let sp = if self.tick % 2 == 0 { '✦' } else { '*' };
                    canvas.set_depth(38, 24, sp, Color::Star, 300.0);
                }
            }
            SantaState::SneakToWindow => {
                // Tiptoes mischievously toward window right above sofa.
                let p = self.tick as f32 / 40.0;
                let sx = 32 + (p * (WIN_X - 28) as f32) as i32;
                let sy = 24 - (p * 10.0) as i32;
                draw_santa_sprite(canvas, sx, sy, frame, false, true);
            }
            SantaState::WindowExit => {
                let p = self.tick as f32 / 24.0;
                let sx = WIN_X + 4 + (p * 10.0) as i32;
                let sy = WIN_Y + 4;
                if sx < WIN_X + 20 {
                    draw_santa_sprite(canvas, sx, sy, frame, false, true);
                }
                // Cheeky "Ho!" puff behind him.
                canvas.text(WIN_X + 1, WIN_Y + 2, "ho!", Color::Star);
            }
        }
    }

    #[cfg(test)]
    pub fn state(&self) -> SantaState {
        self.state
    }
}

/// Compact crisp single-width character-art Santa sprite (5 rows tall).
fn draw_santa_sprite(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    frame: u32,
    with_sack: bool,
    wink: bool,
) {
    let put = |c: &mut Canvas, dx: i32, dy: i32, ch: char, col: Color| {
        c.set_depth(x + dx, y + dy, ch, col, 290.0);
    };
    // Hat + pom-pom.
    put(canvas, 1, 0, '_', Color::Red);
    put(canvas, 2, 0, '▲', Color::Red);
    put(canvas, 3, 0, 'o', Color::White);
    // Face + mischievous wink / beard.
    put(canvas, 1, 1, '(', Color::White);
    put(canvas, 2, 1, if wink { ';' } else { '•' }, Color::WoodLight);
    put(canvas, 3, 1, ')', Color::White);
    // Coat + belt.
    put(canvas, 0, 2, '/', Color::Red);
    put(canvas, 1, 2, '█', Color::Red);
    put(canvas, 2, 2, '■', Color::Gold);
    put(canvas, 3, 2, '█', Color::Red);
    put(canvas, 4, 2, '\\', Color::Red);
    // Toy sack on his back.
    if with_sack {
        put(canvas, -1, 1, '(', Color::WoodLight);
        put(canvas, -1, 2, '▒', Color::WoodLight);
    }
    // Walking boots.
    let step = (frame / 3) % 2 == 0;
    put(canvas, 1, 3, if step { '/' } else { '|' }, Color::WallTrim);
    put(canvas, 3, 3, if step { '|' } else { '\\' }, Color::WallTrim);
}
