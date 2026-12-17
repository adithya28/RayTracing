//! Hit-testable surfaces and hit records. (Book: "Hittable" chapters)

use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};
use std::sync::Arc;

#[derive(Clone)]
pub struct HitRecord {
    pub p: Point3,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool,
    pub mat: Arc<dyn Material>,
}

impl HitRecord {
    /// Set the record's normal so that it always points against the incoming
    /// ray, remembering whether we hit the front of the surface.
    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: Vec3) {
        self.front_face = r.direction().dot(&outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

pub trait Hittable: Send + Sync {
    /// Return `Some(record)` for the closest hit within `ray_t`, else `None`.
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord>;
}
