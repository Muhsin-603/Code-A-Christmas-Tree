use crate::canvas::{Canvas, Color, HEIGHT, WIDTH};
use crate::rng::Rng;

pub const ROOM_LEFT: i32 = 2;
pub const ROOM_RIGHT: i32 = 93;
pub const CEILING_Y: i32 = 4;
pub const FLOOR_Y: i32 = 29;

pub const CHIMNEY_X: i32 = 10;
pub const CHIMNEY_W: i32 = 10;

pub const WIN_X: i32 = 59;
pub const WIN_Y: i32 = 7;
pub const WIN_W: i32 = 30;
pub const WIN_H: i32 = 10;

pub const TREE_CENTER_X: i32 = 41;

/// Draws the tightly enclosed house, roof, chimney, walls, fireplace, sofa, and night-sky window.
pub fn draw_room(canvas: &mut Canvas, frame: u32, sky_progress: Option<f32>) {
    draw_exterior_snow(canvas, frame);
    draw_roof_and_shell(canvas);
    draw_interior_background(canvas);
    draw_chimney_and_fireplace(canvas, frame);
    draw_window(canvas, frame, sky_progress);
    draw_sofa(canvas);
    draw_floor_and_rug(canvas);
}

fn draw_exterior_snow(canvas: &mut Canvas, frame: u32) {
    let mut rng = Rng::new(0x51A7_C0DE);
    for _ in 0..22 {
        let sx = rng.range(WIDTH as u64) as i32;
        let speed = 1 + (rng.range(2) as u32);
        let sy = ((rng.range(6) as u32 + frame / (4 / speed)) % 5) as i32;
        let ch = if (sx + frame as i32) % 3 == 0 { '*' } else { '.' };
        canvas.set(sx, sy, ch, Color::White);
    }
}

fn draw_roof_and_shell(canvas: &mut Canvas) {
    // Tightly closed pitched roof sloping down to room eaves.
    let roof_rows = [
        (8, 87, "▲"),
        (6, 89, "▒"),
        (4, 91, "▓"),
    ];
    for (i, (left, right, fill)) in roof_rows.iter().enumerate() {
        let y = (i + 1) as i32;
        canvas.set(*left, y, '/', Color::Roof);
        canvas.set(*right, y, '\\', Color::Roof);
        let fch = fill.chars().next().unwrap_or('#');
        for x in (*left + 1)..*right {
            let color = if i == 0 { Color::White } else { Color::Roof };
            canvas.set(x, y, fch, color);
        }
    }
    // Roof ridge cap.
    canvas.hline(CHIMNEY_X + CHIMNEY_W, 0, 87 - (CHIMNEY_X + CHIMNEY_W), '_', Color::White);

    // Chimney stack rising through the roof (tightly connected to fireplace below).
    canvas.draw_box(CHIMNEY_X, 0, CHIMNEY_W, 5, Color::Brick, false);
    canvas.hline(CHIMNEY_X, 0, CHIMNEY_W, '═', Color::BrickDark);
    for y in 1..4 {
        for x in (CHIMNEY_X + 1)..(CHIMNEY_X + CHIMNEY_W - 1) {
            let ch = if (x + y) % 2 == 0 { '▓' } else { '░' };
            canvas.set(x, y, ch, Color::Brick);
        }
    }
    // Little puffs of chimney smoke above the roof.
    canvas.text(CHIMNEY_X + 3, 0, "~o~", Color::White);

    // Main outer room shell (double-line border sealing ceiling, walls, and bottom).
    canvas.draw_box(
        ROOM_LEFT,
        CEILING_Y,
        ROOM_RIGHT - ROOM_LEFT + 1,
        (HEIGHT as i32) - CEILING_Y,
        Color::WallTrim,
        true,
    );

    // Re-open the chimney flue notch in the ceiling border cleanly.
    canvas.set(CHIMNEY_X, CEILING_Y, '╦', Color::WallTrim);
    canvas.set(CHIMNEY_X + CHIMNEY_W - 1, CEILING_Y, '╦', Color::WallTrim);
    for x in (CHIMNEY_X + 1)..(CHIMNEY_X + CHIMNEY_W - 1) {
        canvas.set(x, CEILING_Y, ' ', Color::Bg);
    }

    // Solid interior baseboard separator between wall and floor rug area.
    canvas.set(ROOM_LEFT, FLOOR_Y, '╠', Color::WallTrim);
    canvas.set(ROOM_RIGHT, FLOOR_Y, '╣', Color::WallTrim);
    canvas.hline(ROOM_LEFT + 1, FLOOR_Y, ROOM_RIGHT - ROOM_LEFT - 1, '═', Color::Wood);
}

