use raylib::prelude::*;

pub struct Framebuffer {
    pub width: i32,
    pub height: i32,
    pub buffer: Image,
    bg: Color,
    current: Color,
}

impl Framebuffer {
    pub fn new(width: i32, height: i32) -> Self {
        let bg = Color::BLACK;
        let buffer = Image::gen_image_color(width, height, bg);
        Self { width, height, buffer, bg, current: Color::WHITE }
    }

    pub fn clear(&mut self) {
        self.buffer.clear_background(self.bg);
    }

    pub fn set_pixel(&mut self, x: i32, y: i32) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.buffer.draw_pixel(x, y, self.current);
        }
    }

    pub fn set_color(&mut self, color: Color) {
        self.current = color;
    }

    pub fn present(&self, d: &mut RaylibHandle, thread: &RaylibThread) {
        if let Ok(tex) = d.load_texture_from_image(thread, &self.buffer) {
            let mut draw = d.begin_drawing(thread);
            draw.clear_background(self.bg);
            draw.draw_texture(&tex, 0, 0, Color::WHITE);
        }
    }
}
