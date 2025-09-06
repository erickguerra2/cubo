use raylib::prelude::*;
use crate::material::Material;

#[derive(Clone, Copy)]
pub struct Intersect {
    pub hit: bool,
    pub dist: f32,
    pub point: Vector3,
    pub normal: Vector3,
    pub material: Material,
}

impl Intersect {
    pub fn none() -> Self {
        Self {
            hit: false,
            dist: f32::INFINITY,
            point: Vector3::zero(),
            normal: Vector3::zero(),
            material: Material::new(Vector3::zero(), 0.0),
        }
    }

    pub fn new(dist: f32, point: Vector3, normal: Vector3, material: Material) -> Self {
        Self { hit: true, dist, point, normal, material }
    }
}

pub trait RayIntersect {
    fn ray_intersect(&self, ro: &Vector3, rd: &Vector3) -> Intersect;
}
