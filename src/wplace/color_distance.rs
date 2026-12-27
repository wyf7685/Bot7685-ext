use std::f64::consts::{PI, TAU};
use std::sync::LazyLock;

pub(super) type Rgb = [u8; 3];

#[derive(Clone, Copy)]
pub(super) enum Metric {
    Lab,
    Ciede2000,
    Compuphase,
}

#[derive(Clone, Copy)]
pub(super) struct Lab {
    l: f64,
    a: f64,
    b: f64,
    chroma: f64,
}

impl From<Rgb> for Lab {
    fn from(rgb: Rgb) -> Self {
        static LINEAR: LazyLock<[f64; 256]> = LazyLock::new(|| {
            std::array::from_fn(|i| {
                let c = i as f64 / 255.0;
                if c > 0.04045 {
                    ((c + 0.055) / 1.055).powf(2.4)
                } else {
                    c / 12.92
                }
            })
        });
        fn transform(v: f64) -> f64 {
            if v > 0.008856 {
                v.cbrt()
            } else {
                7.787 * v + 16.0 / 116.0
            }
        }
        let [r, g, b] = rgb.map(|v| LINEAR[v as usize]);
        let x = transform((r * 0.4124 + g * 0.3576 + b * 0.1805) / 0.95047);
        let y = transform(r * 0.2126 + g * 0.7152 + b * 0.0722);
        let z = transform((r * 0.0193 + g * 0.1192 + b * 0.9505) / 1.08883);
        let a = 500.0 * (x - y);
        let b = 200.0 * (y - z);
        Self {
            l: 116.0 * y - 16.0,
            a,
            b,
            chroma: (a * a + b * b).sqrt(),
        }
    }
}

pub(super) fn compuphase(input: Rgb, candidate: Rgb) -> f64 {
    let [r, g, b] = input.map(f64::from);
    let [cr, cg, cb] = candidate.map(f64::from);
    let mean = (r + cr) / 2.0;
    let (dr, dg, db) = (r - cr, g - cg, b - cb);
    (2.0 + mean / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - mean) / 256.0) * db * db
}

// CIE94 is asymmetric: the reference color is the input pixel.
pub(super) fn cie94(input: Lab, candidate: Lab) -> f64 {
    let dl = input.l - candidate.l;
    let da = input.a - candidate.a;
    let db = input.b - candidate.b;
    let dc = input.chroma - candidate.chroma;
    let dh = (da * da + db * db - dc * dc).max(0.0).sqrt();
    let c = dc / (1.0 + 0.045 * input.chroma);
    let h = dh / (1.0 + 0.015 * input.chroma);
    (dl * dl + c * c + h * h).sqrt()
}

fn chroma_factor(c: f64) -> f64 {
    let square = c * c;
    let seventh = square * square * square * c;
    (seventh / (seventh + 6_103_515_625.0)).sqrt()
}

// The worker compares squared Delta E with all three parametric factors set to one.
pub(super) fn ciede2000(input: Lab, candidate: Lab) -> f64 {
    let g = 0.5 * (1.0 - chroma_factor((input.chroma + candidate.chroma) * 0.5));
    let adjusted = |color: Lab| {
        let a = (1.0 + g) * color.a;
        let c = (a * a + color.b * color.b).sqrt();
        let h = if c == 0.0 {
            0.0
        } else {
            color.b.atan2(a).rem_euclid(TAU)
        };
        (c, h)
    };
    let (c1, h1) = adjusted(input);
    let (c2, h2) = adjusted(candidate);
    let product = c1 * c2;
    let mut mean_h = h1 + h2;
    let mut delta_h = 0.0;
    if product != 0.0 {
        delta_h = h2 - h1;
        if delta_h.abs() > PI {
            delta_h -= TAU.copysign(delta_h);
            mean_h += if mean_h < TAU { TAU } else { -TAU };
        }
        mean_h *= 0.5;
    }
    let mean_c = (c1 + c2) * 0.5;
    let lightness = (input.l + candidate.l) * 0.5 - 50.0;
    let l2 = lightness * lightness;
    let t = 1.0 - 0.17 * (mean_h - 30_f64.to_radians()).cos()
        + 0.24 * (2.0 * mean_h).cos()
        + 0.32 * (3.0 * mean_h + 6_f64.to_radians()).cos()
        - 0.20 * (4.0 * mean_h - 63_f64.to_radians()).cos();
    let angle = (mean_h - 275_f64.to_radians()) / 25_f64.to_radians();
    let theta = 30_f64.to_radians() * (-(angle * angle)).exp();
    let rotation = -(2.0 * theta).sin() * (2.0 * chroma_factor(mean_c));
    let l = (candidate.l - input.l) / (1.0 + 0.015 * l2 / (20.0 + l2).sqrt());
    let c = (c2 - c1) / (1.0 + 0.045 * mean_c);
    let h = 2.0 * product.sqrt() * (delta_h * 0.5).sin() / (1.0 + 0.015 * mean_c * t);
    (l * l + c * c + h * h + rotation * c * h).max(0.0)
}
