use raylib::prelude::*;
use crate::material::Material;

#[derive(Clone)]
pub struct Intersect {
    pub hit: bool,
    pub dist: f32,
    pub point: Vector3,
    pub normal: Vector3,
    pub material: Material,
    pub uv: Option<(f32, f32)>, // coordenadas UV en [0,1]
}

impl Intersect {
    pub fn none() -> Self {
        Self {
            hit: false,
            dist: f32::INFINITY,
            point: Vector3::zero(),
            normal: Vector3::zero(),
            material: Material::new(Vector3::zero(), 0.0),
            uv: None,
        }
    }

    pub fn new(dist: f32, point: Vector3, normal: Vector3, material: Material, uv: Option<(f32, f32)>) -> Self {
        Self { hit: true, dist, point, normal, material, uv }
    }
}

pub trait RayIntersect {
    fn ray_intersect(&self, ro: &Vector3, rd: &Vector3) -> Intersect;
}
