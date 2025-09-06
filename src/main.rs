mod framebuffer;
mod material;
mod ray_intersect;
mod cube;
mod light;
mod camera;
mod plane; // ⬅️ nuevo

use raylib::prelude::*;
use std::f32::consts::PI;

use framebuffer::Framebuffer;
use material::{Material, v3_to_color};
use ray_intersect::{RayIntersect, Intersect};
use cube::Cube;
use light::Light;
use camera::Camera;
use plane::Plane;

// Shadow ray: devuelve 1.0 si está en sombra, 0.0 si NO está en sombra
fn shadow_factor(point: &Vector3, normal: &Vector3, light: &Light, objs: &[&dyn RayIntersect]) -> f32 {
    let to_light = light.pos - *point;
    let dist_light = to_light.length();
    let ldir = to_light / dist_light;

    // pequeño bias para evitar autocruces
    let bias = 1e-4;
    let origin = *point + *normal * bias;

    for obj in objs {
        let hit = obj.ray_intersect(&origin, &ldir);
        if hit.hit && hit.dist > 0.0 && hit.dist < dist_light {
            return 1.0; // totalmente en sombra (difuso puro)
        }
    }
    0.0
}

fn cast_ray(ro: &Vector3, rd: &Vector3, objs: &[&dyn RayIntersect], light: &Light) -> Color {
    // encuentra el más cercano
    let mut closest = Intersect::none();
    for obj in objs {
        let h = obj.ray_intersect(ro, rd);
        if h.hit && h.dist < closest.dist {
            closest = h;
        }
    }

    if !closest.hit {
        return Color::new(30, 30, 60, 255); // fondo
    }

    // difuso lambertiano + sombra
    let ldir = (light.pos - closest.point).normalized();
    let ndotl = closest.normal.dot(ldir).max(0.0);

    let s = shadow_factor(&closest.point, &closest.normal, light, objs); // 0 o 1
    let light_term = light.intensity * (1.0 - s);

    let color = closest.material.diffuse * ndotl * light_term * closest.material.albedo;
    v3_to_color(color)
}

fn render(fb: &mut Framebuffer, objs: &[&dyn RayIntersect], cam: &Camera, light: &Light) {
    let w = fb.width as f32;
    let h = fb.height as f32;
    let aspect = w / h;
    let fov = PI / 3.0;
    let scale = (fov * 0.5).tan();

    for y in 0..fb.height {
        for x in 0..fb.width {
            let sx = (2.0 * (x as f32 + 0.5) / w - 1.0) * aspect * scale;
            let sy = (1.0 - 2.0 * (y as f32 + 0.5) / h) * scale;

            let rd = cam.basis_change(&Vector3::new(sx, sy, -1.0)).normalized();
            let color = cast_ray(&cam.eye, &rd, objs, light);

            fb.set_color(color);
            fb.set_pixel(x, y);
        }
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(900, 650)
        .title("Raytracer - Cubo difuso con sombras")
        .build();

    let mut fb = Framebuffer::new(900, 650);

    // Materiales
    let mat_red   = Material::new(Vector3::new(0.95, 0.2, 0.2), 1.0); // cubo
    let mat_floor = Material::new(Vector3::new(0.4, 0.4, 0.4), 1.0);  // suelo gris

    // Objetos
    let cube = Cube {
        center: Vector3::new(0.0, 0.0, -3.0),
        size: 2.0,
        material: mat_red,
    };

    // Plano infinito: y = -1.2 (debajo del cubo) con normal hacia arriba
    let floor = Plane {
        point:  Vector3::new(0.0, -1.2, 0.0),
        normal: Vector3::new(0.0, 1.0, 0.0),
        material: mat_floor,
    };

    // Guardamos como trait objects
    let objects_store: Vec<Box<dyn RayIntersect>> = vec![
        Box::new(cube),
        Box::new(floor),
    ];
    // Refs para evitar mover/duplicar
    let objects: Vec<&dyn RayIntersect> = objects_store.iter().map(|o| o.as_ref()).collect();

    // 📸 Cámara MÁS ladeada y elevada para ver 2-3 caras del cubo
    let cam = Camera::new(
        Vector3::new(6.0, 3.5, 7.0),   // eye más lejos y arriba
        Vector3::new(0.0, 0.0, -3.0),  // mira al centro del cubo
        Vector3::new(0.0, 1.0, 0.0),
    );

    // 💡 Luz lateral-alta para sombras marcadas
    let light = Light::new(
        Vector3::new(-5.0, 7.0, 2.0),
        Vector3::new(1.0, 1.0, 1.0),
        2.2,
    );

    while !rl.window_should_close() {
        fb.clear();
        render(&mut fb, &objects, &cam, &light);
        fb.present(&mut rl, &thread);
    }
}
