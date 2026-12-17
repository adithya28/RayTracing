//! Materials: Lambertian (diffuse), Metal (mirror + fuzz), Dielectric (glass).
//! (Book: "Scatterable Surfaces", "Metal", and "Dielectric" chapters)

use crate::rtweekend::Rng;
use crate::vec3::{random_in_unit_sphere, reflect, refract, Color};

pub trait Material: Send + Sync {
    /// Produce a scattered ray (if any) and the attenuation of the surface.
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hittable::HitRecord,
        rng: &mut Rng,
        attenuation: &mut Color,
        scattered: &mut crate::ray::Ray,
    ) -> bool;
}

pub struct Lambertian {
    pub albedo: Color,
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _r_in: &crate::ray::Ray,
        rec: &crate::hittable::HitRecord,
        rng: &mut Rng,
        attenuation: &mut Color,
        scattered: &mut crate::ray::Ray,
    ) -> bool {
        let mut scatter_direction = rec.normal + crate::vec3::random_unit_vector(rng);

        // Catch degenerate scatter directions (random vector exactly opposite
        // to the normal).
        if scatter_direction.near_zero() {
            scatter_direction = rec.normal;
        }

        *scattered = crate::ray::Ray::new(rec.p, scatter_direction);
        *attenuation = self.albedo;
        true
    }
}

pub struct Metal {
    pub albedo: Color,
    pub fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color, fuzz: f64) -> Self {
        Metal { albedo, fuzz: fuzz.min(1.0) }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hittable::HitRecord,
        rng: &mut Rng,
        attenuation: &mut Color,
        scattered: &mut crate::ray::Ray,
    ) -> bool {
        let reflected = reflect(&r_in.direction().unit(), &rec.normal);

        *scattered = crate::ray::Ray::new(
            rec.p,
            reflected + self.fuzz * random_in_unit_sphere(rng),
        );
        *attenuation = self.albedo;

        // Absorb rays that scatter below the surface.
        scattered.direction().dot(&rec.normal) > 0.0
    }
}

pub struct Dielectric {
    /// Ratio of the material's refractive index to the enclosing medium's
    /// (when the outside is air, this is the material's index of refraction).
    pub refraction_index: f64,
}

impl Dielectric {
    /// Schlick's approximation for reflectance.
    fn reflectance(cosine: f64, refraction_ratio: f64) -> f64 {
        // Use Schlick's approximation for reflectance.
        let r0 = (1.0 - refraction_ratio) / (1.0 + refraction_ratio);
        let r0 = r0 * r0;
        r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
    }
}

impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &crate::ray::Ray,
        rec: &crate::hittable::HitRecord,
        rng: &mut Rng,
        attenuation: &mut Color,
        scattered: &mut crate::ray::Ray,
    ) -> bool {
        *attenuation = Color::ONE;
        let refraction_ratio = if rec.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };

        let unit_direction = r_in.direction().unit();
        let cos_theta = (-unit_direction).dot(&rec.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let direction =
            if cannot_refract
                || Dielectric::reflectance(cos_theta, refraction_ratio) > rng.random_f64()
            {
                reflect(&unit_direction, &rec.normal)
            } else {
                refract(&unit_direction, &rec.normal, refraction_ratio)
            };

        *scattered = crate::ray::Ray::new(rec.p, direction);
        true
    }
}
