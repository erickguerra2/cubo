mod framebuffer;
mod material;
mod ray_intersect;
mod cube;
mod light;
mod camera;

use raylib::prelude::*;
use std::f32::consts::PI;

use framebuffer::Framebuffer;
use material::{Material, v3_to_color};
use ray_intersect::{RayIntersect, Intersect};
use cube::Cube;
use light::Light;
use camera::Camera;

fn cast_ray<T: RayIntersect>(ro: &Vector3, rd: &Vector3, objs: &[T], light: &Light) -> Color {
    let mut closest = Intersect::none();

    for obj in objs {
        let hit = obj.ray_intersect(ro, rd);
        if hit.hit && hit.dist < closest.dist {
            closest = hit;
        }
    }

    if !closest.hit {
        return Color::new(30, 30, 60, 255);
    }

    let ldir = (light.pos - closest.point).normalized();
    let diff = closest.normal.dot(ldir).max(0.0);

    let color = closest.material.diffuse * diff * light.intensity * closest.material.albedo;
    v3_to_color(color)
}

fn render<T: RayIntersect>(fb: &mut Framebuffer, objs: &[T], cam: &Camera, light: &Light) {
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
        .size(800, 600)
        .title("Raytracer - Cube Diffuse")
        .build();

    let mut fb = Framebuffer::new(800, 600);

    let mat_red = Material::new(Vector3::new(0.9, 0.15, 0.15), 1.0);

    let cube = Cube {
        center: Vector3::new(0.0, 0.0, -3.0),
        size: 2.0,
        material: mat_red,
    };

    let objects = [cube];

    let cam = Camera::new(
        Vector3::new(0.0, 0.0, 5.0),
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
    );

    let light = Light::new(
        Vector3::new(2.0, 3.0, 2.0),
        Vector3::new(1.0, 1.0, 1.0),
        2.0,
    );

    while !rl.window_should_close() {
        fb.clear();
        render(&mut fb, &objects, &cam, &light);
        fb.present(&mut rl, &thread);
    }
}
