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

        if t_far < t_near {
            return Intersect::none();
        }

        let t_hit = if t_near >= 0.0 { t_near } else { t_far };
        if t_hit < 0.0 {
            return Intersect::none();
        }

        let point = *ro + *rd * t_hit;

        // Normal de la cara golpeada
        let eps = 1e-4;
        let mut normal = Vector3::zero();
        if (point.x - min.x).abs() < eps { normal = Vector3::new(-1.0, 0.0, 0.0); }
        else if (point.x - max.x).abs() < eps { normal = Vector3::new( 1.0, 0.0, 0.0); }
        else if (point.y - min.y).abs() < eps { normal = Vector3::new(0.0, -1.0, 0.0); }
        else if (point.y - max.y).abs() < eps { normal = Vector3::new(0.0,  1.0, 0.0); }
        else if (point.z - min.z).abs() < eps { normal = Vector3::new(0.0, 0.0, -1.0); }
        else if (point.z - max.z).abs() < eps { normal = Vector3::new(0.0, 0.0,  1.0); }
        else {
            let p = point - self.center;
            let ax = p.x.abs(); let ay = p.y.abs(); let az = p.z.abs();
            if ax >= ay && ax >= az {
                normal = Vector3::new(p.x.signum(), 0.0, 0.0);
            } else if ay >= ax && ay >= az {
                normal = Vector3::new(0.0, p.y.signum(), 0.0);
            } else {
                normal = Vector3::new(0.0, 0.0, p.z.signum());
            }
        }

        Intersect::new(t_hit, point, normal, self.material)
    }
}
