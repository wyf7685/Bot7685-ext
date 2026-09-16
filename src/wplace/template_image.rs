use image::imageops;
use pyo3::{prelude::*, types::PyBytes};

use crate::wplace::utils::{ImageCrop, LoadableImage, image_dimensions};

fn thumbnail_rgba(
    template_bytes: &[u8],
    size: (u32, u32),
    template_crop: Option<ImageCrop>,
) -> PyResult<Vec<u8>> {
    let (width, height) = size;
    if width == 0 || height == 0 {
        let msg = "Thumbnail dimensions must be greater than zero.";
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(msg));
    }

    let image = template_bytes.to_rgba_image(template_crop)?;
    if image.dimensions() == size {
        return Ok(image.into_raw());
    }

    Ok(imageops::resize(&image, width, height, imageops::FilterType::CatmullRom).into_raw())
}

#[pyfunction(name = "template_dimensions")]
pub(crate) fn wplace_template_dimensions(
    py: Python<'_>,
    template_bytes: Vec<u8>,
) -> PyResult<(u32, u32)> {
    py.detach(move || image_dimensions(&template_bytes))
}

#[pyfunction(
    name = "template_thumbnail_rgba",
    signature = (template_bytes, size, template_crop = None)
)]
pub(crate) fn wplace_template_thumbnail_rgba(
    py: Python<'_>,
    template_bytes: Vec<u8>,
    size: (u32, u32),
    template_crop: Option<ImageCrop>,
) -> PyResult<Py<PyBytes>> {
    let pixels = py.detach(move || thumbnail_rgba(&template_bytes, size, template_crop))?;
    Ok(PyBytes::new(py, &pixels).unbind())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

    use super::*;

    fn encode(image: DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut output = Cursor::new(Vec::new());
        image.write_to(&mut output, format).unwrap();
        output.into_inner()
    }

    #[test]
    fn reads_dimensions_from_supported_template_formats() {
        let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(3, 2, Rgb([12, 34, 56])));

        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::Bmp] {
            assert_eq!(
                image_dimensions(&encode(image.clone(), format)).unwrap(),
                (3, 2)
            );
        }
    }

    #[test]
    fn crops_before_resizing_thumbnail() {
        let image = RgbaImage::from_fn(2, 1, |x, _| {
            if x == 0 {
                Rgba([0, 0, 255, 255])
            } else {
                Rgba([255, 0, 0, 255])
            }
        });
        let bytes = encode(DynamicImage::ImageRgba8(image), ImageFormat::Png);

        let pixels = thumbnail_rgba(&bytes, (2, 2), Some((1, 0, 1, 1))).unwrap();

        assert_eq!(pixels, [255, 0, 0, 255].repeat(4));
    }
}
