use raylib::prelude::*;

#[derive(Clone, Copy)]
pub struct Material {
    pub diffuse: Vector3,   // color base
    pub albedo: f32,        // peso de la luz difusa
}

impl Material {
    pub fn new(diffuse: Vector3, albedo: f32) -> Self {
        Self { diffuse, albedo }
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
