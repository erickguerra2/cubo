use raylib::prelude::*;
use crate::ray_intersect::{Intersect, RayIntersect};
use crate::material::Material;

pub struct Plane {
    pub point: Vector3,   // un punto del plano
    pub normal: Vector3,  // normal (se normaliza)
    pub material: Material,
}

impl RayIntersect for Plane {
    fn ray_intersect(&self, ro: &Vector3, rd: &Vector3) -> Intersect {
        let n = self.normal.normalized();
        let denom = n.dot(*rd);
        if denom.abs() < 1e-6 {
            return Intersect::none(); // paralelo
        }
        let t = (self.point - *ro).dot(n) / denom;
        if t < 0.0 {
            return Intersect::none(); // detrás
        }
        let p = *ro + *rd * t;
        // Asegura normal saliendo del plano (no imprescindible para difuso)
        let nn = if n.dot(*rd) > 0.0 { -n } else { n };
        Intersect::new(t, p, nn, self.material.clone(), None)
    }
}
