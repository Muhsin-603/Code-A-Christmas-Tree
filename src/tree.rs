use std::f32::consts::PI;

use crate::canvas::{Canvas, Color};
use crate::room::TREE_CENTER_X;

const TREE_TOP_Y: i32 = 9;
const TREE_ROWS: i32 = 16; // rows 9..=24

/// Draws the 3D rotating Christmas tree with spiral garland, ornaments, tiny bells, and shining star.
pub fn draw_tree(canvas: &mut Canvas, frame: u32, angle: f32) {
    draw_trunk_and_stand(canvas);
    draw_3d_foliage(canvas, frame, angle);
    draw_shining_star(canvas, frame);
}

fn draw_trunk_and_stand(canvas: &mut Canvas) {
    let cx = TREE_CENTER_X;
    for y in 25..=27 {
        canvas.text(cx - 1, y, "║█║", Color::Wood);
    }
    // Tightly seated wooden tree stand on the floor line.
    canvas.text(cx - 3, 28, "┌─┴─┴─┐", Color::WoodLight);
}

fn draw_3d_foliage(canvas: &mut Canvas, frame: u32, angle: f32) {
    let cx = TREE_CENTER_X as f32;

    for row in 0..TREE_ROWS {
        let t = row as f32 / (TREE_ROWS - 1) as f32;
        // Tiered pine bough silhouette for natural evergreen profile.
        let tier_wave = 1.0 + 0.16 * ((row % 4) as f32 - 1.5) * 0.55;
        let radius = (1.3 + t * 11.8) * tier_wave;
        let y = TREE_TOP_Y + row;

        // Sample around the 3D cone ring so front and back overlap cleanly with z-buffering.
        let samples = (radius * 7.5).max(16.0) as usize;
        for s in 0..samples {
            let theta = (s as f32 / samples as f32) * 2.0 * PI + angle;
            let x3 = theta.cos() * radius;
            let z3 = theta.sin(); // [-1, 1], +1 faces viewer.

            // Cull deep back-faces to keep rendering snappy.
            if z3 < -0.25 {
                continue;
            }

            let sx = (cx + x3).round() as i32;
            let depth = 200.0 + z3 * 10.0;

            // Spiral tinsel garland wrapping smoothly around the rotating cone.
            let spiral_phase = (row as f32 * 0.55) - (theta - angle) * 1.1;
            let on_garland = (spiral_phase.sin()).abs() < 0.12 && row > 0 && row < TREE_ROWS - 1;

            // Pine needle shading driven by 3D normal (z depth + subtle top light).
            let (ch, color) = if on_garland {
                let gch = if ((frame / 4) as i32 + row + s as i32) % 3 == 0 { '*' } else { '~' };
                (gch, if z3 > 0.3 { Color::Gold } else { Color::WoodLight })
            } else if z3 > 0.58 {
                let nch = match (row + s as i32) % 4 {
                    0 => '^',
                    1 => '/',
                    2 => '\\',
                    _ => '▓',
                };
                (nch, Color::PineBright)
            } else if z3 > 0.08 {
                let nch = if (row + s as i32) % 2 == 0 { '^' } else { '▒' };
                (nch, Color::PineMid)
            } else {
                ('░', Color::PineDeep)
            };

            canvas.set_depth(sx, y, ch, color, depth);
        }

        // Ornaments rotating in 3D space around each bough.
        let ornament_count = 1 + (row / 3) as usize;
        for i in 0..ornament_count {
            let phase = (i as f32 / ornament_count as f32) * 2.0 * PI
                + row as f32 * 1.37
                + angle;
            let z3 = phase.sin();
            if z3 <= 0.1 {
                continue;
            }
            let ox = (cx + phase.cos() * (radius + 0.25)).round() as i32;
            let depth = 212.0 + z3 * 10.0;
            let twinkle = (frame / 5 + row as u32 + i as u32) % 4 == 0;
            let ch = if twinkle { '●' } else { 'o' };
            let col = match (row as usize + i) % 5 {
                0 => Color::Red,
                1 => Color::Gold,
                2 => Color::Cyan,
                3 => Color::Magenta,
                _ => Color::Blue,
            };
            canvas.set_depth(ox, y, ch, col, depth);
        }

        // Tiny swinging golden bells scattered across the 3D tree!
        if row >= 3 && row % 3 == 1 && row < TREE_ROWS - 1 {
            let bell_count = 2 + (row / 6) as usize;
            for b in 0..bell_count {
                let sway = ((frame as f32 * 0.22 + b as f32 * 1.7).sin()) * 0.08;
                let phase = (b as f32 / bell_count as f32) * 2.0 * PI
                    + row as f32 * 0.91
                    + angle
                    + sway;
                let z3 = phase.sin();
                if z3 <= 0.18 {
                    continue;
                }
                let bx = (cx + phase.cos() * (radius + 0.35)).round() as i32;
                let depth = 218.0 + z3 * 10.0;
                // Crisp single-width bell glyph + tiny clapper dot below.
                let bell_ch = if (frame / 4 + b as u32) % 2 == 0 { 'Ω' } else { '∩' };
                let clapper_col = if (frame / 3 + b as u32) % 2 == 0 {
                    Color::Star
                } else {
                    Color::Gold
                };
                canvas.set_depth(bx, y, bell_ch, Color::Gold, depth);
                canvas.set_depth(bx, y + 1, '·', clapper_col, depth - 0.1);
            }
        }
    }
}

fn draw_shining_star(canvas: &mut Canvas, frame: u32) {
    let cx = TREE_CENTER_X;
    let cy = TREE_TOP_Y - 1; // row 8 sits directly atop foliage row 9.
    let pulse = (frame / 3) % 3;

    // Radiating shimmer rays.
    let ray_col = if pulse == 0 { Color::Star } else { Color::StarGlow };
    canvas.set_depth(cx, cy - 2, '|', ray_col, 240.0);
    canvas.set_depth(cx - 2, cy, '-', ray_col, 240.0);
    canvas.set_depth(cx + 2, cy, '-', ray_col, 240.0);

    if pulse != 2 {
        canvas.set_depth(cx - 1, cy - 1, '\\', ray_col, 240.0);
        canvas.set_depth(cx + 1, cy - 1, '/', ray_col, 240.0);
        canvas.set_depth(cx - 1, cy + 1, '/', ray_col, 240.0);
        canvas.set_depth(cx + 1, cy + 1, '\\', ray_col, 240.0);
    }
    if pulse == 0 {
        canvas.set_depth(cx - 3, cy, '·', Color::StarGlow, 240.0);
        canvas.set_depth(cx + 3, cy, '·', Color::StarGlow, 240.0);
        canvas.set_depth(cx, cy - 3, '✦', Color::StarGlow, 240.0);
    }

    // Bright central shining star crown.
    canvas.set_depth(cx, cy - 1, '▲', Color::Star, 245.0);
    canvas.set_depth(cx - 1, cy, '◀', Color::Star, 245.0);
    canvas.set_depth(cx, cy, '★', Color::White, 250.0);
    canvas.set_depth(cx + 1, cy, '▶', Color::Star, 245.0);
}
