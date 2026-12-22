mod camera;
mod color;
mod material;
mod ray;
mod utils;
mod vec;
mod shapes;

use std::path::Path;

use color::Color;
use image::{ImageBuffer, RgbImage, Rgba, RgbaImage};
use material::{Dieletric, Lambertian, Material, Metal};
use ray::HittableList;
use shapes::Sphere;
use vec::*;
use utils::*;

fn main() {
    let nome_image = String::from("teste_bvh.png");
    let mut world = HittableList::new();

    let asp: f64 = 16.0 / 9.0;
    let mut c = camera::Camera::new(asp, 600);
    c.lookfrom = Vec3::new_cord(13.0, 2.0, 3.0);
    c.lookat = Vec3::new_cord(0.0, 0.0, 0.0);
    c.vup = Vec3::new_cord(0.0, 1.0, 0.0);
    c.vfov = 20.0;

    let chao = Lambertian::new(Color::new(0.5, 0.5, 0.5));
    world.add(Sphere::new(
        Vec3::new_cord(0.0, -1000.0, 0.0),
        1000.0,
        chao.clone_box(),
    ));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = randon_f64();
            let center = Vec3::new_cord(
                a as f64 + 0.9 * randon_f64(),
                0.2,
                b as f64 + 0.9 * randon_f64(),
            );

            let dist = (center - Vec3::new_cord(4.0, 0.2, 0.0)).vec_length();
            if dist > 0.9 {
                if choose_mat < 0.8 {
                    let albedo = Color::random() * Color::random();
                    let mat = Lambertian::new(albedo);
                    let center2 = center + Vec3::new_cord(0.0, random_Interval_f64(0.0, 0.5), 0.0);
                    world.add(Sphere::moving_sphere(center, center2, 0.2, mat.clone_box()));
                } else if choose_mat < 0.95 {
                    let albedo = Color::new(
                        random_Interval_f64(0.5, 1.0),
                        random_Interval_f64(0.5, 1.0),
                        random_Interval_f64(0.5, 1.0),
                    );
                    let fuzz = random_Interval_f64(0.0, 0.5);
                    let mat = Metal::new(albedo, fuzz);
                    world.add(Sphere::new(center, 0.2, mat.clone_box()));
                } else {
                    let mat = Dieletric::new(1.5);
                    world.add(Sphere::new(center, 0.2, mat.clone_box()));
                }
            }
        }
    }

    let mat1 = Dieletric::new(1.5);
    world.add(Sphere::new(Vec3::new_cord(0.0, 1.0, 0.0), 1.0, mat1.clone_box()));

    let mat2 = Lambertian::new(Color::new(0.4, 0.2, 0.1));
    world.add(Sphere::new(Vec3::new_cord(-4.0, 1.0, 0.0), 1.0, mat2.clone_box()));

    let mat3 = Metal::new(Color::new(0.7, 0.6, 0.5), 0.0);
    world.add(Sphere::new(Vec3::new_cord(4.0, 1.0, 0.0), 1.0, mat3.clone_box()));

    let world = BvhNode::from_list(world);
    let i: RgbImage = c.render(&world);
    render_rgb(&i, nome_image);
}

fn render_rgb(r: &RgbImage, s: String) {
    let a = _rgb_rgba(r);
    let _ = a.save(Path::new(&s));
}

fn _rgb_rgba(i: &RgbImage) -> RgbaImage {
    ImageBuffer::from_fn(i.width(), i.height(), |x, y| {
        let p = i.get_pixel(x, y);
        Rgba([p[0], p[1], p[2], 255])
    })
}
