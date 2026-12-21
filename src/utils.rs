#![allow(dead_code, unused)]
use core::f64;
use std::ops::Index;
use rand::prelude::*;
use crate::ray::Ray;

use crate::vec::{Vec3, VecTypes};

pub const INF: f64 = f64::INFINITY;

pub fn degrees_to_radians(deg: f64) -> f64 {
    deg * f64::consts::PI / 180.0
}

pub fn randon_f64() -> f64 {
    let mut rng = rand::rng();

    rng.random::<f64>()
}

// so por preguica de trocar
#[allow(non_snake_case)]
pub fn random_Interval_f64(min: f64, max: f64) -> f64 {
    min + randon_f64() * (max - min)
}

#[derive(Debug)]
pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    pub fn new(min: f64, max: f64) -> Self {
        Interval { min, max }
    }

    pub fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    pub fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub fn clamp(&self, x: f64) -> f64 {
        if x < self.min {
            return self.min;
        } else if x > self.max {
            return self.max;
        }
        x
    }

    pub fn expand(&mut self, delta: f64) {
        let padding = delta/2.0;
        self.min -= padding;
        self.max -= padding;
    }
}

impl Default for Interval {
    fn default() -> Self {
        Interval {
            min: -INF,
            max: INF,
        }
    }
}

// return a random vector in the square (-0.5,-0.5) -> (0.5, 0.5)
pub fn sample_square() -> Vec3 {
    Vec3::new(
        VecTypes::Coordinates,
        randon_f64() - 0.5,
        randon_f64() - 0.5,
        0.0,
    )
}

// classe de bound boxes em 3d
// a ideia principal dela e identificar quando um raio passa ou nao por ela
// usando simplesmente a verificacao matematica do intervalo partindo da origem como funcao linear
// verificando o intervalo nos 3 eixos simplesmente
#[derive(Debug, Default)]
struct Aabb3 {
    pub x_inter: Interval,
    pub y_inter: Interval,
    pub z_inter: Interval,
}

impl Aabb3 {
    pub fn from_inters(x_inter: Interval, y_inter: Interval, z_inter: Interval) -> Self{
        Aabb3 {x_inter, y_inter, z_inter}
    }

    pub fn from_points(a: Vec3, b: Vec3) -> Self {
        let x_inter = Interval::new(a[0].min(b[0]), a[0].max(b[0]));
        let y_inter = Interval::new(a[1].min(b[1]), a[1].max(b[1]));
        let z_inter = Interval::new(a[2].min(b[2]), a[2].max(b[2]));
        Aabb3 {x_inter, y_inter, z_inter}
    }
    
    // verificar se dado raio passa pelo intervalo tridimensional
    pub fn hit(self, r: &Ray, ray_t:&mut Interval) -> bool {
        let ray_o = &r.origin;
        let ray_d = &r.direction;
        for axis in 0..3 {
            let inter = &self[axis];
            let adinv = 1.0/(ray_o[axis]);
            // formula de t = (x-Q)/d 
            // o t queremos descobrir se ele e valido quando temos tal intervalo
            let t0 = (inter.min - ray_o[axis]) * adinv;
            let t1 = (inter.max - ray_o[axis]) * adinv;

            let (t_min, t_max) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
            // modifica o ray_t diretamente pois vamos afunilando a verificacao
            // evitar erros e divergencias de intervalos vamos passando adiante e reduzindo a area
            ray_t.min = ray_t.min.max(t_min);
            ray_t.max = ray_t.max.min(t_max);
            // se isso acontecer os intervalos nao se sobrepoe
            if ray_t.max <= ray_t.min {
                return false;
            }
        }
        true
    }
}

impl Index<usize> for Aabb3 {
    type Output = Interval;
    fn index(&self, index: usize) -> &Self::Output {
        match index {
            0 => &self.x_inter,
            1 => &self.y_inter,
            2 => &self.z_inter,
            _ => panic!("Error on index Aabb3 componenets"),
        }

    }
}
