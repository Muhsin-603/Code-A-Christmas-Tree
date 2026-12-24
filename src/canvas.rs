use std::fmt::Write;

pub const WIDTH: usize = 96;
pub const HEIGHT: usize = 34;

/// Palette indices mapped to CSS classes `.c0`..`.c26` in `style.css`.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    Bg = 0,
    Wall = 1,
    WallTrim = 2,
    Roof = 3,
    Floor = 4,
    Rug = 5,
    Brick = 6,
    BrickDark = 7,
    Wood = 8,
    WoodLight = 9,
    FireCore = 10,
    FireMid = 11,
    FireOuter = 12,
    Ember = 13,
    PineDeep = 14,
    PineMid = 15,
    PineBright = 16,
    Star = 17,
    StarGlow = 18,
    Gold = 19,
    Red = 20,
    Blue = 21,
    Cyan = 22,
    Magenta = 23,
    White = 24,
    Sky = 25,
    Sofa = 26,
    SofaTrim = 27,
    Curtain = 28,
}

#[derive(Clone, Copy)]
struct Cell {
    ch: char,
    color: u8,
    depth: f32,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            color: Color::Bg as u8,
            depth: f32::NEG_INFINITY,
        }
    }
}

/// Fixed-size character framebuffer with depth buffering and fast RLE HTML output.
pub struct Canvas {
    cells: Vec<Cell>,
    pub width: usize,
    pub height: usize,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            cells: vec![Cell::default(); width * height],
            width,
            height,
        }
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            *cell = Cell::default();
        }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, ch: char, color: Color) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as usize, y as usize);
        if ux >= self.width || uy >= self.height {
            return;
        }
        self.cells[uy * self.width + ux] = Cell {
            ch,
            color: color as u8,
            depth: 100.0,
        };
    }

    /// Depth-tested write for 3D elements (higher `depth` is closer to viewer).
    #[inline]
    pub fn set_depth(&mut self, x: i32, y: i32, ch: char, color: Color, depth: f32) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as usize, y as usize);
        if ux >= self.width || uy >= self.height {
            return;
        }
        let cell = &mut self.cells[uy * self.width + ux];
        if depth >= cell.depth {
            *cell = Cell {
                ch,
                color: color as u8,
                depth,
            };
        }
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, color: Color) {
        for (i, ch) in s.chars().enumerate() {
            self.set(x + i as i32, y, ch, color);
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, ch: char, color: Color) {
        for dy in 0..h {
            for dx in 0..w {
                self.set(x + dx, y + dy, ch, color);
            }
        }
    }

    pub fn hline(&mut self, x: i32, y: i32, len: i32, ch: char, color: Color) {
        for dx in 0..len {
            self.set(x + dx, y, ch, color);
        }
    }

    pub fn draw_box(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color, double: bool) {
        if w < 2 || h < 2 {
            return;
        }
        let (tl, tr, bl, br, hz, vt) = if double {
            ('╔', '╗', '╚', '╝', '═', '║')
        } else {
            ('┌', '┐', '└', '┘', '─', '│')
        };
        self.set(x, y, tl, color);
        self.set(x + w - 1, y, tr, color);
        self.set(x, y + h - 1, bl, color);
        self.set(x + w - 1, y + h - 1, br, color);
        for dx in 1..w - 1 {
            self.set(x + dx, y, hz, color);
            self.set(x + dx, y + h - 1, hz, color);
        }
        for dy in 1..h - 1 {
            self.set(x, y + dy, vt, color);
            self.set(x + w - 1, y + dy, vt, color);
        }
    }

    /// Run-length-encoded HTML serializer using short CSS class names `.cN`.
    pub fn render_html(&self, out: &mut String) {
        out.clear();
        for y in 0..self.height {
            let row_start = y * self.width;
            let mut x = 0;
            while x < self.width {
                let color = self.cells[row_start + x].color;
                let mut end = x + 1;
                while end < self.width && self.cells[row_start + end].color == color {
                    end += 1;
                }
                let _ = write!(out, "<i class=c{}>", color);
                for i in x..end {
                    let ch = self.cells[row_start + i].ch;
                    match ch {
                        '<' => out.push_str("&lt;"),
                        '>' => out.push_str("&gt;"),
                        '&' => out.push_str("&amp;"),
                        _ => out.push(ch),
                    }
                }
                out.push_str("</i>");
                x = end;
            }
            if y + 1 < self.height {
                out.push('\n');
            }
        }
    }

    #[cfg(test)]
    pub fn cell_char(&self, x: usize, y: usize) -> char {
        self.cells[y * self.width + x].ch
    }
}
