#![allow(dead_code, unused)]
use std::cmp::Ordering;
use std::sync::Arc;
use core::f64;
use std::ops::Index;
use rand::prelude::*;
use crate::ray::{Ray, Hittable, HittableList, HitRecord};
use rand::Rng;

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

#[derive(Debug, Copy, Clone)]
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
    
    pub fn from_intervals(a: &Interval, b: &Interval) -> Self {
        // cria o intervalo contendo os 2 intervalos passados como argumentos
        Interval {
            min: a.min.min(b.min),
            max: a.max.max(b.max)
        }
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
#[derive(Debug, Default, Copy, Clone)]
pub struct Aabb3 {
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

    pub fn from_aabbs(a: &Aabb3, b: &Aabb3) -> Self {
        // bound box que abarca ambos outros 2 bouding boxes
        Aabb3 {
            x_inter: Interval::from_intervals(&a.x_inter, &b.x_inter), 
            y_inter: Interval::from_intervals(&a.y_inter, &b.y_inter), 
            z_inter: Interval::from_intervals(&a.z_inter, &b.z_inter), 
        }
    }
    
    // verificar se dado raio passa pelo intervalo tridimensional
    pub fn hit(self, r: &Ray, ray_t: &Interval) -> bool {
        // clone para poder modificar ele e ir reduzindo o intervalo de verificacao
        let mut rt_c = ray_t.clone();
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
            rt_c.min = rt_c.min.max(t_min);
            rt_c.max = rt_c.max.min(t_max);
            // se isso acontecer os intervalos nao se sobrepoe
            if ray_t.max <= ray_t.min {
                return false;
            }
        }
        true
    }

    pub fn box_compare(&self, b: &Self, axis: u8) -> Ordering {
        let self_box = self[axis.into()];
        let b_box = b[axis.into()];
        self_box.min.total_cmp(&b_box.min)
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

struct bvh_node {
    bbox: Aabb3,
    left: Arc<dyn Hittable>,
    right: Arc<dyn Hittable>,
}

// estrutura de arvore para organizar os bouding boxes e sabermso exatamente onde foi hitado
// inves de percorrer uma lista vendo se o raio bate ou nao, usamos uma arvore de decisao para 
// ir direcionando qual o objeto foi atingindo, usanod a ideia do bounding boxes
impl bvh_node {
    // nao usa vec como argumento pois referenciar qualquer parte para construir a arvore de forma
    // recursiva, assim, considerando o start e o end
    pub fn new(objs: &mut [Arc<dyn Hittable>], start: usize, end: usize) -> Self {
        let mut rng = rand::rng();
        // sorteia um eixo para organizar a arvore
        let axis = rng.random_range(0..3);

        // funcao de comparador
        let comparator: fn(&Arc<dyn Hittable>, &Arc<dyn Hittable>) -> Ordering = match axis {
            0 => |a, b| a.bounding_box().box_compare(&b.bounding_box(),1),
            0 => |a, b| a.bounding_box().box_compare(&b.bounding_box(),2),
            _ => |a, b| a.bounding_box().box_compare(&b.bounding_box(),0),
        };

        let object_span = end - start;
        // construcao da arvore em si, se tiver apenas 1 elemento ambos os ponteiros vao para ele
        let (left, right) = if object_span == 1 {
            (Arc::clone(&objs[start]), Arc::clone(&objs[start]))
        } else if object_span == 2 {
            // se tiver 2 ele dividr ambos
            (Arc::clone(&objs[start]), Arc::clone(&objs[start + 1]))
        } else {
            // se tiver mais ele ordena eles usando o comparator e repassa de forma recursiva
            // cada metade da lista grande
            objs[start..end].sort_by(comparator);

            let mid = start + object_span / 2;
            let left: Arc<dyn Hittable> = Arc::new(Self::new(objs, start, mid));
            let right: Arc<dyn Hittable> = Arc::new(Self::new(objs, mid, end));
            (left, right)
        };

        let bbox = Aabb3::from_aabbs(&left.bounding_box(), &right.bounding_box());

        Self { left, right, bbox }
    }

    pub fn from_list(mut h: HittableList) -> Self {
        let len = h.objs.len();
        Self::new(&mut h.objs, 0, len)
    }
    
}

impl Hittable for bvh_node  {
    fn hit(&self, r: &Ray, r_max: f64, r_min: f64, rec: &mut HitRecord) -> bool {
        let h_int = Interval::new(r_min, r_max);
        if !self.bbox.hit(r, &h_int) {
            // se o raio nao passar pelo intervalo do bbox
            return false;
        }

        let hit_l = self.left.hit(r, r_max, r_min, rec);
        // se bateu na escerda ele vai verificar na direita mas com o maximo de distancia que bateu
        // na esquerda procurando um objeto mais proximo
        let hit_r = self.right.hit(r, r_max, if hit_l {rec.t} else {r_max}, rec);
        hit_l || hit_r
    }
    fn bounding_box(&self) -> Aabb3{
        self.bbox
    }
}
