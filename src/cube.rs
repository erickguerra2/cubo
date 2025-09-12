use raylib::prelude::*;
use crate::ray_intersect::{Intersect, RayIntersect};
use crate::material::Material;

pub struct Cube {
    pub center: Vector3,
    pub size: f32,
    pub material: Material,
}

impl Cube {
    #[inline]
    fn slab(minv: f32, maxv: f32, ro: f32, rd: f32) -> (f32, f32, bool) {
        if rd.abs() < 1e-8 {
            if ro < minv || ro > maxv {
                return (0.0, 0.0, false);
            }
            return (-f32::INFINITY, f32::INFINITY, true);
        }
        let inv = 1.0 / rd;
        let mut t1 = (minv - ro) * inv;
        let mut t2 = (maxv - ro) * inv;
        if t1 > t2 { std::mem::swap(&mut t1, &mut t2); }
        (t1, t2, true)
    }

    #[inline]
    fn uv_for_face(point: &Vector3, min: &Vector3, max: &Vector3, face: usize) -> (f32, f32) {
        // face: 0=X- , 1=X+ , 2=Y- , 3=Y+ , 4=Z- , 5=Z+
        match face {
            // X- : usa (z,y)
            0 => (
                (point.z - min.z) / (max.z - min.z),
                (point.y - min.y) / (max.y - min.y),
            ),
            // X+ : usa (z,y) con u invertida para continuidad
            1 => (
                1.0 - (point.z - min.z) / (max.z - min.z),
                (point.y - min.y) / (max.y - min.y),
            ),
            // Y- : usa (x,z)
            2 => (
                (point.x - min.x) / (max.x - min.x),
                1.0 - (point.z - min.z) / (max.z - min.z),
            ),
            // Y+ : usa (x,z)
            3 => (
                (point.x - min.x) / (max.x - min.x),
                (point.z - min.z) / (max.z - min.z),
            ),
            // Z- : usa (x,y)
            4 => (
                (point.x - min.x) / (max.x - min.x),
                (point.y - min.y) / (max.y - min.y),
            ),
            // Z+ : usa (x,y) con u invertida para continuidad
            _ => (
                1.0 - (point.x - min.x) / (max.x - min.x),
                (point.y - min.y) / (max.y - min.y),
            ),
        }
    }
}

impl RayIntersect for Cube {
    fn ray_intersect(&self, ro: &Vector3, rd: &Vector3) -> Intersect {
        let half = self.size * 0.5;
        let min = self.center - Vector3::new(half, half, half);
        let max = self.center + Vector3::new(half, half, half);

        let (tx1, tx2, okx) = Self::slab(min.x, max.x, ro.x, rd.x);
        let (ty1, ty2, oky) = Self::slab(min.y, max.y, ro.y, rd.y);
        let (tz1, tz2, okz) = Self::slab(min.z, max.z, ro.z, rd.z);
        if !(okx && oky && okz) {
            return Intersect::none();
        }

        let t_near = tx1.max(ty1).max(tz1);
        let t_far  = tx2.min(ty2).min(tz2);
        if t_far < t_near { return Intersect::none(); }

        let t_hit = if t_near >= 0.0 { t_near } else { t_far };
        if t_hit < 0.0 { return Intersect::none(); }

        let point = *ro + *rd * t_hit;

        // Determinar cara golpeada y normal (sin warnings de asignación)
        let eps = 1e-4;
        let normal: Vector3;
        let face: usize;

        if (point.x - min.x).abs() < eps { normal = Vector3::new(-1.0, 0.0, 0.0); face = 0; }
        else if (point.x - max.x).abs() < eps { normal = Vector3::new( 1.0, 0.0, 0.0); face = 1; }
        else if (point.y - min.y).abs() < eps { normal = Vector3::new(0.0, -1.0, 0.0); face = 2; }
        else if (point.y - max.y).abs() < eps { normal = Vector3::new(0.0,  1.0, 0.0); face = 3; }
        else if (point.z - min.z).abs() < eps { normal = Vector3::new(0.0, 0.0, -1.0); face = 4; }
        else if (point.z - max.z).abs() < eps { normal = Vector3::new(0.0, 0.0,  1.0); face = 5; }
        else {
            // Caso arista/esquina: usa el eje dominante para derivar cara/normal
            let p = point - self.center;
            let (ax, ay, az) = (p.x.abs(), p.y.abs(), p.z.abs());
            if ax >= ay && ax >= az {
                normal = Vector3::new(p.x.signum(), 0.0, 0.0);
                face = if p.x.is_sign_negative() { 0 } else { 1 };
            } else if ay >= ax && ay >= az {
                normal = Vector3::new(0.0, p.y.signum(), 0.0);
                face = if p.y.is_sign_negative() { 2 } else { 3 };
            } else {
                normal = Vector3::new(0.0, 0.0, p.z.signum());
                face = if p.z.is_sign_negative() { 4 } else { 5 };
            }
        }

        let uv = Some(Self::uv_for_face(&point, &min, &max, face));

        Intersect::new(t_hit, point, normal, self.material.clone(), uv)
    }
}
