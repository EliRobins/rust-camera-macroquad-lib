use macroquad::prelude::*;

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug)]
pub struct Keybinds {
    pub move_center: Option<MouseButton>,
    pub recenter: Option<KeyCode>,
}

impl Keybinds {
    pub fn new(move_center: MouseButton, recenter: KeyCode) -> Self {
        Self {
            move_center: Some(move_center),
            recenter: Some(recenter)
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Camera {
    pub center: (f64, f64),
    pub zoom: f64
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            center: <(f64, f64)>::default(),
            zoom: 2f64 * Self::DEFAULT_ZOOM_LEVEL / screen_height() as f64,
        }
    }
}

pub fn into_vec2((x, y): (f64, f64)) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

pub fn from_vec2(v: Vec2) -> (f64, f64) {
    (f64::from(v.x), f64::from(v.y))
}

pub fn screen_dimensions() -> Vec2 {
    Vec2::new(screen_width() / 2f32, screen_height() / 2f32)
}

#[derive(Copy, Clone, Hash, PartialEq, Eq, Debug, Default)]
pub struct Action(pub u8);

impl Action {
    pub const NONE: u8 = 0x00;
    pub const MOVE_CENTER: u8 = 0x01;
    pub const CHANGE_ZOOM: u8 = 0x02;
}

impl Camera {
    pub const ZOOM_FACTOR: f64 = 1.1;
    pub const DEFAULT_ZOOM_LEVEL: f64 = 5.0;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn camera_coords(&self, coords: &(f64, f64)) -> Vec2 {
        let difference = (coords.0 - self.center.0, coords.1 - self.center.1);
        into_vec2((difference.0 / self.zoom, -difference.1 / self.zoom)) + screen_dimensions()
    }

    pub fn graph_coords(&self, coords: &Vec2) -> (f64, f64) {
        let difference = from_vec2(*coords - screen_dimensions());
        (self.center.0 + difference.0 * self.zoom, self.center.1 - difference.1 * self.zoom)
    }

    pub fn process_input(&mut self, keybinds: &Keybinds) -> Action {
        let mut action = Action::NONE;

        if let Some(move_center) = keybinds.move_center && is_mouse_button_down(move_center) {
            let mouse_delta = from_vec2(mouse_delta_position());
            let screen_dimensions = from_vec2(screen_dimensions());
            self.center.0 += mouse_delta.0 * screen_dimensions.0 * self.zoom;
            self.center.1 -= mouse_delta.1 * screen_dimensions.1 * self.zoom;
            action |= Action::MOVE_CENTER;
        }

        let mouse_scroll = mouse_wheel().1;
        if mouse_scroll != 0f32 {
            let mouse_pos = self.graph_coords(&Vec2::from(mouse_position()));
            let diff = (self.center.0 - mouse_pos.0, self.center.1 - mouse_pos.1);
            if mouse_scroll > 0f32 {
                self.zoom /= Camera::ZOOM_FACTOR;
                self.center = (mouse_pos.0 + diff.0 / Self::ZOOM_FACTOR, mouse_pos.1 + diff.1 / Self::ZOOM_FACTOR);
                action |= Action::MOVE_CENTER;
                action |= Action::CHANGE_ZOOM;
            } else if mouse_scroll < 0f32 {
                self.zoom *= Camera::ZOOM_FACTOR;
                self.center = (mouse_pos.0 + diff.0 * Self::ZOOM_FACTOR, mouse_pos.1 + diff.1 * Self::ZOOM_FACTOR);
                action |= Action::MOVE_CENTER;
                action |= Action::CHANGE_ZOOM;
            }
        }

        if let Some(recenter) = keybinds.recenter && is_key_down(recenter) {
            self.center = <(f64, f64)>::default();
            self.zoom = 2f64 * Camera::DEFAULT_ZOOM_LEVEL / screen_height() as f64;
        }

        Action(action)
    }
}
