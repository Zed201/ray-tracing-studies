#![allow(unused)]

use crate::{
    color::Color,
    ray::{HitRecord, Ray},
    utils::randon_f64,
    vec::Vec3,
};

pub trait Material: Sync + Send{
    // or scatter
    fn reflect(
        &self,
        r_in: &Ray, // raio vindo de fora do material
        r_ref: &mut Ray, // raio refletido
        rec: &HitRecord, // marca da "batida"
        attenuation: &mut Color, // atenuacao apliacada, aplicacao de cor como um vetor
    ) -> bool;

    // used for "clone trait" in HitRecord
    fn clone_box(&self) -> Box<dyn Material>;
}

// a DefaultMaterial for default impl in HitRecord
pub struct DefaultMaterial {}

#[allow(unused)]
impl Material for DefaultMaterial {
    fn reflect(
        &self,
        r_in: &Ray,
        r_ref: &mut Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
    ) -> bool {
        true
    }

    fn clone_box(&self) -> Box<dyn Material> {
        Box::new(Self {})
    }
}

// albeto -> latin de branquitude
// lambertian representa um material difuso com o seu proprio teor
// de branco
pub struct Lambertian {
    albedo: Color,
}

impl Lambertian {
    pub fn new(albedo: Color) -> Self {
        Self { albedo }
    }
}

#[allow(unused)]
impl Material for Lambertian {
    fn clone_box(&self) -> Box<dyn Material> {
        Box::new(Self {
            albedo: self.albedo,
        })
    }
    fn reflect(
        &self,
        r_in: &Ray,
        r_ref: &mut Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
    ) -> bool {
        // cria um vetor aleatorio baseado no normal, apenas para dar aleatoriedade
        let mut ref_dir = rec.normal + Vec3::random_unit_vec();
        if ref_dir.near_zero() { // se for muito proximo do zero ele so dexa o vetor normal
            ref_dir = rec.normal;
        }
        // o raio refletido vai partir do ponto de batida na direcao de referencia
        *r_ref = Ray::new_timed(rec.point, ref_dir,r_in.time);
        // atenuacao sendo o proprio albeto do material
        *attenuation = self.albedo;
        true
    }
}

// TODO: put albedo color in trait and new funciton(see how place funciton in trait)

pub struct Metal {
    albedo: Color,
    // fuzz is [0.0, 1.0], 1.0 is total random, like matte metal, 0.0 is total reflected metal
    fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        let f = if fuzz < 1.0 { fuzz } else { 1.0 };
        Self { albedo, fuzz: f }
    }
}

impl Material for Metal {
    fn clone_box(&self) -> Box<dyn Material> {
        Box::new(Self {
            albedo: self.albedo,
            fuzz: self.fuzz,
        })
    }
    fn reflect(
        &self,
        r_in: &Ray,
        r_ref: &mut Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
    ) -> bool {
        let mut reflect_dir = r_in.direction.reflected_vec(&rec.normal);
        // add fuzzy reflection, let the metal matte
        reflect_dir = reflect_dir.unit_vec() + Vec3::random_unit_vec().mul(self.fuzz);
        *r_ref = Ray::new_timed(rec.point, reflect_dir,r_in.time);
        *attenuation = self.albedo;
        true
    }
}

pub struct Dieletric {
    // index relative to air/vacuum
    refraction_index: f64,
}

impl Dieletric {
    pub fn new(refraction_index: f64) -> Self {
        Self { refraction_index }
    }

    // Schlick aproach to refract based on a angle
    pub fn reflectance(&self, cos: f64) -> f64 {
        let r0 = ((1.0 - self.refraction_index) / (1.0 + self.refraction_index)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cos).powi(5)
    }
}

impl Material for Dieletric {
    fn clone_box(&self) -> Box<dyn Material> {
        Box::new(Self {
            refraction_index: self.refraction_index,
        })
    }
    fn reflect(
        &self,
        r_in: &Ray,
        r_ref: &mut Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
    ) -> bool {
        *attenuation = Color::new(1.0, 1.0, 1.0);
        let ri = if rec.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };

        let dir_unit = r_in.direction.unit_vec();
        // add the lens law inequality
        let cos_theta = dir_unit.mul(-1.0).dot(&rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta.powi(2)).sqrt();

        // break the lens law these edge cases, so reflect and not refract
        // || use the Schlick aproach
        let dir_ref = if ri * sin_theta > 1.0 || self.reflectance(cos_theta) > randon_f64() {
            dir_unit.reflected_vec(&rec.normal)
        } else {
            dir_unit.refract(&rec.normal, ri)
        };
        *r_ref = Ray::new_timed(rec.point, dir_ref,r_in.time);
        // a better name would be scattered
        true
    }
}
