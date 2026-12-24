pub mod canvas;
pub mod gifts;
pub mod rng;
pub mod room;
pub mod santa;
pub mod tree;

use std::sync::Mutex;

use canvas::{Canvas, HEIGHT, WIDTH};
use gifts::GiftManager;
use rng::Rng;
use santa::Santa;

pub struct Scene {
    canvas: Canvas,
    html_buf: String,
    rng: Rng,
    gifts: GiftManager,
    santa: Santa,
    frame: u32,
    angle: f32,
    paused: bool,
}

impl Scene {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let gifts = GiftManager::new(&mut rng);
        let santa = Santa::new(&mut rng);
        let mut scene = Self {
            canvas: Canvas::new(WIDTH, HEIGHT),
            html_buf: String::with_capacity(WIDTH * HEIGHT * 5),
            rng,
            gifts,
            santa,
            frame: 0,
            angle: 0.0,
            paused: false,
        };
        scene.render();
        scene
    }

    pub fn tick(&mut self) {
        if self.paused {
            return;
        }
        self.frame = self.frame.wrapping_add(1);
        self.angle += 0.14;
        self.santa.update(&mut self.gifts, &mut self.rng);
        self.gifts.update();
        self.render();
    }

    pub fn handle_click(&mut self, col: i32, row: i32) -> bool {
        let opened = self.gifts.handle_click(col, row, &mut self.rng);
        if opened {
            self.render();
        }
        opened
    }

    pub fn toggle_pause(&mut self) -> bool {
        self.paused = !self.paused;
        self.paused
    }

    pub fn trigger_santa(&mut self) {
        self.santa.trigger_now();
        self.render();
    }

    pub fn render(&mut self) {
        self.canvas.clear();
        room::draw_room(&mut self.canvas, self.frame, self.santa.sky_progress());
        tree::draw_tree(&mut self.canvas, self.frame, self.angle);
        self.gifts.draw(&mut self.canvas, self.frame);
        self.santa.draw(&mut self.canvas, self.frame);
        self.canvas.render_html(&mut self.html_buf);
    }

    pub fn html(&self) -> &str {
        &self.html_buf
    }

    pub fn status(&self) -> &str {
        if self.paused {
            "Paused — press Resume to continue."
        } else {
            self.santa.status_label()
        }
    }
}

static SCENE: Mutex<Option<Scene>> = Mutex::new(None);

fn with_scene<R>(f: impl FnOnce(&mut Scene) -> R) -> R {
    let mut guard = SCENE.lock().unwrap_or_else(|e| e.into_inner());
    let scene = guard.get_or_insert_with(|| Scene::new(0xC0DE_2026));
    f(scene)
}

#[no_mangle]
pub extern "C" fn init(seed: u32) {
    let mut guard = SCENE.lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(Scene::new(seed as u64 ^ 0x2026_1225));
}

#[no_mangle]
pub extern "C" fn tick() {
    with_scene(|s| s.tick());
}

#[no_mangle]
pub extern "C" fn handle_click(col: i32, row: i32) -> i32 {
    with_scene(|s| i32::from(s.handle_click(col, row)))
}

#[no_mangle]
pub extern "C" fn toggle_pause() -> i32 {
    with_scene(|s| i32::from(s.toggle_pause()))
}

#[no_mangle]
pub extern "C" fn trigger_santa() {
    with_scene(|s| s.trigger_santa());
}

#[no_mangle]
pub extern "C" fn frame_ptr() -> *const u8 {
    with_scene(|s| s.html_buf.as_ptr())
}

#[no_mangle]
pub extern "C" fn frame_len() -> usize {
    with_scene(|s| s.html_buf.len())
}

#[no_mangle]
pub extern "C" fn status_ptr() -> *const u8 {
    with_scene(|s| s.status().as_ptr())
}

#[no_mangle]
pub extern "C" fn status_len() -> usize {
    with_scene(|s| s.status().len())
}

#[no_mangle]
pub extern "C" fn width() -> usize {
    WIDTH
}

#[no_mangle]
pub extern "C" fn height() -> usize {
    HEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;
    use santa::SantaState;

    #[test]
    fn room_shell_is_tightly_closed() {
        let scene = Scene::new(42);
        // Check double-line corners and side walls closing the room completely.
        assert_eq!(scene.canvas.cell_char(room::ROOM_LEFT as usize, room::CEILING_Y as usize), '╔');
        assert_eq!(scene.canvas.cell_char(room::ROOM_RIGHT as usize, room::CEILING_Y as usize), '╗');
        assert_eq!(scene.canvas.cell_char(room::ROOM_LEFT as usize, HEIGHT - 1), '╚');
        assert_eq!(scene.canvas.cell_char(room::ROOM_RIGHT as usize, HEIGHT - 1), '╝');
        for y in (room::CEILING_Y as usize + 1)..(HEIGHT - 1) {
            if y == room::FLOOR_Y as usize {
                assert_eq!(scene.canvas.cell_char(room::ROOM_LEFT as usize, y), '╠');
                assert_eq!(scene.canvas.cell_char(room::ROOM_RIGHT as usize, y), '╣');
            } else {
                assert_eq!(scene.canvas.cell_char(room::ROOM_LEFT as usize, y), '║');
                assert_eq!(scene.canvas.cell_char(room::ROOM_RIGHT as usize, y), '║');
            }
        }
        assert!(scene.html().contains("★"));
        assert!(scene.html().contains("Ω") || scene.html().contains("∩"));
    }

    #[test]
    fn tree_rotates_and_changes_frame() {
        let mut scene = Scene::new(7);
        let first = scene.html().to_string();
        for _ in 0..5 {
            scene.tick();
        }
        assert_ne!(first, scene.html());
    }

    #[test]
    fn clicking_gift_opens_and_spawns_popper_particles() {
        let mut scene = Scene::new(99);
        assert!(!scene.gifts.is_open(0));
        // Gift 0 sits at (28, 26, 5, 3).
        assert!(scene.handle_click(30, 27));
        assert!(scene.gifts.is_open(0));
        let before = scene.html().to_string();
        scene.tick();
        assert_ne!(before, scene.html());
    }

    #[test]
    fn santa_completes_full_chimney_to_night_sky_cycle() {
        let mut scene = Scene::new(123);
        let initial_gifts = scene.gifts.len();
        scene.trigger_santa();
        assert_eq!(scene.santa.state(), SantaState::RoofEnter);

        let mut saw_sky = false;
        for _ in 0..260 {
            scene.tick();
            if scene.santa.state() == SantaState::SkyRide {
                saw_sky = true;
                assert!(scene.santa.sky_progress().is_some());
            }
        }
        assert!(saw_sky, "Santa must fly across the night sky");
        assert!(scene.gifts.len() > initial_gifts, "Santa must place new gifts");
        assert_eq!(scene.santa.state(), SantaState::Idle);
    }
}
