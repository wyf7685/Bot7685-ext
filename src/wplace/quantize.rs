use std::collections::HashMap;

use image::{Rgba, RgbaImage};
use pyo3::{exceptions::PyValueError, prelude::*, types::PyBytes};

use super::color_distance::{Lab, Metric, Rgb, cie94, ciede2000, compuphase};
use super::color_map::COLORS_MAP_VEC;
use super::utils::{ImageBufferDump, LoadableImage, image_dimensions};

const MAX_SIDE: u32 = 4096;
const CACHE_LIMIT: usize = 65_536;

struct Palette {
    metric: Metric,
    colors: Vec<(Rgb, Lab)>,
    cache: HashMap<Rgb, Rgb>,
}

impl Palette {
    fn new(metric: Metric, allowed: Option<Vec<i32>>) -> PyResult<Self> {
        let mut ids = allowed.unwrap_or_else(|| (1..=COLORS_MAP_VEC.len() as i32).collect());
        if ids.is_empty()
            || ids
                .iter()
                .any(|&id| id < 1 || id as usize > COLORS_MAP_VEC.len())
        {
            return Err(PyValueError::new_err(
                "Expected a nonempty palette of color IDs from 1 to 63.",
            ));
        }
        // Strict comparisons below keep the lowest ID on equal distances.
        ids.sort_unstable();
        ids.dedup();
        let mut cache = HashMap::new();
        let colors = ids
            .into_iter()
            .map(|id| {
                let (r, g, b) = COLORS_MAP_VEC[id as usize - 1].1;
                let rgb = [r, g, b];
                cache.insert(rgb, rgb);
                (rgb, Lab::from(rgb))
            })
            .collect();
        Ok(Self {
            metric,
            colors,
            cache,
        })
    }

    fn nearest(&mut self, rgb: Rgb) -> Rgb {
        if let Some(&result) = self.cache.get(&rgb) {
            return result;
        }
        let best = match self.metric {
            Metric::Lab => {
                let input = Lab::from(rgb);
                self.closest(|_, lab| cie94(input, lab))
            }
            Metric::Ciede2000 => {
                let input = Lab::from(rgb);
                self.closest(|_, lab| ciede2000(input, lab))
            }
            Metric::Compuphase => self.closest(|candidate, _| compuphase(rgb, candidate)),
        };
        if self.cache.len() < CACHE_LIMIT {
            self.cache.insert(rgb, best);
        }
        best
    }

    fn closest(&self, distance: impl Fn(Rgb, Lab) -> f64) -> Rgb {
        let mut best = self.colors[0].0;
        let mut min = f64::INFINITY;
        for &(candidate, lab) in &self.colors {
            let d = distance(candidate, lab);
            if d < min {
                min = d;
                best = candidate;
            }
        }
        best
    }
}

struct Diffusion {
    current: Vec<[f32; 3]>,
    next: Vec<[f32; 3]>,
}

impl Diffusion {
    fn new(width: u32) -> Self {
        // Padding absorbs off-image errors without redistributing them.
        let len = width as usize + 2;
        Self {
            current: vec![[0.0; 3]; len],
            next: vec![[0.0; 3]; len],
        }
    }

    fn quantize(&mut self, x: usize, rgb: Rgb, palette: &mut Palette) -> Rgb {
        let corrected = std::array::from_fn(|i| {
            let value = f64::from(rgb[i]) + f64::from(self.current[x + 1][i]);
            value.round().clamp(0.0, 255.0) as u8
        });
        let result = palette.nearest(corrected);
        for i in 0..3 {
            // Integer channel errors and their sixteenth fractions are exact in f32.
            let error = (f32::from(corrected[i]) - f32::from(result[i])) / 16.0;
            self.current[x + 2][i] += 7.0 * error;
            self.next[x][i] += 3.0 * error;
            self.next[x + 1][i] += 5.0 * error;
            self.next[x + 2][i] += error;
        }
        result
    }

    fn advance(&mut self) {
        std::mem::swap(&mut self.current, &mut self.next);
        self.next.fill([0.0; 3]);
    }
}