fn draw_interior_background(canvas: &mut Canvas) {
    // Subtle vertical wainscoting texture on interior walls.
    for y in (CEILING_Y + 1)..FLOOR_Y {
        for x in (ROOM_LEFT + 1)..ROOM_RIGHT {
            let ch = if y >= 22 && x % 4 == 0 { '│' } else { ' ' };
            canvas.set(x, y, ch, Color::Wall);
        }
    }

    // Festive garland strung along the ceiling beam.
    let mut gx = ROOM_LEFT + 2;
    while gx < ROOM_RIGHT - 2 {
        let col = match (gx / 2) % 4 {
            0 => Color::PineMid,
            1 => Color::Red,
            2 => Color::Gold,
            _ => Color::PineBright,
        };
        let ch = if (gx / 2) % 2 == 0 { 'v' } else { '*' };
        if gx < CHIMNEY_X || gx >= CHIMNEY_X + CHIMNEY_W {
            canvas.set(gx, CEILING_Y + 1, ch, col);
        }
        gx += 2;
    }
}

fn draw_chimney_and_fireplace(canvas: &mut Canvas, frame: u32) {
    // Upper brick chimney breast connecting flue down to mantle.
    for y in (CEILING_Y + 1)..17 {
        canvas.set(CHIMNEY_X, y, '║', Color::BrickDark);
        canvas.set(CHIMNEY_X + CHIMNEY_W - 1, y, '║', Color::BrickDark);
        for x in (CHIMNEY_X + 1)..(CHIMNEY_X + CHIMNEY_W - 1) {
            let ch = if y % 2 == 0 {
                if (x - CHIMNEY_X) % 3 == 0 { '|' } else { '▒' }
            } else {
                if (x - CHIMNEY_X + 1) % 3 == 0 { '|' } else { '▓' }
            };
            canvas.set(x, y, ch, Color::Brick);
        }
    }

    // Decorative wreath hanging on chimney breast.
    canvas.text(CHIMNEY_X + 3, 9, ",^.", Color::PineBright);
    canvas.text(CHIMNEY_X + 2, 10, "(   )", Color::PineMid);
    canvas.text(CHIMNEY_X + 3, 11, "`*'", Color::Red);
    canvas.set(CHIMNEY_X + 4, 9, 'o', Color::Red);

    // Mantle shelf.
    let fp_x = 5;
    let fp_w = 20;
    canvas.draw_box(fp_x - 1, 17, fp_w + 2, 2, Color::WoodLight, true);
    canvas.hline(fp_x, 17, fp_w, '═', Color::WoodLight);
    canvas.hline(fp_x, 18, fp_w, '▀', Color::Wood);

    // Brick fireplace surround.
    let body_y = 19;
    let body_h = FLOOR_Y - body_y;
    canvas.draw_box(fp_x, body_y, fp_w, body_h + 1, Color::BrickDark, true);
    for y in (body_y + 1)..FLOOR_Y {
        for x in (fp_x + 1)..(fp_x + fp_w - 1) {
            let brick_ch = if (x + y * 2) % 3 == 0 { '░' } else { '▒' };
            canvas.set(x, y, brick_ch, Color::Brick);
        }
    }

    // Hanging stockings draped neatly over the mantle front.
    let stockings = [(fp_x + 2, Color::Red), (fp_x + 9, Color::PineBright), (fp_x + 16, Color::Red)];
    for (sx, scol) in stockings {
        canvas.set(sx, 18, '▓', Color::White);
        canvas.set(sx, 19, '█', scol);
        canvas.set(sx, 20, '█', scol);
        canvas.set(sx + 1, 20, '▄', scol);
    }

    // Dark firebox opening.
    let box_x = fp_x + 3;
    let box_y = body_y + 2;
    let box_w = fp_w - 6;
    let box_h = body_h - 2;
    canvas.draw_box(box_x, box_y, box_w, box_h + 1, Color::BrickDark, false);
    canvas.fill_rect(box_x + 1, box_y + 1, box_w - 2, box_h - 1, ' ', Color::Bg);

    // Burning logs at bottom of firebox.
    let log_y = FLOOR_Y - 1;
    canvas.text(box_x + 2, log_y, "═▄██▄██▄═", Color::Wood);
    canvas.text(box_x + 3, log_y, "▀▓▀▓▀", Color::Ember);

    // Animated roaring fire flames!
    let fire_w = box_w - 4;
    let fire_x = box_x + 2;
    let mut rng = Rng::new(0xF1AE_0000 ^ (frame as u64).wrapping_mul(2654435761));
    for dx in 0..fire_w {
        let dist_from_center = (dx - fire_w / 2).abs();
        let base_h = (5 - dist_from_center / 2).max(1) as u32;
        let flicker = rng.range(3) as u32;
        let flame_h = (base_h + flicker).min((box_h - 2) as u32) as i32;

        for dy in 0..flame_h {
            let y = log_y - 1 - dy;
            if y <= box_y {
                break;
            }
            let (ch, color) = if dy == 0 && dist_from_center <= 2 {
                ('█', Color::FireCore)
            } else if dy <= 1 {
                (if rng.range(2) == 0 { '▓' } else { '▲' }, Color::FireMid)
            } else if dy == flame_h - 1 {
                (if rng.range(2) == 0 { '^' } else { '`' }, Color::FireOuter)
            } else {
                (if rng.range(2) == 0 { '▒' } else { '♦' }, Color::FireOuter)
            };
            canvas.set(fire_x + dx, y, ch, color);
        }
    }

    // Floating sparks / embers inside firebox.
    for _ in 0..4 {
        let ex = fire_x + rng.range(fire_w as u64) as i32;
        let ey = box_y + 1 + rng.range(3) as i32;
        let ch = if rng.range(2) == 0 { '.' } else { '·' };
        canvas.set(ex, ey, ch, Color::Ember);
    }

    // Hearthstone slab sealing fireplace onto the floor.
    canvas.hline(fp_x - 1, FLOOR_Y, fp_w + 2, '▀', Color::BrickDark);
    canvas.hline(fp_x, FLOOR_Y, fp_w, '▄', Color::Brick);
    // Warm firelight glow reflected on hearth floor.
    let glow_ch = if frame % 4 < 2 { '░' } else { '·' };
    canvas.hline(fp_x + 4, FLOOR_Y + 1, fp_w - 8, glow_ch, Color::Ember);
}

