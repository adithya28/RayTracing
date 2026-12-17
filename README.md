# Ray Tracing in One Weekend (Rust)

A complete CPU path tracer, following [Ray Tracing in One Weekend](https://raytracing.github.io/books/RayTracingInOneWeekend.html) (Peter Shirley, Trevor David Black, Steve Hollasch), implemented in dependency-free Rust.

The renderer supports everything from the book:

- PPM (P3) image output
- Rays, spheres, surface normals
- Antialiasing via multi-sample averaging
- Diffuse (Lambertian) surfaces
- Gamma correction
- Metal with adjustable fuzziness
- Dielectrics (glass) with Snell's law + Schlick reflectance
- Defocus blur (depth of field)
- The final random-spheres scene
- Multi-threaded scanline rendering (one worker thread per core)

## Building

```bash
cargo build --release
```

## Running

```bash
# The final scene from the book (default: 1200px wide, 100 samples/pixel)
cargo run --release

# The simpler two-spheres demo scene
cargo run --release -- simple

# Custom size, samples, depth, seed, and output file
cargo run --release -- final --width 1920 --samples 500 --depth 50 -o render.ppm
```

| Option | Default | Meaning |
|---|---|---|
| scene | `final` | `final` (random sphere field) or `simple` (two spheres demo) |
| `--width` | `1200` | image width in pixels |
| `--samples` | `100` | samples per pixel |
| `--depth` | `50` | maximum ray bounces |
| `--seed` | `42` | RNG seed (controls the random sphere layout) |
| `--output`, `-o` | `image.ppm` | output file |

Progress is written to stderr; the image goes to the output file as an uncompressed PPM.

## Viewing the output

Most image viewers handle PPM directly. Otherwise convert with ImageMagick:

```bash
magick image.ppm image.png
```

## Project layout

| File | Book concept |
|---|---|
| `src/vec3.rs` | The vec3 class / color utilities / random vectors |
| `src/ray.rs` | Rays |
| `src/rtweekend.rs` | Constants + a small RNG |
| `src/interval.rs` | Interval management |
| `src/hittable.rs` | Hittable / hit records / face normals |
| `src/sphere.rs` | Spheres |
| `src/hittable_list.rs` | Hittable list |
| `src/material.rs` | Lambertian, Metal, Dielectric |
| `src/camera.rs` | Camera, sampling, ray color, render loop |
| `src/color.rs` | Image output + gamma correction |
| `src/scene.rs` | The book's scenes |
| `src/main.rs` | CLI entry point |
