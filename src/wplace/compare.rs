use image::Pixel;
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyList, PyString, PyTuple};
use std::collections::HashMap;

use crate::wplace::color_map::find_color_name;
use crate::wplace::utils::{ImageCrop, LoadableImage};

struct ColorEntry {
    name: &'static str,
    count: usize,
    total: usize,
    pixels: Vec<(usize, usize)>,
}

impl ColorEntry {
    fn new(name: &'static str) -> Self {
        ColorEntry {
            name,
            count: 0,
            total: 0,
            pixels: Vec::new(),
        }
    }

    fn to_py_tuple(&self, py: Python) -> PyResult<Py<PyTuple>> {
        let elements: Vec<Py<PyAny>> = vec![
            PyString::new(py, self.name).into(),
            PyInt::new(py, self.count).into(),
            PyInt::new(py, self.total).into(),
            PyList::new(py, &self.pixels)?.into(),
        ];
        Ok(PyTuple::new(py, elements)?.into())
    }
}

fn compare_images(
    template_bytes: &[u8],
    actual_bytes: &[u8],
    include_pixels: bool,
    template_crop: Option<ImageCrop>,
) -> PyResult<Vec<ColorEntry>> {
    let template_rgba = template_bytes.to_rgba_image(template_crop)?;
    let actual_rgba = actual_bytes.to_rgba_image(None)?;

    if template_rgba.dimensions() != actual_rgba.dimensions() {
        let msg = "Template and actual images must have the same dimensions.";
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(msg));
    }

    let (width, height) = template_rgba.dimensions();
    let mut diff_pixels: HashMap<&'static str, ColorEntry> = HashMap::new();

    for y in 0..height {
        for x in 0..width {
            let template_pixel = template_rgba.get_pixel(x, y);

            if template_pixel[3] == 0 {
                continue;
            }

            let color_name = find_color_name(template_pixel);
            let entry = diff_pixels
                .entry(color_name)
                .or_insert_with(|| ColorEntry::new(color_name));
            entry.total += 1;

            let actual_pixel = actual_rgba.get_pixel(x, y);
            if template_pixel.to_rgb() != actual_pixel.to_rgb() || actual_pixel[3] == 0 {
                entry.count += 1;
                if include_pixels {
                    entry.pixels.push((x as usize, y as usize));
                }
            }
        }
    }

    let mut diff_values: Vec<ColorEntry> = diff_pixels.into_values().collect();
    diff_values.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.name.cmp(b.name)));
    Ok(diff_values)
}

#[pyfunction(
    name = "template_compare",
    signature = (template_bytes, actual_bytes, include_pixels = false, template_crop = None)
)]
pub(crate) fn wplace_template_compare(
    py: Python<'_>,
    template_bytes: Vec<u8>,
    actual_bytes: Vec<u8>,
    include_pixels: bool,
    template_crop: Option<ImageCrop>,
) -> PyResult<Py<PyList>> {
    let diff_values = py.detach(move || {
        compare_images(
            &template_bytes,
            &actual_bytes,
            include_pixels,
            template_crop,
        )
    })?;

    let entries = diff_values
        .iter()
        .map(|entry| entry.to_py_tuple(py))
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyList::new(py, entries)?.unbind())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

    use super::*;

    fn encode_png(image: RgbaImage) -> Vec<u8> {
        let mut output = Cursor::new(Vec::new());
        DynamicImage::ImageRgba8(image)
            .write_to(&mut output, ImageFormat::Png)
            .unwrap();
        output.into_inner()
    }

    #[test]
    fn cropped_compare_returns_crop_relative_pixels() {
        let template = RgbaImage::from_fn(3, 1, |x, _| {
            if x == 0 {
                Rgba([0, 0, 0, 0])
            } else {
                Rgba([255, 0, 0, 255])
            }
        });
        let actual = RgbaImage::from_pixel(2, 1, Rgba([0, 0, 0, 0]));

        let entries = compare_images(
            &encode_png(template),
            &encode_png(actual),
            true,
            Some((1, 0, 2, 1)),
        )
        .unwrap();

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].count, 2);
        assert_eq!(entries[0].pixels, vec![(0, 0), (1, 0)]);
    }
}