fn draw_window(canvas: &mut Canvas, frame: u32, sky_progress: Option<f32>) {
    // Deep night sky interior.
    canvas.fill_rect(WIN_X + 1, WIN_Y + 1, WIN_W - 2, WIN_H - 2, ' ', Color::Bg);

    // Distant snowy hills & tiny pines at bottom of window.
    let hill_y = WIN_Y + WIN_H - 2;
    canvas.hline(WIN_X + 1, hill_y, WIN_W - 2, '▄', Color::White);
    canvas.text(WIN_X + 3, hill_y - 1, "^", Color::PineDeep);
    canvas.text(WIN_X + 6, hill_y - 1, "^", Color::PineDeep);
    canvas.text(WIN_X + 22, hill_y - 1, "^", Color::PineDeep);
    canvas.text(WIN_X + 25, hill_y - 1, "^", Color::PineDeep);

    // Crescent moon.
    canvas.text(WIN_X + WIN_W - 6, WIN_Y + 2, "▄█", Color::Star);
    canvas.text(WIN_X + WIN_W - 5, WIN_Y + 3, "▀", Color::Star);

    // Twinkling stars.
    let stars = [
        (3, 1), (8, 2), (13, 1), (18, 3), (21, 1), (5, 4), (11, 3), (16, 2), (24, 5),
    ];
    for (i, (sx, sy)) in stars.iter().enumerate() {
        let twinkle = (frame / 6 + i as u32) % 3 == 0;
        let ch = if twinkle { '+' } else { '.' };
        let col = if twinkle { Color::Star } else { Color::Sky };
        canvas.set(WIN_X + sx, WIN_Y + sy, ch, col);
    }

    // Falling snow outside window.
    let mut rng = Rng::new(0x5A0F_9999);
    for _ in 0..10 {
        let fx = 1 + rng.range((WIN_W - 2) as u64) as i32;
        let fy = 1 + ((rng.range((WIN_H - 2) as u64) as u32 + frame / 3) % ((WIN_H - 2) as u32)) as i32;
        canvas.set(WIN_X + fx, WIN_Y + fy, '*', Color::White);
    }

    // Santa's sleigh + reindeer flying through the night sky!
    if let Some(p) = sky_progress {
        let sleigh_x = WIN_X - 18 + (p * (WIN_W as f32 + 24.0)) as i32;
        let sleigh_y = WIN_Y + 3 + ((p * std::f32::consts::PI * 2.0).sin() * 1.1) as i32;
        // Draw clipped to window interior.
        let clip_text = |c: &mut Canvas, tx: i32, ty: i32, s: &str, col: Color| {
            for (i, ch) in s.chars().enumerate() {
                let px = tx + i as i32;
                if px > WIN_X && px < WIN_X + WIN_W - 1 && ty > WIN_Y && ty < WIN_Y + WIN_H - 1 {
                    c.set(px, ty, ch, col);
                }
            }
        };
        let gallop = if (frame / 2) % 2 == 0 { "/\\" } else { "||" };
        // Sleigh with Santa silhouette + sparkle trail.
        clip_text(canvas, sleigh_x - 3, sleigh_y + 1, "·*·", Color::Gold);
        clip_text(canvas, sleigh_x, sleigh_y, "o>", Color::Red);
        clip_text(canvas, sleigh_x - 1, sleigh_y + 1, "\\__/", Color::Gold);
        clip_text(canvas, sleigh_x + 3, sleigh_y + 1, "──", Color::WoodLight);
        // 3 reindeer + Rudolph with glowing red nose!
        clip_text(canvas, sleigh_x + 5, sleigh_y, "Y Y", Color::WoodLight);
        clip_text(canvas, sleigh_x + 5, sleigh_y + 1, gallop, Color::WoodLight);
        clip_text(canvas, sleigh_x + 9, sleigh_y, "Y Y", Color::WoodLight);
        clip_text(canvas, sleigh_x + 9, sleigh_y + 1, gallop, Color::WoodLight);
        clip_text(canvas, sleigh_x + 13, sleigh_y, "Y*", Color::WoodLight);
        clip_text(canvas, sleigh_x + 14, sleigh_y, "●", Color::Red);
    }

    // Window frame & mullions (drawn over sky so sleigh passes behind glass!).
    canvas.draw_box(WIN_X, WIN_Y, WIN_W, WIN_H, Color::WoodLight, true);
    let mid_x = WIN_X + WIN_W / 2;
    let mid_y = WIN_Y + WIN_H / 2;
    for y in (WIN_Y + 1)..(WIN_Y + WIN_H - 1) {
        canvas.set(mid_x, y, '│', Color::WoodLight);
    }
    canvas.hline(WIN_X + 1, mid_y, WIN_W - 2, '─', Color::WoodLight);
    canvas.set(mid_x, mid_y, '┼', Color::WoodLight);
    canvas.set(mid_x, WIN_Y, '╤', Color::WoodLight);
    canvas.set(mid_x, WIN_Y + WIN_H - 1, '╧', Color::WoodLight);
    canvas.set(WIN_X, mid_y, '╟', Color::WoodLight);
    canvas.set(WIN_X + WIN_W - 1, mid_y, '╢', Color::WoodLight);

    // Side curtains tightly framing the window.
    for y in WIN_Y..(WIN_Y + WIN_H) {
        canvas.set(WIN_X - 2, y, '█', Color::Curtain);
        canvas.set(WIN_X - 1, y, '▓', Color::Curtain);
        canvas.set(WIN_X + WIN_W, y, '▓', Color::Curtain);
        canvas.set(WIN_X + WIN_W + 1, y, '█', Color::Curtain);
    }
    // Curtain rod.
    canvas.hline(WIN_X - 3, WIN_Y - 1, WIN_W + 6, '═', Color::Gold);
    canvas.set(WIN_X - 3, WIN_Y - 1, '●', Color::Gold);
    canvas.set(WIN_X + WIN_W + 2, WIN_Y - 1, '●', Color::Gold);

    // Wooden windowsill.
    canvas.hline(WIN_X - 2, WIN_Y + WIN_H, WIN_W + 4, '▀', Color::WoodLight);
}

