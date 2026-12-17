//! The two scenes from the book.

use crate::camera::Camera;
use crate::hittable_list::HittableList;
use crate::material::{Dielectric, Lambertian, Metal};
use crate::rtweekend::Rng;
use crate::sphere::Sphere;
use crate::vec3::{random_vec3, random_vec3_range, Color, Point3};
use std::sync::Arc;

pub fn two_spheres() -> (HittableList, Camera) {
    let mut world = HittableList::new();
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        Arc::new(Lambertian { albedo: Color::new(0.5, 0.5, 0.5) }),
    )));
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, 2.0, 0.0),
        2.0,
        Arc::new(Lambertian { albedo: Color::new(0.4, 0.2, 0.1) }),
    )));
    world.add(Arc::new(Sphere::new(
        Point3::new(-3.0, 1.0, 0.0),
        1.0,
        Arc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0)),
    )));
    world.add(Arc::new(Sphere::new(
        Point3::new(3.0, 1.0, 0.0),
        1.0,
        Arc::new(Metal::new(Color::new(0.9, 0.9, 0.9), 0.0)),
    )));

    let camera = Camera {
        aspect_ratio: 16.0 / 9.0,
        image_width: 1200,
        samples_per_pixel: 100,
        max_depth: 50,
        vfov: 20.0,
        lookfrom: Point3::new(-2.0, 2.0, 1.0),
        lookat: Point3::new(0.0, 1.0, 0.0),
        vup: Point3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.6,
        focus_dist: 10.0,
    };

    (world, camera)
}

/// The "final scene" from the end of *Ray Tracing in One Weekend*:
/// three big spheres (glass, diffuse brown, brushed metal) on a
/// field of small random spheres.
pub fn final_scene(seed: u64) -> (HittableList, Camera) {
    let mut rng = Rng::new(seed);

    let mut world = HittableList::new();

    let ground = Arc::new(Lambertian { albedo: Color::new(0.5, 0.5, 0.5) });
    world.add(Arc::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let center = Point3::new(
                a as f64 + 0.9 * rng.random_f64(),
                0.2,
                b as f64 + 0.9 * rng.random_f64(),
            );

            // Skip spheres that would overlap the three big ones.
            if (center - Point3::new(0.0, 1.0, 0.0)).length() < 1.1
                || (center - Point3::new(-4.0, 1.0, 0.0)).length() < 1.1
                || (center - Point3::new(4.0, 1.0, 0.0)).length() < 1.1
            {
                continue;
            }

            let sphere_material: Arc<dyn crate::material::Material> =
                if rng.random_f64() < 0.8 {
                    // Diffuse: random albedo = color::random() * color::random()
                    Arc::new(Lambertian { albedo: random_vec3(&mut rng) * random_vec3(&mut rng) })
                } else {
                    // Metal
                    Arc::new(Metal::new(
                        random_vec3_range(&mut rng, 0.5, 1.0),
                        rng.random_range(0.0, 0.5),
                    ))
                };

            world.add(Arc::new(Sphere::new(center, 0.2, sphere_material)));
        }
    }

    // Glass.
    let material1 = Arc::new(Dielectric { refraction_index: 1.50 });
    world.add(Arc::new(Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, material1)));

    // Diffuse brown.
    let material2 = Arc::new(Lambertian { albedo: Color::new(0.4, 0.2, 0.1) });
    world.add(Arc::new(Sphere::new(Point3::new(-4.0, 1.0, 0.0), 1.0, material2)));

    // Metal.
    let material3 = Arc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Arc::new(Sphere::new(Point3::new(4.0, 1.0, 0.0), 1.0, material3)));

    let camera = Camera {
        aspect_ratio: 16.0 / 9.0,
        image_width: 1200,
        samples_per_pixel: 100,
        max_depth: 50,
        vfov: 20.0,
        lookfrom: Point3::new(13.0, 2.0, 3.0),
        lookat: Point3::new(0.0, 0.0, 0.0),
        vup: Point3::new(0.0, 1.0, 0.0),
        defocus_angle: 0.6,
        focus_dist: 10.0,
    };

    (world, camera)
}
