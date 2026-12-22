use crate::{
    material::{Material},
    vec::{Vec3},
    ray::{Hittable, Ray, HitRecord},
    utils::{Aabb3}
};

// Precisamos guardar apenas as informacoes de contrucao da esfera
pub struct Sphere {
    // center: Vec3, // sua coordenada de centro
    center: Ray, // para guardar as infos de uma esfra em movimento
    radius: f64, // seu raio
    mat: Box<dyn Material + Sync>, // seu material
    bbox: Aabb3
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64, mat: Box<dyn Material + Sync>) -> Self {
        let rvec = Vec3::new_cord(radius, radius, radius); // vetor de raio
        Sphere {
            center: Ray::new(center, Vec3::default()),
            radius: radius.max(0.0),
            mat,
            bbox: Aabb3::from_points(center - rvec, center + rvec),
        }
    }
    pub fn moving_sphere(center1: Vec3, center2: Vec3, radius: f64, mat: Box<dyn Material + Sync>) -> Self {
        let center = Ray::new(center1, center2 - center1);

        let rvec = Vec3::new_cord(radius, radius, radius); // vetor de raio
        // Para construir o box da esfera em movimento nos criamos um aabb que comporte todo o
        // movimento, independente do tempo 
        let b1 = Aabb3::from_points(center.at(0.0) - rvec, center.at(0.0) + rvec);
        let b2 = Aabb3::from_points(center.at(1.0) - rvec, center.at(1.0) + rvec);
        Sphere {
            center: center,
            radius: radius.max(0.0),
            mat,
            bbox: Aabb3::from_aabbs(&b1, &b2)
        }
    }


}

impl Hittable for Sphere {
    // A ideia da esfera e usar bhaskara para verificar os dois pontos que um raio corta a esfera
    // um entrando e outor saindo, e depois verificar qual o ponto pela normal dele
    // A ideia é ||P(x) - C||^2 = R^2, descobrir o x que valida a equacao, basicamente os pontos do espaco que tem distancia R de C
    // esses sao os potnos da circunferencia que efetivamente o raio tem contato
    // expandimos (O + xD - C)(O + xD - C) = R^2 e trocamos (O-C) = -oc
    // (xD - oc)^2 = R^2 -> x^2(D.D) - 2x(D.oc) + (oc.oc) = R^2
    // finalizando com  x^2(D.D) - 2x(D.oc) + (|oc|^2 - R^2) = 0
    // a = D.D
    // b = -2(D.oc)
    // h = D.oc, tiramos o -2 pois na formula de X ele se cancela
    // c = |oc|^2 - R^2

    // temos x = (hy+-\sqrt{h^2-ac})/a
    // TODO: Melhorar essa formula
    fn hit(&self, r: &Ray, r_max: f64, r_min: f64, rec: &mut HitRecord) -> bool {
        // adicao de funcoes para animacao
        let current_center = self.center.at(r.time);
        let oc = current_center - r.origin;
        let a = r.direction.vec_length().powi(2);
        let h = r.direction.dot(&oc);
        let c = oc.vec_length().powi(2) - self.radius.powi(2);

        let delta = h.powi(2) - a * c;
        if delta < 0.0 {
            return false;
        }

        let sq = delta.sqrt();

        // termina a formula de descobrir o X, aplicando primeiro o x com - e depois verifica qual deles esta no intervalo
        // de verificar
        let mut root = (h - sq) / a;
        if root <= r_min || r_max <= root {
            root = (h + sq) / a;
            if root <= r_min || r_max <= root {
                return false;
            }
        }

        // pega o ponto mais proximo e salva ele 
        rec.t = root;
        rec.point = r.at(root);
        // vetor raio com tamanmho normalizado
        let outward_normal = (rec.point - current_center).div(self.radius);
        rec.set_face_normal(r, outward_normal);

        // can't impl copy basic for a trait
        rec.mat = self.mat.clone_box();
        true
    }
    
    fn bounding_box(&self) -> Aabb3 {
        self.bbox
    }
}
