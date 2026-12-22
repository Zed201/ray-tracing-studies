use crate::{
    material::{DefaultMaterial, Material},
    vec::{self, Vec3},
    utils::{Aabb3} 
};
use std::sync::Arc;
#[derive(Debug, Clone, Copy, Default)]
pub struct Ray {
    // Representado pela ideia central de funcao linear de P(x) =  A + Bx. onde A seria a origem
    // B a direcao para o raio em si e X o peso, algo como o r do raio em si
    pub origin: vec::Vec3,
    pub direction: vec::Vec3,
    pub time: f64
}

impl Ray {
    pub fn new(origin: vec::Vec3, direction: vec::Vec3) -> Self {
        Ray { origin, direction, time: 0.0 }
    }

    pub fn new_timed(origin: vec::Vec3, direction: vec::Vec3, time: f64) -> Self {
        Ray {origin, direction, time}
    }

    pub fn at(&self, t: f64) -> vec::Vec3 {
        self.origin + self.direction.mul(t)
    }


}

// objetos bativeis
pub trait Hittable: Sync + Send{
    // r: Raio usado de referencia para ver se choca ou nao com o objeto
    // r_max: raio maximo que devemos usar como referencia para ver se choca
    // r_min: raio minimo que devemos usar como referencia para ver se choca
    // rec: Um HitRecord
    fn hit(&self, r: &Ray, r_max: f64, r_min: f64, rec: &mut HitRecord) -> bool;
    // Dado uma instancia de raio a ideia é checar se ele bate ou passa pelo objeto em si
    // Cada formato vai ter um tipo de formula para checar isso
    // Em geral temos um problema de verificar qual o objeto mais proximo
    // TODO: Tem formas melhores de fazer isso, melhorar depois
    fn bounding_box(&self) -> Aabb3;
}

pub struct HittableList {
    pub objs: Vec<Arc<dyn Hittable>>, // vec de objetos que tem a trait hittable
    pub bbox: Aabb3,
}

impl HittableList {
    pub fn new() -> Self {
        HittableList { objs: Vec::new() , bbox: Aabb3::default()}
    }

    pub fn add<H: Hittable + 'static>(&mut self, h: H) {
        // cada objeto adicionado ele vai aumentar o bounding_box da lista como um todo
        // usando arc para evitar erros de memoria
        let h: Arc<dyn Hittable> = Arc::new(h);
        self.bbox = Aabb3::from_aabbs(&self.bbox, &h.bounding_box());
        self.objs.push(h);
    }
}

impl Hittable for HittableList {
    fn hit(&self, r: &Ray, r_max: f64, r_min: f64, rec: &mut HitRecord) -> bool {
        let mut hit_any = false;
        let mut closest_so_far = r_max;
        let mut tmp_record = HitRecord::default();

        for i in &self.objs {
            // Varre todos os objeto do mundo, atualizando a distancia maxima da verificacao
            // para assim verificar qual o objeto mais proximo
            if i.hit(r, closest_so_far, r_min, &mut tmp_record) {
                hit_any = true;
                closest_so_far = tmp_record.t;
                *rec = tmp_record.clone();
            }
        }

        hit_any
    }
    fn bounding_box(&self) -> Aabb3{
        self.bbox
    }


}

pub struct HitRecord {
    pub point: Vec3, // ponto onde o raio encostou
    pub normal: Vec3, // vetor normal da superficie
    pub t: f64, // multiplicador t ou x do raio que ele encontrou
    pub front_face: bool, // dependendo do objeto podemos ter ele sendo algo 2x, na parte da frente e na de tras
                          // material do objeto que foi batido
    pub mat: Box<dyn Material>,
}

impl Clone for HitRecord {
    fn clone(&self) -> Self {
        HitRecord {
            point: self.point,
            normal: self.normal,
            t: self.t,
            front_face: self.front_face,
            // Precisamos clonar o conteúdo da Box.
            // Isso requer que o trait Material também suporte clonagem de objetos (object-safe Clone).
            mat: self.mat.clone_box(),
        }
    }
}

impl Default for HitRecord {
    fn default() -> Self {
        HitRecord {
            point: Vec3::default(),
            normal: Vec3::default(),
            t: f64::default(),
            front_face: bool::default(),
            mat: Box::new(DefaultMaterial {}),
        }
    }
}

// Calculo do vetor normal da superficie, dependendo do solido ele vai ter 2 vetores normais
// um para dentro e outro para fora, assim usamos o proprio raio de incidencia para entender para onde o vetor normal esta
// usando do cosseno entre o raio e o normal calculado podemos verificar
// se ele for maior que 0 ambos estao na mesma direcao
// se for menor que zero ambos estao na direcao oposta, isso que nos queremos
impl HitRecord {
    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: Vec3) {
        // Calcula o produto vetorial dos vetores para saber seu coesseno basicamente
        self.front_face = r.direction.dot(&outward_normal) < 0.0;
        // if the dot is minus 0, the cos is under 0 and the face is front, else is back

        self.normal = if self.front_face {
            outward_normal
        } else {
            outward_normal.mul(-1.0)
        };
    }
}

