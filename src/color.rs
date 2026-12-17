//! Color output: sample accumulation + gamma correction + PPM writing.
//! (Book: "Output an Image", "Multi-Sampling and Gamma Correction")

use crate::camera::Image;
use crate::interval::Interval;
use crate::vec3::Color;
use std::io::{BufWriter, Write};

const INTENSITY: Interval = Interval::new(0.0, 0.999);

pub fn write_ppm<W: Write>(w: &mut W, image: &Image, samples_per_pixel: i32) -> std::io::Result<()> {
    let mut w = BufWriter::new(w);
    write!(w, "P3\n{} {}\n255\n", image.width, image.height)?;

    let scale = 1.0 / samples_per_pixel as f64;

    for c in &image.pixels {
        // Divide the color by the number of samples and gamma-correct
        // (gamma 2: raise to the power of 1/gamma = 1/2 = square root).
        let r = (scale * c.x).sqrt();
        let g = (scale * c.y).sqrt();
        let b = (scale * c.z).sqrt();

        // Translate the [0,1] component value to the byte range [0,255].
        let r = (INTENSITY.clamp(r) * 256.0) as i32;
        let g = (INTENSITY.clamp(g) * 256.0) as i32;
        let b = (INTENSITY.clamp(b) * 256.0) as i32;

        writeln!(w, "{r} {g} {b}")?;
    }

    Ok(())
}
