//! Ray Tracing in One Weekend — Rust implementation.
//!
//! Renders a scene with a CPU path tracer and writes an uncompressed PPM
//! (P3) image. By default the "final scene" from the book is rendered.
//!
//! Usage:
//!   raytracing                          # final scene, defaults
//!   raytracing simple                   # the two-spheres demo scene
//!   raytracing --width 800 --samples 50 --output render.ppm
//!
//! CLI overrides always win over the scene's defaults.

// Some helpers (interval constants, indexing, ...) are part of the book's
// API surface but unused by the binary yet; they'll matter for the later
// books (BVH, textures, lights).
#![allow(dead_code)]

mod camera;
mod color;
mod hittable;
mod hittable_list;
mod interval;
mod material;
mod ray;
mod rtweekend;
mod scene;
mod sphere;
mod vec3;

use camera::Camera;
use std::io::Write;

const USAGE: &str = "\
Usage: raytracing [SCENE] [--width W] [--samples N] [--depth N] [--seed S] [--output FILE]

SCENE:  final (default) | simple
        final   - the three-big-spheres + random field scene from the end of the book
        simple  - two diffuse spheres and two metal spheres

Options:
  --width   image width in pixels      (default: 1200)
  --samples samples per pixel          (default: 100)
  --depth   max ray bounces            (default: 50)
  --seed    RNG seed                   (default: 42)
  --output  output file                (default: image.ppm)
  --help    show this message
";

fn main() {
    let mut scene_name = String::from("final");
    let mut width: Option<u32> = None;
    let mut samples: Option<i32> = None;
    let mut depth: Option<i32> = None;
    let mut seed: u64 = 42;
    let mut output = String::from("image.ppm");

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return;
            }
            "--width" => width = parse_flag(&mut args, "--width"),
            "--samples" => samples = parse_flag(&mut args, "--samples"),
            "--depth" => depth = parse_flag(&mut args, "--depth"),
            "--seed" => seed = parse_flag(&mut args, "--seed"),
            "--output" | "-o" => {
                output = args.next().unwrap_or_else(|| {
                    eprintln!("Missing value for {arg}");
                    std::process::exit(1);
                })
            }
            s if s.starts_with("--") => {
                eprintln!("Unknown option: {s}\n");
                print!("{USAGE}");
                std::process::exit(1);
            }
            s => scene_name = s.to_string(),
        }
    }

    let (world, mut cam): (_, Camera) = match scene_name.as_str() {
        "final" => scene::final_scene(seed),
        "simple" => scene::two_spheres(),
        other => {
            eprintln!("Unknown scene: {other}\n");
            print!("{USAGE}");
            std::process::exit(1);
        }
    };

    if let Some(w) = width {
        cam.image_width = w;
    }
    if let Some(s) = samples {
        cam.samples_per_pixel = s;
    }
    if let Some(d) = depth {
        cam.max_depth = d;
    }

    eprintln!(
        "Rendering scene '{}' at {}x{} ({} samples/pixel, max depth {})...",
        scene_name,
        cam.image_width,
        (cam.image_width as f64 / cam.aspect_ratio) as u32,
        cam.samples_per_pixel,
        cam.max_depth,
    );
    let start = std::time::Instant::now();

    let image = cam.render(&world, seed);

    let file = std::fs::File::create(&output).unwrap_or_else(|e| {
        eprintln!("Cannot create {output}: {e}");
        std::process::exit(1);
    });
    let mut writer = std::io::BufWriter::new(file);
    color::write_ppm(&mut writer, &image, cam.samples_per_pixel)
        .unwrap_or_else(|e| {
            eprintln!("Write error: {e}");
            std::process::exit(1);
        });
    writer.flush().ok();

    eprintln!(
        "Done in {:.1}s -> {output}",
        start.elapsed().as_secs_f32()
    );
}

fn parse_flag<T: std::str::FromStr>(args: &mut impl Iterator<Item = String>, name: &str) -> T {
    let raw = args.next().unwrap_or_else(|| {
        eprintln!("Missing value for {name}");
        std::process::exit(1);
    });
    raw.parse().unwrap_or_else(|_| {
        eprintln!("Invalid value for {name}: {raw}");
        std::process::exit(1);
    })
}
