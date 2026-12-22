mod camera;
mod color;
mod material;
mod ray;
mod utils;
mod vec;
mod shapes;

use std::{f64::consts::PI, fs::File, path::Path};

use color::Color;
use image::{Delay, Frame, ImageBuffer, RgbImage, Rgba, RgbaImage, codecs::gif::GifEncoder};
use material::{Dieletric, Lambertian, Material, Metal};
use ray::{HittableList};
use shapes::{Sphere};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use vec::*;
use utils::*;

fn main() {
    let nome_image = String::from("a.png");
    let mut world = HittableList::new();

    let asp: f64 = 16.0 / 9.0;
    let mut c = camera::Camera::new(asp, 1200);
    c.lookfrom = Vec3::new(VecTypes::Coordinates, 5.0, 2.0, 3.0);
    c.lookat = Vec3::new(VecTypes::Coordinates, 0.0, 0.0, 0.0);
    c.vup = Vec3::new(VecTypes::Coordinates, 0.0, 1.0, 0.0);
    c.vfov = 60.0;
    
    let chao = Lambertian::new(Color::new(0.5,0.5,0.5));
    let c_ = Sphere::new(
        Vec3::new_cord(0.0,-1000.0,0), 1000.0,
        chao.clone_box()
    );
    world.add(c_);

    for a in -2..=2 {
        for b in -3..=3 {
            let center = Vec3::new_cord(a as f64 + 0.9*randon_f64(), 0.2, b as f64 + 0.9*randon_f64());
            let al = Color::random() * Color::random();
            let m = Lambertian::new(al);
            let center2 = center + Vec3::new_cord(0, random_Interval_f64(0.0,0.5),0);
            let s = Sphere::moving_sphere(center, center2, 0.2, m.clone_box());
            world.add(s);
        }
    }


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

