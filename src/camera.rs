//! The pinhole camera, sample accumulation, and the multi-threaded render loop.
//! (Book: "Cameras / Sending Rays Into the Scene" and following chapters)

use crate::hittable::Hittable;
use crate::interval::Interval;
use crate::ray::Ray;
use crate::rtweekend::{degrees_to_radians, Rng};
use crate::vec3::{random_in_unit_disk, Color, Point3, Vec3};

pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: u32,
    pub samples_per_pixel: i32,
    pub max_depth: i32,
    pub vfov: f64,
    pub lookfrom: Point3,
    pub lookat: Point3,
    pub vup: Vec3,
    pub defocus_angle: f64,
    pub focus_dist: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            aspect_ratio: 1.0,
            image_width: 100,
            samples_per_pixel: 10,
            max_depth: 10,
            vfov: 90.0,
            lookfrom: Point3::ZERO,
            lookat: Point3::new(0.0, 0.0, -1.0),
            vup: Vec3::new(0.0, 1.0, 0.0),
            defocus_angle: 0.0,
            focus_dist: 10.0,
        }
    }
}

/// Rendered image: linear HDR color per pixel (before gamma correction).
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Color>,
}

impl Camera {
    pub fn render(&self, world: &dyn Hittable, seed: u64) -> Image {
        let height = ((self.image_width as f64 / self.aspect_ratio) as u32).max(1);
        let image = RenderState::new(self, height);

        // One worker thread per row-chunk; each gets its own deterministic RNG.
        // References are shared immutably by every worker thread.
        let st = &image;
        let cam = self;
        let world = world;
        let height = height;

        let rows: Vec<(u32, Vec<Color>)> = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            let n_threads = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
                .max(1) as u32;
            let rows_per_thread = height.div_ceil(n_threads);

            for t in 0..n_threads {
                let start = t * rows_per_thread;
                if start >= height {
                    break;
                }
                let end = (start + rows_per_thread).min(height);

                handles.push(scope.spawn(move || {
                    let mut rng = Rng::new(seed ^ (0x9E3779B97F4A7C15_u64.wrapping_mul(t as u64 + 1)));
                    let mut rows_out = Vec::with_capacity((end - start) as usize);
                    for j in start..end {
                        let mut row = Vec::with_capacity(cam.image_width as usize);
                        for i in 0..cam.image_width {
                            let mut pixel_color = Color::ZERO;
                            for _ in 0..cam.samples_per_pixel {
                                let ray = cam.get_ray(&mut rng, i, j, st);
                                pixel_color += ray_color(&ray, cam.max_depth, world, &mut rng);
                            }
                            row.push(pixel_color);
                        }
                        eprintln!("Scanlines remaining: {}", height - (j + 1));
                        rows_out.push((j, row));
                    }
                    rows_out
                }));
            }

            let mut all: Vec<(u32, Vec<Color>)> = Vec::new();
            for h in handles {
                match h.join() {
                    Ok(mut rows) => all.append(&mut rows),
                    Err(_) => std::process::exit(1),
                }
            }
            all
        });

        let mut pixels = vec![Color::ZERO; (self.image_width * height) as usize];
        for (j, row) in rows {
            for (i, c) in row.into_iter().enumerate() {
                pixels[(j * self.image_width + i as u32) as usize] = c;
            }
        }

        Image { width: self.image_width, height, pixels }
    }

    fn get_ray(&self, rng: &mut Rng, i: u32, j: u32, st: &RenderState) -> Ray {
        // Construct a camera ray originating from the origin and directed at
        // a randomly sampled point around the pixel location. The sample is
        // offset so it lands inside the pixel, not on its edges (book fix).
        let pixel_x = i as f64 + rng.random_f64();
        let pixel_y = j as f64 + rng.random_f64();

        let offset = (
            (pixel_x / st.image_width as f64) - 0.5,
            0.5 - (pixel_y / st.image_height as f64),
        );
        let pixel_sample = st.pixel00_loc
            + (offset.0 * st.pixel_delta_u)
            + (offset.1 * st.pixel_delta_v);

        let origin = if self.defocus_angle > 0.0 {
            st.defocus_disk_sample(rng)
        } else {
            self.lookfrom
        };
        let direction = pixel_sample - origin;

        Ray::new(origin, direction)
    }
}

/// Camera-derived quantities computed once per render.
struct RenderState {
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    center: Point3,
    defocus_disk_u: Vec3,
    defocus_disk_v: Vec3,
    image_width: u32,
    image_height: u32,
}

impl RenderState {
    fn new(cam: &Camera, height: u32) -> Self {
        let width = cam.image_width;

        // Determine viewport dimensions.
        let theta = degrees_to_radians(cam.vfov);
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * cam.focus_dist;
        let viewport_width = viewport_height * (width as f64 / height as f64);

        // Calculate the u, v, w unit basis vectors for the camera coordinate frame.
        let w = (cam.lookfrom - cam.lookat).unit();
        let u = cam.vup.cross(&w).unit();
        let v = w.cross(&u);

        // Calculate the vectors across the horizontal and down the vertical
        // viewport edges.
        let viewport_u = viewport_width * u; // across
        let viewport_v = viewport_height * -v; // down

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let pixel_delta_u = viewport_u / width as f64;
        let pixel_delta_v = viewport_v / height as f64;

        // Calculate the location of the upper left pixel.
        let viewport_upper_left = cam.lookfrom
            - (cam.focus_dist * w)
            - viewport_u / 2.0
            - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius = cam.focus_dist
            * (degrees_to_radians(cam.defocus_angle) / 2.0).tan();
        let defocus_disk_u = defocus_radius * u;
        let defocus_disk_v = defocus_radius * v;

        RenderState {
            center: cam.lookfrom,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            defocus_disk_u,
            defocus_disk_v,
            image_width: width,
            image_height: height,
        }
    }

    fn defocus_disk_sample(&self, rng: &mut Rng) -> Point3 {
        let p = random_in_unit_disk(rng);
        self.center + (p.x * self.defocus_disk_u) + (p.y * self.defocus_disk_v)
    }
}

/// Trace a ray, accumulating attenuation over recursive scatter events.
fn ray_color(r: &Ray, depth: i32, world: &dyn Hittable, rng: &mut Rng) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered.
    if depth <= 0 {
        return Color::ZERO;
    }

    // Determine the closest surface the ray intersects (t > 0.001 to avoid
    // shadow acne).
    if let Some(rec) = world.hit(r, &Interval::new(0.001, f64::INFINITY)) {
        let mut scattered = Ray::new(Point3::ZERO, Vec3::ZERO);
        let mut attenuation = Color::ZERO;
        if rec.mat.scatter(r, &rec, rng, &mut attenuation, &mut scattered) {
            return attenuation * ray_color(&scattered, depth - 1, world, rng);
        }
        return Color::ZERO;
    }

    // Background: linear blend (light blue -> white) based on ray Y.
    let unit_direction = r.direction().unit();
    let a = 0.5 * (unit_direction.y + 1.0);
    (1.0 - a) * Color::ONE + a * Color::new(0.5, 0.7, 1.0)
}