fn render(
    source: &RgbaImage,
    size: (u32, u32),
    palette: &mut Palette,
    dithering: bool,
) -> RgbaImage {
    let (width, height) = size;
    let (sw, sh) = source.dimensions();
    // The page reduces oversized originals before resizing to the overlay bounds.
    let longest = sw.max(sh);
    let scale = (f64::from(MAX_SIDE) / f64::from(longest)).min(1.0);
    let scaled = |side| (f64::from(side) * scale).round().max(1.0) as u32;
    let (iw, ih) = (scaled(sw), scaled(sh));
    let xs: Vec<_> = (0..width).map(|x| (x * iw / width) * sw / iw).collect();
    let mut errors = dithering.then(|| Diffusion::new(width));
    let mut output = RgbaImage::new(width, height);
    for (y, row) in output.rows_mut().enumerate() {
        let sy = (y as u32 * ih / height) * sh / ih;
        for (x, pixel) in row.enumerate() {
            let [r, g, b, a] = source.get_pixel(xs[x], sy).0;
            if a < 16 {
                *pixel = Rgba([r, g, b, 0]);
                continue;
            }
            let [r, g, b] = match &mut errors {
                Some(errors) => errors.quantize(x, [r, g, b], palette),
                None => palette.nearest([r, g, b]),
            };
            *pixel = Rgba([r, g, b, 255]);
        }
        if let Some(errors) = &mut errors {
            errors.advance();
        }
    }
    output
}

/// Convert encoded image bytes into a Wplace palette PNG using the overlay renderer's sampling rules.
#[pyfunction(name = "quantize_template", signature = (template_bytes, *, size=None, color_metric="lab", dithering=false, allowed_color_ids=None))]
pub(crate) fn wplace_quantize_template(
    py: Python<'_>,
    template_bytes: &[u8],
    size: Option<(u32, u32)>,
    color_metric: &str,
    dithering: bool,
    allowed_color_ids: Option<Vec<i32>>,
) -> PyResult<Py<PyBytes>> {
    let metric = match color_metric {
        "lab" => Metric::Lab,
        "ciede2000" => Metric::Ciede2000,
        "compuphase" => Metric::Compuphase,
        _ => return Err(PyValueError::new_err("Unknown color metric.")),
    };
    let png = py.detach(move || {
        let mut palette = Palette::new(metric, allowed_color_ids)?;
        let (w, h) = image_dimensions(template_bytes)?;
        if w == 0 || h == 0 || w.max(h) > 16384 || w * h > 40_000_000 {
            return Err(PyValueError::new_err(
                "Source image exceeds overlay limits.",
            ));
        }
        let size = size.unwrap_or((w, h));
        if size.0 == 0 || size.1 == 0 || size.0.max(size.1) > MAX_SIDE {
            return Err(PyValueError::new_err(
                "Output dimensions must be between 1 and 4096.",
            ));
        }
        let source = template_bytes.to_rgba_image(None)?;
        let output = render(&source, size, &mut palette, dithering);
        drop(source);
        output.to_png_bytes()
    })?;
    Ok(PyBytes::new(py, &png).unbind())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_worker_overlay_pixels() {
        let source = RgbaImage::from_raw(
            3,
            2,
            vec![
                15, 90, 144, 255, 200, 100, 50, 16, 123, 20, 217, 255, 67, 201, 117, 255, 211, 11,
                80, 15, 90, 90, 90, 255,
            ],
        )
        .unwrap();
        // Color IDs captured from processing.worker-BC-sTp3L.js, including a transparent gap.
        for (metric, dither, expected) in [
            (
                Metric::Lab,
                false,
                [18, 18, 35, 35, 46, 18, 18, 35, 35, 46, 12, 12, 0, 0, 3],
            ),
            (
                Metric::Lab,
                true,
                [18, 43, 35, 35, 46, 18, 18, 30, 53, 24, 12, 13, 0, 0, 2],
            ),
            (
                Metric::Ciede2000,
                false,
                [18, 18, 35, 35, 46, 18, 18, 35, 35, 46, 12, 12, 0, 0, 2],
            ),
            (
                Metric::Ciede2000,
                true,
                [18, 18, 51, 35, 46, 43, 18, 30, 35, 46, 12, 12, 0, 0, 47],
            ),
            (
                Metric::Compuphase,
                false,
                [18, 18, 35, 35, 23, 18, 18, 35, 35, 23, 12, 12, 0, 0, 56],
            ),
            (
                Metric::Compuphase,
                true,
                [18, 43, 35, 53, 24, 18, 18, 30, 35, 46, 12, 13, 0, 0, 47],
            ),
        ] {
            let mut palette = Palette::new(metric, None).unwrap();
            let output = render(&source, (5, 3), &mut palette, dither);
            for (pixel, id) in output.pixels().zip(expected) {
                if id == 0 {
                    assert_eq!(pixel[3], 0);
                } else {
                    let (r, g, b) = COLORS_MAP_VEC[id - 1usize].1;
                    assert_eq!(pixel.0, [r, g, b, 255]);
                }
            }
        }
    }

    #[test]
    fn restricted_palette_breaks_ties_by_id() {
        let mut palette = Palette::new(Metric::Compuphase, Some(vec![2, 1, 2])).unwrap();
        assert_eq!(palette.nearest([30; 3]), [0; 3]);
        assert_eq!(palette.nearest([255; 3]), [60; 3]);
    }
}
