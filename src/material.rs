use raylib::prelude::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct TextureCPU {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<Color>,
}

impl TextureCPU {
    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> Vector3 {
        // clamp + convertir a píxel (v invertida para que 0 sea arriba)
        let x = ((u.clamp(0.0, 1.0)) * (self.width as f32 - 1.0)).round() as i32;
        let y = (((1.0 - v.clamp(0.0, 1.0)) * (self.height as f32 - 1.0)).round()) as i32;

        let xi = x.clamp(0, self.width - 1);
        let yi = y.clamp(0, self.height - 1);
        let idx = (yi * self.width + xi) as usize;
        let c = unsafe { *self.pixels.get_unchecked(idx) }; // seguro con clamps

        Vector3::new(c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0)
    }

    /// Construye el buffer CPU a partir de un `Image` de raylib (solo una vez).
    pub fn from_image(mut img: Image) -> Self {
        let w = img.width();
        let h = img.height();

        // Algunas versiones de raylib-rs tienen get_image_data(); si no, iteramos con get_color:
        // let pixels = img.get_image_data(); // <- si tu binding lo tiene, usa esto y elimina el bucle.
        let mut pixels = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            for x in 0..w {
                // En tu binding, get_color pide &mut Image, por eso `mut img` arriba
                let c = img.get_color(x, y);
                pixels.push(c);
            }
        }

        Self { width: w, height: h, pixels }
    }
}

#[derive(Clone)]
pub struct Material {
    pub diffuse: Vector3,                     // color base (fallback)
    pub albedo: f32,                          // peso de la luz difusa
    pub texture: Option<Arc<TextureCPU>>,     // textura CPU compartida
}

impl Material {
    pub fn new(diffuse: Vector3, albedo: f32) -> Self {
        Self { diffuse, albedo, texture: None }
    }

    pub fn with_texture_from_image(img: Image, albedo: f32) -> Self {
        let tex = Arc::new(TextureCPU::from_image(img));
        Self {
            diffuse: Vector3::new(1.0, 1.0, 1.0), // blanco para no teñir
            albedo,
            texture: Some(tex),
        }
    }
}

pub fn v3_to_color(v: Vector3) -> Color {
    Color::new(
        (v.x * 255.0).clamp(0.0, 255.0) as u8,
        (v.y * 255.0).clamp(0.0, 255.0) as u8,
        (v.z * 255.0).clamp(0.0, 255.0) as u8,
        255,
    )
}