fn draw_sofa(canvas: &mut Canvas) {
    let sx = 60;
    let sy = 22;
    let sw = 29;
    let sh = 7; // rows 22..=28, legs on 28 meeting floor line 29.

    // Solid outer backrest frame.
    canvas.draw_box(sx, sy, sw, sh, Color::SofaTrim, true);
    canvas.fill_rect(sx + 1, sy + 1, sw - 2, 2, '▒', Color::Sofa);

    // Tufted backrest buttons.
    for bx in [sx + 6, sx + 14, sx + 22] {
        canvas.set(bx, sy + 1, '·', Color::SofaTrim);
    }

    // Thick armrests.
    canvas.fill_rect(sx, sy + 2, 3, 4, '▓', Color::SofaTrim);
    canvas.fill_rect(sx + sw - 3, sy + 2, 3, 4, '▓', Color::SofaTrim);
    canvas.hline(sx, sy + 2, 3, '═', Color::SofaTrim);
    canvas.hline(sx + sw - 3, sy + 2, 3, '═', Color::SofaTrim);

    // Throw pillows nestled inside arms.
    canvas.draw_box(sx + 3, sy + 1, 5, 3, Color::Gold, false);
    canvas.fill_rect(sx + 4, sy + 2, 3, 1, '░', Color::Gold);
    canvas.draw_box(sx + sw - 8, sy + 1, 5, 3, Color::Red, false);
    canvas.fill_rect(sx + sw - 7, sy + 2, 3, 1, '░', Color::Red);

    // Three plush seat cushions fitting tightly between armrests (inner width = 23).
    let cush_y = sy + 4;
    canvas.hline(sx + 3, cush_y - 1, sw - 6, '─', Color::SofaTrim);
    for c in 0..3 {
        let cx = sx + 3 + c * 8;
        canvas.fill_rect(cx, cush_y, 7, 2, '█', Color::Sofa);
        if c < 2 {
            canvas.set(cx + 7, cush_y, '│', Color::SofaTrim);
            canvas.set(cx + 7, cush_y + 1, '│', Color::SofaTrim);
        }
    }

    // Cozy folded festive blanket draped over right armrest, keeping right frame intact.
    canvas.text(sx + sw - 3, sy + 2, "▓▓", Color::Red);
    canvas.text(sx + sw - 3, sy + 3, "▒▒", Color::White);
    canvas.text(sx + sw - 3, sy + 4, "▓▓", Color::Red);
    for dy in 1..(sh - 1) {
        canvas.set(sx + sw - 1, sy + dy, '║', Color::SofaTrim);
    }

    // Solid bottom skirt & wooden legs resting tightly on floor.
    canvas.hline(sx + 1, sy + sh - 1, sw - 2, '═', Color::SofaTrim);
    canvas.text(sx + 1, sy + sh - 1, "██", Color::Wood);
    canvas.text(sx + sw - 3, sy + sh - 1, "██", Color::Wood);
}

fn draw_floor_and_rug(canvas: &mut Canvas) {
    // Wooden floorboards in rows 30..=32.
    for y in (FLOOR_Y + 1)..(HEIGHT as i32 - 1) {
        for x in (ROOM_LEFT + 1)..ROOM_RIGHT {
            let ch = if (x + y * 7) % 11 == 0 { '│' } else { '·' };
            canvas.set(x, y, ch, Color::Floor);
        }
    }

    // Woven festive rug centered beneath the tree and hearth.
    let rx = 25;
    let rw = 33;
    canvas.draw_box(rx, FLOOR_Y + 1, rw, 2, Color::Rug, false);
    canvas.hline(rx + 1, FLOOR_Y + 1, rw - 2, '▒', Color::Rug);
    canvas.hline(rx + 1, FLOOR_Y + 2, rw - 2, '░', Color::Gold);
}
