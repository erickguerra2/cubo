use raylib::prelude::*;

pub struct Camera {
    pub eye: Vector3,
    pub center: Vector3,
    pub up: Vector3,
}

impl Camera {
    pub fn new(eye: Vector3, center: Vector3, up: Vector3) -> Self {
        Self { eye, center, up }
    }

    pub fn basis_change(&self, dir: &Vector3) -> Vector3 {
        // ejes de la cámara
        let f = (self.center - self.eye).normalized(); // forward
        let r = f.cross(self.up).normalized();         // right
        let u = r.cross(f);                            // up ortonormal

        // Mapea (sx, sy, -1) a mundo. OJO: signo negativo en f.
        Vector3::new(
            dir.x * r.x + dir.y * u.x - dir.z * f.x,
            dir.x * r.y + dir.y * u.y - dir.z * f.y,
            dir.x * r.z + dir.y * u.z - dir.z * f.z,
        )
    }
}
